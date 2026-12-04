mod driver;
mod host_transport;

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, Weak};
use std::task::{Context as TaskContext, Poll, Wake, Waker};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use dial::{BufferedOnly, Dialer, HttpCache, Unlimited};
use net::{Agent, AgentOptions, CookieSameSite, Transport};
use renderer::{
    BrowserEvent, BrowsingContextHost, DialCancellation, DialCompletion, DialFailure, DialOutcome,
    DialRequest, EmbeddedRenderer, HistoryHandling, MessagingHost, Mount, NetworkHost, RemoteValue,
    RendererEvent, StorageChange, StorageHost, StorageKey, StorageKind,
};
use webstorage::StorageService;

#[expect(
    unsafe_code,
    clippy::same_length_and_capacity,
    clippy::mem_forget,
    reason = "wit-bindgen maintains the generated component ABI implementation"
)]
mod bindings {
    use super::Component;

    wit_bindgen::generate!({ world: "browser" });
    export!(Component with_types_in self);
}

use crate::bindings::exports::tinybrowser::browser::engine::{
    Cookie, Event, FrameEvent, Guest, GuestContext, GuestTab, HistoryEntry as WitHistoryEntry,
    HistoryHandling as HostHistoryHandling, InputEvent, NavigationResponse, OriginStorage,
    PointerEvent, RenderedFrame, StorageEntry, StorageState, Tab as ExportTab,
    TabState as WitTabState, WheelEvent,
};
use crate::bindings::tinybrowser::browser::types::{FetchError, FetchResponse, Header};
use crate::host_transport::HostTransport;

fn shared_transport() -> &'static Arc<HostTransport> {
    static TRANSPORT: OnceLock<Arc<HostTransport>> = OnceLock::new();
    TRANSPORT.get_or_init(|| {
        Arc::new(HostTransport::new(
            u64::try_from(renderer::MAX_RESPONSE_BODY_BYTES).unwrap_or(u64::MAX),
        ))
    })
}

struct ContextState {
    agent: Agent,
    jar: Arc<Mutex<net::CookieJar>>,
    identity: net::ValidIdentity,
    cache: Arc<HttpCache>,
    storage: StorageService<u64>,
    object_urls: webstorage::ObjectUrlStore<u64>,
    init_scripts: Mutex<Vec<(u64, String)>>,
    next_init_script_id: AtomicU64,
    #[cfg(test)]
    test_transport: Option<Arc<dyn Transport>>,
}

impl ContextState {
    fn new(identity: net::ValidIdentity) -> Self {
        let transport = Arc::clone(shared_transport());
        let jar = Arc::new(Mutex::new(net::CookieJar::default()));
        let options = AgentOptions {
            identity: identity.clone(),
            timeout_per_call: Some(dial::PAGE_FETCH_TIMEOUT),
            cookie_jar: Some(Arc::clone(&jar)),
            ..AgentOptions::default()
        };
        let cache = Arc::new(HttpCache::new(options.clock.clone()));
        let agent = Agent::with_transport(options, transport as Arc<dyn Transport>);
        Self {
            agent,
            jar,
            identity,
            cache,
            storage: StorageService::default(),
            object_urls: webstorage::ObjectUrlStore::default(),
            init_scripts: Mutex::new(Vec::new()),
            next_init_script_id: AtomicU64::new(1),
            #[cfg(test)]
            test_transport: None,
        }
    }

    fn agent_for_owner(&self, owner: u64) -> Agent {
        #[cfg(test)]
        let transport: Arc<dyn Transport> = match &self.test_transport {
            Some(transport) => Arc::clone(transport),
            None => Arc::new(host_transport::OwnerTransport::new(
                Arc::clone(shared_transport()),
                owner,
            )),
        };
        #[cfg(not(test))]
        let transport: Arc<dyn Transport> = Arc::new(host_transport::OwnerTransport::new(
            Arc::clone(shared_transport()),
            owner,
        ));
        let options = AgentOptions {
            identity: self.identity.clone(),
            timeout_per_call: Some(dial::PAGE_FETCH_TIMEOUT),
            cookie_jar: Some(Arc::clone(&self.jar)),
            ..AgentOptions::default()
        };
        Agent::with_transport(options, transport)
    }
}

fn default_context() -> &'static Arc<ContextState> {
    static DEFAULT: OnceLock<Arc<ContextState>> = OnceLock::new();
    DEFAULT.get_or_init(|| Arc::new(ContextState::new(net::ValidIdentity::default())))
}

fn fonts() -> &'static Mutex<renderer::Fonts> {
    static FONTS: OnceLock<Mutex<renderer::Fonts>> = OnceLock::new();
    FONTS.get_or_init(|| Mutex::new(renderer::Fonts::default()))
}

fn same_site_name(same_site: CookieSameSite) -> &'static str {
    match same_site {
        CookieSameSite::Strict => "Strict",
        CookieSameSite::Lax => "Lax",
        CookieSameSite::None => "None",
        CookieSameSite::Default => "Default",
    }
}

fn parse_same_site(spec: &str) -> Result<CookieSameSite, String> {
    match spec {
        "Strict" => Ok(CookieSameSite::Strict),
        "Lax" => Ok(CookieSameSite::Lax),
        "None" => Ok(CookieSameSite::None),
        "Default" => Ok(CookieSameSite::Default),
        other => Err(format!("invalid cookie same-site: {other}")),
    }
}

fn unix_seconds(time: SystemTime) -> Option<i64> {
    match time.duration_since(UNIX_EPOCH) {
        Ok(after) => i64::try_from(after.as_secs()).ok(),
        Err(before) => {
            let elapsed = before.duration();
            let whole = i64::try_from(elapsed.as_secs()).ok()?;
            let seconds = if elapsed.subsec_nanos() == 0 {
                whole
            } else {
                whole.checked_add(1)?
            };
            seconds.checked_neg()
        }
    }
}

fn system_time_from_unix_seconds(seconds: i64) -> Option<SystemTime> {
    if seconds >= 0 {
        UNIX_EPOCH.checked_add(Duration::from_secs(u64::try_from(seconds).ok()?))
    } else {
        UNIX_EPOCH.checked_sub(Duration::from_secs(seconds.unsigned_abs()))
    }
}

fn cookie_from_record(record: net::CookieRecord) -> Cookie {
    Cookie {
        name: record.name,
        value: record.value,
        domain: record.domain,
        path: record.path,
        host_only: record.host_only,
        secure: record.secure,
        http_only: record.http_only,
        same_site: same_site_name(record.same_site).to_owned(),
        expires: record.expiry.and_then(unix_seconds),
        partition_key: record.partition_key,
    }
}

fn group_origin_rows(rows: Vec<(String, String, String)>) -> Vec<OriginStorage> {
    let mut groups: Vec<OriginStorage> = Vec::new();
    for (origin, key, value) in rows {
        let entry = StorageEntry { key, value };
        match groups.last_mut() {
            Some(group) if group.origin == origin => group.entries.push(entry),
            _ => groups.push(OriginStorage {
                origin,
                entries: vec![entry],
            }),
        }
    }
    groups
}

fn storage_state_rows(groups: Vec<OriginStorage>) -> Result<Vec<(String, String, String)>, String> {
    let mut rows = Vec::new();
    for group in groups {
        let origin = StorageKey::parse(&group.origin)
            .ok_or_else(|| format!("invalid storage origin: {}", group.origin))?;
        let origin = origin.to_string();
        for entry in group.entries {
            rows.push((origin.clone(), entry.key, entry.value));
        }
    }
    Ok(rows)
}

struct Component;

impl Guest for Component {
    type Context = Context;
    type Tab = Tab;

    fn register_font(data: Vec<u8>) -> u32 {
        let count = lock(fonts()).register_fallback_font(data);
        u32::try_from(count).unwrap_or(u32::MAX)
    }

    fn complete_fetch(id: u64, result: Result<FetchResponse, FetchError>) -> bool {
        if !shared_transport().complete(id, result) {
            return false;
        }
        drain_ready_dials();
        true
    }
}

struct Context {
    state: Arc<ContextState>,
}

impl GuestContext for Context {
    fn new(user_agent: Option<String>) -> Result<Self, String> {
        let identity = match user_agent {
            Some(spec) => {
                net::ValidIdentity::parse_spec(&spec).map_err(|error| error.to_string())?
            }
            None => net::ValidIdentity::default(),
        };
        Ok(Self {
            state: Arc::new(ContextState::new(identity)),
        })
    }

    fn user_agent(&self) -> String {
        self.state.agent.identity().user_agent.as_str().to_owned()
    }

    fn open_tab(&self, url: String, html: String) -> Result<ExportTab, String> {
        let tab = Tab::in_context(Arc::clone(&self.state), url, html)?;
        Ok(ExportTab::new(tab))
    }

    fn cookies(&self) -> Vec<Cookie> {
        self.state
            .agent
            .all_cookie_records()
            .into_iter()
            .map(cookie_from_record)
            .collect()
    }

    fn export_storage_state(&self) -> StorageState {
        StorageState {
            cookies: self
                .state
                .agent
                .all_cookie_records()
                .into_iter()
                .map(cookie_from_record)
                .collect(),
            local_storage: group_origin_rows(self.state.storage.local().export()),
            indexed_db: group_origin_rows(self.state.storage.indexed_db().export()),
        }
    }

    fn import_storage_state(&self, state: StorageState) -> Result<(), String> {
        let now = SystemTime::now();
        let mut cookies = Vec::with_capacity(state.cookies.len());
        for cookie in state.cookies {
            let same_site = parse_same_site(&cookie.same_site)?;
            let expiry = match cookie.expires {
                Some(seconds) => Some(
                    system_time_from_unix_seconds(seconds)
                        .ok_or_else(|| format!("invalid cookie expiry: {seconds}"))?,
                ),
                None => None,
            };
            cookies.push(net::CookieRecord {
                name: cookie.name,
                value: cookie.value,
                expiry,
                domain: cookie.domain,
                path: cookie.path,
                created: now,
                last_access: now,
                host_only: cookie.host_only,
                secure: cookie.secure,
                http_only: cookie.http_only,
                same_site,
                partition_key: cookie.partition_key,
            });
        }
        let local_storage = storage_state_rows(state.local_storage)?;
        let indexed_db = storage_state_rows(state.indexed_db)?;

        self.state.agent.clear_cookies();
        self.state.agent.import_cookies(cookies);
        self.state.storage.local().import(local_storage);
        self.state.storage.indexed_db().import(indexed_db);
        Ok(())
    }

    fn set_cookie(&self, url: String, header: String) -> Result<bool, String> {
        let parsed = url::Url::parse(&url).map_err(|_| format!("invalid url: {url}"))?;
        Ok(self.state.agent.store_cookie_http(&header, &parsed))
    }

    fn clear_cookies(&self) {
        self.state.agent.clear_cookies();
    }

    fn local_storage(&self, origin: String) -> Vec<StorageEntry> {
        let Some(key) = StorageKey::parse(&origin) else {
            return Vec::new();
        };
        self.state
            .storage
            .local()
            .sorted_entries(&key)
            .into_iter()
            .map(|(key, value)| StorageEntry { key, value })
            .collect()
    }

    fn clear_local_storage(&self, origin: String) {
        let Some(key) = StorageKey::parse(&origin) else {
            return;
        };
        let _change = self.state.storage.local().clear(&key);
    }

    fn add_init_script(&self, script: String) {
        let id = self
            .state
            .next_init_script_id
            .fetch_add(1, Ordering::Relaxed);
        lock(&self.state.init_scripts).push((id, script));
    }
}

type PendingNavigation = Arc<Mutex<Option<Result<driver::NavigateResult, String>>>>;

const BLANK_URL: &str = "about:blank";

#[derive(Clone)]
enum HistoryEntry {
    Remote(String),
    Local { url: String, html: String },
}

impl HistoryEntry {
    fn url(&self) -> &str {
        match self {
            Self::Remote(url) | Self::Local { url, .. } => url,
        }
    }
}

struct TabHistory {
    entries: Vec<HistoryEntry>,
    index: usize,
}

impl TabHistory {
    fn new(initial: HistoryEntry) -> Self {
        Self {
            entries: vec![initial],
            index: 0,
        }
    }

    fn push(&mut self, entry: HistoryEntry) {
        if self.entries.get(self.index).map(HistoryEntry::url) == Some(entry.url()) {
            self.entries[self.index] = entry;
            return;
        }
        self.entries.truncate(self.index + 1);
        self.entries.push(entry);
        self.index = self.entries.len() - 1;
    }

    fn can_go_back(&self) -> bool {
        self.index > 0
    }

    fn can_go_forward(&self) -> bool {
        self.index + 1 < self.entries.len()
    }

    fn step_back(&mut self) -> Option<HistoryEntry> {
        if self.index == 0 {
            return None;
        }
        self.index -= 1;
        self.entries.get(self.index).cloned()
    }

    fn step_forward(&mut self) -> Option<HistoryEntry> {
        if self.index + 1 >= self.entries.len() {
            return None;
        }
        self.index += 1;
        self.entries.get(self.index).cloned()
    }
}

struct Tab {
    owner: u64,
    context: Arc<ContextState>,
    services: Arc<WasmServices>,
    renderer: RefCell<EmbeddedRenderer>,
    pending_navigation: PendingNavigation,
    active_navigation_dial: RefCell<Option<u64>>,
    navigation_errors: RefCell<Vec<String>>,
    history: RefCell<TabHistory>,
    viewport: RefCell<Option<(u32, u32)>>,
    init_scripts: RefCell<Vec<(u64, String)>>,
    last_response: RefCell<Option<NavigationResponse>>,
}

impl GuestTab for Tab {
    fn new(url: String, html: String) -> Result<Self, String> {
        Self::in_context(Arc::clone(default_context()), url, html)
    }

    fn mount(&self, url: String, html: String) -> Result<(), String> {
        self.mount_entry(&url, &html)?;
        self.history
            .borrow_mut()
            .push(HistoryEntry::Local { url, html });
        Ok(())
    }

    fn goto(&self, url: String) -> Result<(), String> {
        self.goto_url(&url)?;
        self.record_navigation(HistoryEntry::Remote(url));
        Ok(())
    }

    fn back(&self) -> Result<bool, String> {
        let Some(entry) = self.history.borrow_mut().step_back() else {
            return Ok(false);
        };
        self.restore_entry(&entry)?;
        Ok(true)
    }

    fn forward(&self) -> Result<bool, String> {
        let Some(entry) = self.history.borrow_mut().step_forward() else {
            return Ok(false);
        };
        self.restore_entry(&entry)?;
        Ok(true)
    }

    fn reload(&self) -> Result<(), String> {
        let entry = {
            let history = self.history.borrow();
            history.entries.get(history.index).cloned()
        };
        let entry = entry.ok_or_else(|| "tab has no current history entry".to_owned())?;
        self.restore_entry(&entry)
    }

    fn can_go_back(&self) -> bool {
        self.history.borrow().can_go_back()
    }

    fn can_go_forward(&self) -> bool {
        self.history.borrow().can_go_forward()
    }

    fn owner(&self) -> u64 {
        self.owner
    }

    fn url(&self) -> Result<String, String> {
        self.with_renderer(|renderer| renderer.eval("location.href"))
    }

    fn last_response(&self) -> Option<NavigationResponse> {
        self.last_response.borrow().clone()
    }

    fn add_init_script(&self, script: String) {
        let id = self
            .context
            .next_init_script_id
            .fetch_add(1, Ordering::Relaxed);
        self.init_scripts.borrow_mut().push((id, script));
    }

    fn eval(&self, source: String) -> Result<String, String> {
        self.with_renderer(|renderer| renderer.eval(&source))
    }

    fn eval_bounded(&self, source: String, timeout_ms: u64) -> Result<String, String> {
        let timeout = Duration::from_millis(timeout_ms.max(1));
        self.renderer
            .borrow_mut()
            .execute(&source, Some(timeout))
            .map(|value| format_remote_value(&value))
            .map_err(|error| error.to_string())
    }

    fn dispatch_input(&self, event: InputEvent) -> Result<(), String> {
        let script = input_action_script(&event)?;
        self.renderer
            .borrow_mut()
            .execute_browser(&script, None)
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    fn set_user_agent(&self, value: Option<String>) -> Result<(), String> {
        let override_identity = match value {
            Some(spec) => {
                Some(net::ValidIdentity::parse_spec(&spec).map_err(|error| error.to_string())?)
            }
            None => None,
        };
        self.services.set_identity(override_identity);
        let effective = self.services.identity();
        self.renderer.borrow_mut().set_identity(effective);
        Ok(())
    }

    fn user_agent(&self) -> String {
        self.services.identity().user_agent.as_str().to_owned()
    }

    fn set_viewport(&self, width: u32, height: u32) -> Result<(), String> {
        if width == 0 || height == 0 {
            return Err("viewport dimensions must be positive".into());
        }
        *self.viewport.borrow_mut() = Some((width, height));
        self.renderer
            .borrow_mut()
            .set_viewport(width, height)
            .map_err(|error| error.to_string())
    }

    fn render(&self, width: u32, height: u32) -> Result<RenderedFrame, String> {
        if width == 0 || height == 0 {
            return Err("viewport dimensions must be positive".into());
        }
        let mut renderer = self.renderer.borrow_mut();
        renderer
            .set_viewport(width, height)
            .map_err(|error| error.to_string())?;
        let image = renderer
            .render(&renderer::ScreenshotRequest {
                viewport_width: width,
                viewport_height: height,
                clip: None,
                format: renderer::ScreenshotFormat::Png,
                omit_background: false,
            })
            .map_err(|error| error.to_string())?;
        Ok(RenderedFrame {
            width: image.width,
            height: image.height,
            rgba: image.data,
        })
    }

    fn step(&self) -> Option<u64> {
        drain_ready_dials();
        if let Some(outcome) = lock(&self.pending_navigation).take() {
            *self.active_navigation_dial.borrow_mut() = None;
            match outcome {
                Ok(driver::NavigateResult {
                    mut mount,
                    status,
                    url,
                    headers,
                }) => {
                    self.services
                        .set_committed_origin(StorageKey::from_origin(&mount.head.url.origin()));
                    *self.last_response.borrow_mut() = Some(NavigationResponse {
                        url,
                        status,
                        headers: headers
                            .into_iter()
                            .map(|(name, value)| Header { name, value })
                            .collect(),
                    });
                    self.apply_mount_metadata(&mut mount);
                    if let Err(error) = self.renderer.borrow_mut().mount(&mount) {
                        self.navigation_errors.borrow_mut().push(error.to_string());
                    }
                }
                Err(error) => {
                    self.navigation_errors.borrow_mut().push(error);
                }
            }
        }
        let mut renderer = self.renderer.borrow_mut();
        let started = std::time::Instant::now();
        let mut ran = false;
        for _ in 0..32 {
            if !renderer.drain_ready() {
                break;
            }
            ran = true;
            if started.elapsed() >= Duration::from_millis(8)
                || lock(&self.pending_navigation).is_some()
            {
                break;
            }
        }
        if ran {
            return Some(0);
        }
        renderer.time_until_deadline().map(|delay| {
            let milliseconds = delay.as_nanos().saturating_add(999_999) / 1_000_000;
            u64::try_from(milliseconds).unwrap_or(u64::MAX)
        })
    }

    fn events(&self) -> Result<Vec<FrameEvent>, String> {
        let mut out: Vec<FrameEvent> = self
            .renderer
            .borrow_mut()
            .take_events()
            .map(|events| {
                events
                    .into_iter()
                    .filter_map(|(frame, event)| {
                        if frame.get() == 0
                            && let RendererEvent::Browser(BrowserEvent::Navigated {
                                ref url, ..
                            }) = event
                        {
                            self.services.set_committed_origin(StorageKey::parse(url));
                            self.record_navigation(HistoryEntry::Remote(url.clone()));
                        }
                        to_event(event).map(|event| FrameEvent {
                            frame: frame.get(),
                            event,
                        })
                    })
                    .collect()
            })
            .map_err(|error| error.to_string())?;
        for error in self.navigation_errors.borrow_mut().drain(..) {
            out.push(FrameEvent {
                frame: 0,
                event: Event::NavigationFailed(error),
            });
        }
        Ok(out)
    }

    fn title(&self) -> Result<String, String> {
        self.with_renderer(|renderer| renderer.eval("document.title"))
    }

    fn text(&self) -> Result<String, String> {
        self.with_renderer(|renderer| {
            renderer.eval("document.body === null ? '' : document.body.innerText")
        })
    }

    fn session_storage(&self, origin: String) -> Vec<StorageEntry> {
        let Some(key) = StorageKey::parse(&origin) else {
            return Vec::new();
        };
        self.context
            .storage
            .session()
            .sorted_entries(self.owner, &key)
            .into_iter()
            .map(|(key, value)| StorageEntry { key, value })
            .collect()
    }

    fn clear_session_storage(&self, origin: String) {
        let Some(key) = StorageKey::parse(&origin) else {
            return;
        };
        let _change = self.context.storage.session().clear(self.owner, &key);
    }

    fn export_tab_state(&self) -> Result<WitTabState, String> {
        let (history, history_index, current_url) = {
            let history = self.history.borrow();
            let current_url = history
                .entries
                .get(history.index)
                .map_or_default(|entry| entry.url().to_owned());
            let history_index =
                u32::try_from(history.index).map_err(|_| "history index exceeds u32".to_owned())?;
            let entries = history
                .entries
                .iter()
                .map(|entry| match entry {
                    HistoryEntry::Remote(url) => WitHistoryEntry::Remote(url.clone()),
                    HistoryEntry::Local { url, html } => {
                        WitHistoryEntry::Local((url.clone(), html.clone()))
                    }
                })
                .collect();
            (entries, history_index, current_url)
        };
        let url = self
            .url()
            .ok()
            .filter(|url| !url.is_empty())
            .unwrap_or(current_url);
        Ok(WitTabState {
            url,
            history,
            history_index,
            session_storage: group_origin_rows(self.context.storage.session().export(self.owner)),
        })
    }

    fn import_tab_state(&self, state: WitTabState) -> Result<(), String> {
        if !state.url.is_empty() {
            url::Url::parse(&state.url).map_err(|_| format!("invalid url: {}", state.url))?;
        }
        let rows = storage_state_rows(state.session_storage)?;
        let mut entries: Vec<HistoryEntry> = Vec::with_capacity(state.history.len());
        for entry in state.history {
            let entry = match entry {
                WitHistoryEntry::Remote(url) => HistoryEntry::Remote(url),
                WitHistoryEntry::Local((url, html)) => HistoryEntry::Local { url, html },
            };
            url::Url::parse(entry.url())
                .map_err(|_| format!("invalid history url: {}", entry.url()))?;
            entries.push(entry);
        }
        let index = if entries.is_empty() {
            if state.url.is_empty() {
                return Err("tab state has no url and no history".to_owned());
            }
            entries.push(HistoryEntry::Remote(state.url));
            0
        } else {
            let index = usize::try_from(state.history_index)
                .map_err(|_| format!("invalid history index: {}", state.history_index))?;
            if index >= entries.len() {
                return Err(format!(
                    "history index {index} is out of range for {} entries",
                    entries.len()
                ));
            }
            index
        };
        self.context.storage.session().import(self.owner, rows);
        *self.history.borrow_mut() = TabHistory { entries, index };
        Ok(())
    }
}

impl Tab {
    fn in_context(context: Arc<ContextState>, url: String, html: String) -> Result<Self, String> {
        let parsed = url::Url::parse(&url).map_err(|_| format!("invalid url: {url}"))?;
        let services = Arc::new(WasmServices::new(
            Arc::clone(&context),
            StorageKey::from_origin(&parsed.origin()),
        ));
        let owner = services.owner;
        let shared_fonts = lock(fonts()).clone();
        let renderer = EmbeddedRenderer::with_fonts(
            Arc::clone(&services) as Arc<dyn renderer::BrowserServices>,
            context.agent.identity().clone(),
            &shared_fonts,
        );
        let mount = Mount {
            head: renderer::ResponseHead::local(
                parsed,
                Some("text/html; charset=utf-8".into()),
                None,
            ),
            tab: renderer::TabState::default(),
            body: html.as_bytes().to_vec(),
        };
        let tab = Self {
            owner,
            context,
            services,
            renderer: RefCell::new(renderer),
            pending_navigation: Arc::new(Mutex::new(None)),
            active_navigation_dial: RefCell::new(None),
            navigation_errors: RefCell::new(Vec::new()),
            history: RefCell::new(TabHistory::new(HistoryEntry::Local { url, html })),
            viewport: RefCell::new(None),
            init_scripts: RefCell::new(Vec::new()),
            last_response: RefCell::new(None),
        };
        tab.mount_document(mount)?;
        Ok(tab)
    }

    fn mount_entry(&self, url: &str, html: &str) -> Result<(), String> {
        let parsed = url::Url::parse(url).map_err(|_| format!("invalid url: {url}"))?;
        self.cancel_pending_navigation();
        self.services
            .set_committed_origin(StorageKey::from_origin(&parsed.origin()));
        let mount = Mount {
            head: renderer::ResponseHead::local(
                parsed,
                Some("text/html; charset=utf-8".into()),
                None,
            ),
            tab: renderer::TabState::default(),
            body: html.as_bytes().to_vec(),
        };
        self.mount_document(mount)
    }

    fn apply_mount_metadata(&self, mount: &mut Mount) {
        mount.head.viewport = *self.viewport.borrow();
        let mut scripts = lock(&self.context.init_scripts).clone();
        scripts.extend(self.init_scripts.borrow().iter().cloned());
        mount.head.init_scripts = scripts;
    }

    fn mount_document(&self, mut mount: Mount) -> Result<(), String> {
        *self.last_response.borrow_mut() = None;
        self.apply_mount_metadata(&mut mount);
        self.renderer
            .borrow_mut()
            .mount(&mount)
            .map_err(|error| error.to_string())
    }

    fn goto_url(&self, url: &str) -> Result<(), String> {
        let parsed = url::Url::parse(url).map_err(|_| format!("invalid url: {url}"))?;
        if !matches!(parsed.scheme(), "http" | "https") {
            return Err(format!("unsupported url scheme: {}", parsed.scheme()));
        }
        self.cancel_pending_navigation();
        let id = NEXT_DIAL.fetch_add(1, Ordering::Relaxed);
        *self.active_navigation_dial.borrow_mut() = Some(id);
        let dial = Dial {
            task: DialTask::Navigation {
                future: Box::pin(driver::navigate(
                    self.services.agent.clone(),
                    parsed,
                    self.services.overrides(),
                )),
                slot: Arc::clone(&self.pending_navigation),
            },
        };
        DialRegistry::spawn(&self.services.registry, id, dial);
        Ok(())
    }

    fn record_navigation(&self, entry: HistoryEntry) {
        self.history.borrow_mut().push(entry);
    }

    fn restore_entry(&self, entry: &HistoryEntry) -> Result<(), String> {
        match entry {
            // https://url.spec.whatwg.org/#about:blank
            HistoryEntry::Remote(url) if url == BLANK_URL => self.mount_entry(BLANK_URL, ""),
            HistoryEntry::Remote(url) => self.goto_url(url),
            HistoryEntry::Local { url, html } => self.mount_entry(url, html),
        }
    }

    fn with_renderer(
        &self,
        operation: impl FnOnce(&mut EmbeddedRenderer) -> Result<String, renderer::TabError>,
    ) -> Result<String, String> {
        operation(&mut self.renderer.borrow_mut()).map_err(|error| error.to_string())
    }

    fn cancel_pending_navigation(&self) {
        if let Some(id) = self.active_navigation_dial.borrow_mut().take() {
            self.services.registry.cancel(id);
        }
        let _discarded = lock(&self.pending_navigation).take();
    }
}

fn format_remote_value(value: &RemoteValue) -> String {
    match value {
        RemoteValue::Undefined => "undefined".to_owned(),
        RemoteValue::Null => "null".to_owned(),
        RemoteValue::Bool(flag) => flag.to_string(),
        RemoteValue::Number(number) => number.to_string(),
        RemoteValue::String(text) => text.clone(),
        RemoteValue::List(items) => {
            let parts: Vec<String> = items.iter().map(format_remote_value).collect();
            format!("[{}]", parts.join(", "))
        }
        RemoteValue::Map(entries) => {
            let parts: Vec<String> = entries
                .iter()
                .map(|(key, item)| format!("{key}: {}", format_remote_value(item)))
                .collect();
            format!("{{{}}}", parts.join(", "))
        }
        RemoteValue::Node(id) => format!("[Node #{id}]"),
    }
}

fn finite(value: f64, name: &str) -> Result<f64, String> {
    value
        .is_finite()
        .then_some(value)
        .ok_or_else(|| format!("non-finite {name}"))
}

fn js_string_literal(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || c == '\u{2028}' || c == '\u{2029}' => {
                use std::fmt::Write as _;
                let _ = write!(out, "\\u{:04X}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

// https://w3c.github.io/webdriver/#perform-actions
fn input_action_script(event: &InputEvent) -> Result<String, String> {
    let payload = match event {
        InputEvent::PointerMove(PointerEvent { x, y, .. }) => {
            let x = finite(*x, "x")?;
            let y = finite(*y, "y")?;
            format!(
                r#"[{{"type":"pointer","id":"mouse","parameters":{{"pointerType":"mouse"}},"actions":[{{"type":"pointerMove","origin":"viewport","x":{x},"y":{y}}}]}}]"#
            )
        }
        InputEvent::PointerDown(PointerEvent { x, y, button }) => {
            let x = finite(*x, "x")?;
            let y = finite(*y, "y")?;
            format!(
                r#"[{{"type":"pointer","id":"mouse","parameters":{{"pointerType":"mouse"}},"actions":[{{"type":"pointerMove","origin":"viewport","x":{x},"y":{y}}},{{"type":"pointerDown","button":{button}}}]}}]"#
            )
        }
        InputEvent::PointerUp(PointerEvent { x, y, button }) => {
            let x = finite(*x, "x")?;
            let y = finite(*y, "y")?;
            format!(
                r#"[{{"type":"pointer","id":"mouse","parameters":{{"pointerType":"mouse"}},"actions":[{{"type":"pointerMove","origin":"viewport","x":{x},"y":{y}}},{{"type":"pointerUp","button":{button}}}]}}]"#
            )
        }
        InputEvent::DoubleClick(PointerEvent { x, y, button }) => {
            let x = finite(*x, "x")?;
            let y = finite(*y, "y")?;
            format!(
                r#"[{{"type":"pointer","id":"mouse","parameters":{{"pointerType":"mouse"}},"actions":[{{"type":"pointerMove","origin":"viewport","x":{x},"y":{y}}},{{"type":"pointerDown","button":{button},"clickCount":1}},{{"type":"pointerUp","button":{button},"clickCount":1}},{{"type":"pointerDown","button":{button},"clickCount":2}},{{"type":"pointerUp","button":{button},"clickCount":2}}]}}]"#
            )
        }
        InputEvent::Wheel(WheelEvent {
            x,
            y,
            delta_x,
            delta_y,
        }) => {
            let x = finite(*x, "x")?;
            let y = finite(*y, "y")?;
            let dx = finite(*delta_x, "delta-x")?;
            let dy = finite(*delta_y, "delta-y")?;
            format!(
                r#"[{{"type":"wheel","id":"wheel","actions":[{{"type":"scroll","x":{x},"y":{y},"deltaX":{dx},"deltaY":{dy}}}]}}]"#
            )
        }
        InputEvent::KeyDown(key) => {
            let key = js_string_literal(key);
            format!(
                r#"[{{"type":"key","id":"keyboard","actions":[{{"type":"keyDown","value":{key}}}]}}]"#
            )
        }
        InputEvent::KeyUp(key) => {
            let key = js_string_literal(key);
            format!(
                r#"[{{"type":"key","id":"keyboard","actions":[{{"type":"keyUp","value":{key}}}]}}]"#
            )
        }
        InputEvent::InsertText(text) => {
            let text = js_string_literal(text);
            format!(
                r#"[{{"type":"key","id":"keyboard","actions":[{{"type":"insertText","value":{text}}}]}}]"#
            )
        }
    };
    Ok(format!(
        "(function(){{return host.__tbWebDriverActions({payload});}})()"
    ))
}

fn to_event(event: RendererEvent) -> Option<Event> {
    match event {
        RendererEvent::Browser(event) => match event {
            BrowserEvent::Navigated { url, .. } => Some(Event::Navigated(url)),
            BrowserEvent::HistoryUpdated {
                url,
                state,
                handling,
            } => Some(Event::HistoryUpdated((
                url,
                state,
                match handling {
                    HistoryHandling::Push => HostHistoryHandling::Push,
                    HistoryHandling::Replace => HostHistoryHandling::Replace,
                },
            ))),
            BrowserEvent::HistoryTraversal { delta } => Some(Event::HistoryTraversal(delta)),
            BrowserEvent::Load => Some(Event::Load),
            BrowserEvent::DomContentLoaded => Some(Event::DomContentLoaded),
            BrowserEvent::NavigationStarted { .. }
            | BrowserEvent::FrameAdded { .. }
            | BrowserEvent::FrameRemoved
            | BrowserEvent::DocumentOpened
            | BrowserEvent::LoadStopped
            | BrowserEvent::Binding { .. }
            | BrowserEvent::Console { .. }
            | BrowserEvent::ExceptionThrown { .. } => None,
        },
        RendererEvent::Timer(id) => Some(Event::Timer(id.get())),
        RendererEvent::Fetch { status } => Some(Event::Fetch(status)),
        RendererEvent::FetchFailed => Some(Event::FetchFailed),
        RendererEvent::ScriptFailed => Some(Event::ScriptFailed),
    }
}

struct DialRegistry {
    dials: Mutex<HashMap<u64, Dial>>,
}

struct Dial {
    task: DialTask,
}

enum DialTask {
    Subresource {
        future: Pin<Box<dyn Future<Output = Result<DialOutcome, DialFailure>> + Send>>,
        completion: Option<DialCompletion>,
    },
    Navigation {
        future: Pin<Box<dyn Future<Output = Result<driver::NavigateResult, String>> + Send>>,
        slot: PendingNavigation,
    },
}

impl Dial {
    fn poll_once(&mut self, context: &mut TaskContext<'_>) -> Poll<()> {
        match &mut self.task {
            DialTask::Subresource { future, completion } => match future.as_mut().poll(context) {
                Poll::Ready(result) => {
                    if let Some(completion) = completion.take() {
                        completion(result);
                    }
                    Poll::Ready(())
                }
                Poll::Pending => Poll::Pending,
            },
            DialTask::Navigation { future, slot } => match future.as_mut().poll(context) {
                Poll::Ready(result) => {
                    *lock(slot) = Some(result);
                    Poll::Ready(())
                }
                Poll::Pending => Poll::Pending,
            },
        }
    }

    fn fail(&mut self, failure: DialFailure) {
        match &mut self.task {
            DialTask::Subresource { completion, .. } => {
                if let Some(completion) = completion.take() {
                    completion(Err(failure));
                }
            }
            DialTask::Navigation { slot, .. } => {
                *lock(slot) = Some(Err(format!("{failure:?}")));
            }
        }
    }
}

struct DialWaker {
    registry: Weak<DialRegistry>,
    id: u64,
}

impl Wake for DialWaker {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        if let Some(registry) = self.registry.upgrade() {
            lock(ready_queue()).push_back((registry, self.id));
        }
    }
}

impl DialRegistry {
    fn new() -> Self {
        Self {
            dials: Mutex::new(HashMap::new()),
        }
    }

    fn spawn(registry: &Arc<Self>, id: u64, dial: Dial) {
        lock(&registry.dials).insert(id, dial);
        lock(ready_queue()).push_back((Arc::clone(registry), id));
        drain_ready_dials();
    }

    fn cancel(&self, id: u64) {
        let Some(mut dial) = lock(&self.dials).remove(&id) else {
            return;
        };
        dial.fail(DialFailure::Cancelled);
    }
}

type ReadyEntry = (Arc<DialRegistry>, u64);

fn ready_queue() -> &'static Mutex<VecDeque<ReadyEntry>> {
    static READY: OnceLock<Mutex<VecDeque<ReadyEntry>>> = OnceLock::new();
    READY.get_or_init(|| Mutex::new(VecDeque::new()))
}

fn drain_ready_dials() {
    while let Some((registry, id)) = lock(ready_queue()).pop_front() {
        let Some(mut dial) = lock(&registry.dials).remove(&id) else {
            continue;
        };
        let waker = Waker::from(Arc::new(DialWaker {
            registry: Arc::downgrade(&registry),
            id,
        }));
        let mut context = TaskContext::from_waker(&waker);
        if dial.poll_once(&mut context).is_pending() {
            lock(&registry.dials).insert(id, dial);
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

static NEXT_OWNER: AtomicU64 = AtomicU64::new(1);
static NEXT_DIAL: AtomicU64 = AtomicU64::new(1);

struct WasmServices {
    owner: u64,
    context: Arc<ContextState>,
    agent: Agent,
    dialer: Dialer,
    overrides: Mutex<net::RequestOverrides>,
    committed_origin: Mutex<Option<StorageKey>>,
    registry: Arc<DialRegistry>,
}

impl WasmServices {
    fn new(context: Arc<ContextState>, initial_origin: Option<StorageKey>) -> Self {
        let owner = NEXT_OWNER.fetch_add(1, Ordering::Relaxed);
        context.storage.create_session(owner);
        let agent = context.agent_for_owner(owner);
        let dialer = Dialer::new(agent.clone(), Arc::clone(&context.cache));
        Self {
            owner,
            context,
            agent,
            dialer,
            overrides: Mutex::new(net::RequestOverrides::default()),
            committed_origin: Mutex::new(initial_origin),
            registry: Arc::new(DialRegistry::new()),
        }
    }

    fn set_committed_origin(&self, origin: Option<StorageKey>) {
        *lock(&self.committed_origin) = origin;
    }

    fn authorize_storage(&self, origin: &StorageKey) -> Option<StorageKey> {
        let committed = lock(&self.committed_origin);
        committed
            .as_ref()
            .filter(|allowed| *allowed == origin)
            .cloned()
    }

    fn set_identity(&self, identity: Option<net::ValidIdentity>) {
        lock(&self.overrides).identity = identity;
    }

    fn identity(&self) -> net::ValidIdentity {
        lock(&self.overrides)
            .identity
            .clone()
            .unwrap_or_else(|| self.context.identity.clone())
    }

    fn overrides(&self) -> net::RequestOverrides {
        lock(&self.overrides).clone()
    }
}

impl NetworkHost for WasmServices {
    fn start_dial(&self, request: DialRequest, completion: DialCompletion) -> DialCancellation {
        let Some(initiator) = request.initiator.to_url().map(|url| url.origin()) else {
            completion(Err(DialFailure::Connect));
            return Box::new(|| {});
        };
        let id = NEXT_DIAL.fetch_add(1, Ordering::Relaxed);
        let dialer = self.dialer.clone();
        let owner = self.owner;
        let overrides = self.overrides();
        let dial = Dial {
            task: DialTask::Subresource {
                future: Box::pin(async move {
                    dialer
                        .dial(
                            &request,
                            &initiator,
                            owner,
                            overrides,
                            &Unlimited,
                            &BufferedOnly,
                        )
                        .await
                }),
                completion: Some(completion),
            },
        };
        DialRegistry::spawn(&self.registry, id, dial);
        let registry = Arc::clone(&self.registry);
        Box::new(move || registry.cancel(id))
    }
}

impl StorageHost for WasmServices {
    fn cookies_for(&self, url: &url::Url, partition_key: Option<&str>) -> String {
        self.context.agent.cookies_for_partition(url, partition_key)
    }

    fn set_cookie(&self, value: &str, url: &url::Url, partition_key: Option<&str>) {
        let _stored = self
            .context
            .agent
            .set_cookie_partition(value, url, partition_key);
    }

    fn cookie_store_records(
        &self,
        url: &url::Url,
        partition_key: Option<&str>,
    ) -> Vec<renderer::ScriptCookie> {
        self.context
            .agent
            .script_cookie_records_partition(url, partition_key)
            .into_iter()
            .map(|record| renderer::ScriptCookie::from_record(&record))
            .collect()
    }

    fn cookie_store_store(
        &self,
        write: &net::ScriptCookieWrite,
        url: &url::Url,
        partition_key: Option<&str>,
    ) {
        self.context
            .agent
            .set_script_cookie_partition(write, url, partition_key);
    }

    fn remote_session_get(
        &self,
        _window: renderer::WindowId,
        _origin: &StorageKey,
        _key: &str,
    ) -> Option<String> {
        None
    }

    fn storage_get(&self, kind: StorageKind, origin: &StorageKey, key: &str) -> Option<String> {
        let authorized = self.authorize_storage(origin)?;
        self.context.storage.get(kind, self.owner, &authorized, key)
    }

    fn storage_keys(&self, kind: StorageKind, origin: &StorageKey) -> Vec<String> {
        let Some(authorized) = self.authorize_storage(origin) else {
            return Vec::new();
        };
        self.context.storage.keys(kind, self.owner, &authorized)
    }

    fn storage_set(
        &self,
        kind: StorageKind,
        origin: &StorageKey,
        _url: &str,
        key: &str,
        value: &str,
        _source: renderer::FrameId,
    ) -> Result<Option<StorageChange>, renderer::StorageError> {
        let Some(authorized) = self.authorize_storage(origin) else {
            return Ok(None);
        };
        self.context
            .storage
            .set(kind, self.owner, &authorized, key, value)
    }

    fn storage_remove(
        &self,
        kind: StorageKind,
        origin: &StorageKey,
        _url: &str,
        key: &str,
        _source: renderer::FrameId,
    ) -> Option<StorageChange> {
        let authorized = self.authorize_storage(origin)?;
        self.context
            .storage
            .remove(kind, self.owner, &authorized, key)
    }

    fn storage_clear(
        &self,
        kind: StorageKind,
        origin: &StorageKey,
        _url: &str,
        _source: renderer::FrameId,
    ) -> Option<StorageChange> {
        let authorized = self.authorize_storage(origin)?;
        self.context.storage.clear(kind, self.owner, &authorized)
    }

    fn create_object_url(
        &self,
        scope: u64,
        origin: &renderer::SerializedOrigin,
        contents: String,
        content_type: String,
    ) -> Option<String> {
        let origin = match origin {
            renderer::SerializedOrigin::Tuple(origin) => Some(origin.clone()),
            renderer::SerializedOrigin::Opaque => None,
        };
        self.context
            .object_urls
            .create(self.owner, scope, origin, contents, content_type)
    }

    fn resolve_object_url(
        &self,
        scope: u64,
        origin: &renderer::SerializedOrigin,
        url: &str,
    ) -> Option<renderer::BlobRecord> {
        let origin = match origin {
            renderer::SerializedOrigin::Tuple(origin) => Some(origin),
            renderer::SerializedOrigin::Opaque => None,
        };
        self.context
            .object_urls
            .resolve(self.owner, scope, origin, url)
    }

    fn revoke_object_url(&self, scope: u64, origin: &renderer::SerializedOrigin, url: &str) {
        let origin = match origin {
            renderer::SerializedOrigin::Tuple(origin) => Some(origin),
            renderer::SerializedOrigin::Opaque => None,
        };
        self.context
            .object_urls
            .revoke(self.owner, scope, origin, url);
    }

    fn unload_object_urls(&self, scope: u64) {
        self.context.object_urls.unload_scope(self.owner, scope);
    }
}

impl BrowsingContextHost for WasmServices {
    fn window_open(
        &self,
        _url: Option<&url::Url>,
        _target: &renderer::TargetName,
        _opener: renderer::OpenerPolicy,
        _source: &renderer::NavigationSource,
    ) -> Option<renderer::OpenedWindow> {
        None
    }

    fn navigate_named(
        &self,
        _name: &renderer::ContextName,
        _url: Option<&url::Url>,
        _opener: renderer::OpenerPolicy,
        _source: &renderer::NavigationSource,
    ) -> Option<renderer::WindowId> {
        None
    }

    fn set_window_name(&self, _change: renderer::NameChange) {}

    fn window_close(&self, _window: renderer::WindowId) {}

    fn window_opener(&self) -> Option<renderer::WindowId> {
        None
    }

    fn window_post_message(&self, _window: renderer::WindowId, _message: renderer::PostedMessage) {}
}

impl MessagingHost for WasmServices {
    fn broadcast_post(&self, _origin: &StorageKey, _name: &str, _payload: &str, _channel: u64) {}
}

impl Drop for WasmServices {
    fn drop(&mut self) {
        let ids: Vec<u64> = lock(&self.registry.dials).keys().copied().collect();
        for id in ids {
            self.registry.cancel(id);
        }
        self.context.storage.remove_session(self.owner);
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Context, ContextState, Cookie, GuestContext, GuestTab, HistoryEntry, InputEvent,
        NavigationResponse, OriginStorage, PointerEvent, StorageEntry, StorageKey, StorageState,
        Tab, WitHistoryEntry, WitTabState,
    };
    use std::sync::Arc;

    type CookieRow = (
        String,
        String,
        String,
        String,
        bool,
        bool,
        bool,
        String,
        Option<i64>,
        Option<String>,
    );

    fn context() -> Context {
        Context {
            state: Arc::new(ContextState::new(net::ValidIdentity::default())),
        }
    }

    fn store_cookie(context: &Context, url: &str, header: &str) {
        let parsed = url::Url::parse(url).expect("a valid url");
        assert!(
            context.state.agent.store_cookie_http(header, &parsed),
            "{header}"
        );
    }

    fn cookie_rows(state: &StorageState) -> Vec<CookieRow> {
        let mut rows: Vec<CookieRow> = state
            .cookies
            .iter()
            .map(|cookie: &Cookie| {
                (
                    cookie.name.clone(),
                    cookie.value.clone(),
                    cookie.domain.clone(),
                    cookie.path.clone(),
                    cookie.host_only,
                    cookie.secure,
                    cookie.http_only,
                    cookie.same_site.clone(),
                    cookie.expires,
                    cookie.partition_key.clone(),
                )
            })
            .collect();
        rows.sort();
        rows
    }

    fn origin_rows(groups: &[OriginStorage]) -> Vec<(String, String, String)> {
        let mut rows = Vec::new();
        for group in groups {
            for entry in &group.entries {
                rows.push((group.origin.clone(), entry.key.clone(), entry.value.clone()));
            }
        }
        rows.sort();
        rows
    }

    fn history_rows(state: &WitTabState) -> Vec<(bool, String, String)> {
        state
            .history
            .iter()
            .map(|entry| match entry {
                WitHistoryEntry::Remote(url) => (false, url.clone(), String::new()),
                WitHistoryEntry::Local((url, html)) => (true, url.clone(), html.clone()),
            })
            .collect()
    }

    fn tab(context: &Arc<ContextState>, url: &str) -> Tab {
        Tab::in_context(
            Arc::clone(context),
            url.to_owned(),
            "<html><body>page</body></html>".to_owned(),
        )
        .expect("a mounted tab")
    }

    struct MockTransport {
        status: u16,
        headers: Vec<(String, String)>,
        body: &'static [u8],
    }

    impl net::Transport for MockTransport {
        fn exchange(
            &self,
            _request: net::WireRequest,
            _budget: net::HopBudget,
        ) -> std::pin::Pin<
            Box<
                dyn std::future::Future<Output = Result<net::WireResponse, net::NetError>>
                    + Send
                    + '_,
            >,
        > {
            let mut headers = net::HeaderMap::new();
            for (name, value) in &self.headers {
                headers
                    .insert(name, value.as_bytes().to_vec())
                    .expect("a valid response header");
            }
            let status = self.status;
            let body = bytes::Bytes::from_static(self.body);
            Box::pin(async move {
                Ok(net::WireResponse {
                    status,
                    headers,
                    body: net::buffered_body(body),
                    http2: false,
                })
            })
        }
    }

    fn context_with_transport(transport: Arc<dyn net::Transport>) -> Arc<ContextState> {
        let mut state = ContextState::new(net::ValidIdentity::default());
        state.test_transport = Some(transport);
        Arc::new(state)
    }

    fn drive_navigation(tab: &Tab) {
        for _ in 0..16 {
            super::drain_ready_dials();
            if super::lock(&tab.pending_navigation).is_some() {
                tab.step();
                return;
            }
        }
        panic!("the navigation dial did not settle");
    }

    #[test]
    fn viewport_persists_across_a_local_mount() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = tab(&context, "https://one.test/page");
        tab.set_viewport(1280, 720).expect("viewport");
        tab.mount(
            "https://two.test/next".to_owned(),
            "<html><body>next</body></html>".to_owned(),
        )
        .expect("mount");

        assert_eq!(
            tab.eval("window.innerWidth".to_owned())
                .expect("innerWidth"),
            "1280",
            "a local mount forgets the tab viewport width"
        );
        assert_eq!(
            tab.eval("window.innerHeight".to_owned())
                .expect("innerHeight"),
            "720",
            "a local mount forgets the tab viewport height"
        );
    }

    #[test]
    fn init_scripts_run_in_registration_order_before_inline_scripts() {
        let context = context();
        context.add_init_script("window.__log = ['context']".to_owned());
        let tab = tab(&context.state, "https://one.test/page");
        tab.add_init_script("window.__log.push('tab')".to_owned());
        tab.mount(
            "https://two.test/next".to_owned(),
            "<html><body><script>window.__log.push('inline')</script></body></html>".to_owned(),
        )
        .expect("mount");

        assert_eq!(
            tab.eval("window.__log.join(',')".to_owned()).expect("log"),
            "context,tab,inline",
            "init scripts run out of order or after the document's inline script"
        );
    }

    #[test]
    fn last_response_reports_the_http_navigation_and_resets_on_local_mount() {
        let transport = Arc::new(MockTransport {
            status: 203,
            headers: vec![
                ("content-type".to_owned(), "text/html".to_owned()),
                ("x-test".to_owned(), "one".to_owned()),
            ],
            body: b"<html><body>network</body></html>",
        });
        let context = context_with_transport(transport);
        let tab = tab(&context, "https://start.test/");

        tab.goto("https://example.test/page".to_owned())
            .expect("goto");
        drive_navigation(&tab);

        let response: NavigationResponse = tab.last_response().expect("a network response");
        assert_eq!(response.status, 203);
        assert_eq!(response.url, "https://example.test/page");
        let headers: Vec<(String, String)> = response
            .headers
            .into_iter()
            .map(|header| (header.name, header.value))
            .collect();
        assert!(
            headers.contains(&("x-test".to_owned(), "one".to_owned())),
            "the navigation response drops a header: {headers:?}"
        );
        assert!(
            headers.contains(&("content-type".to_owned(), "text/html".to_owned())),
            "the navigation response drops content-type: {headers:?}"
        );
        assert_eq!(
            tab.text().expect("text"),
            "network",
            "goto did not mount the fetched body"
        );

        tab.mount(
            "https://local.test/".to_owned(),
            "<html><body>local</body></html>".to_owned(),
        )
        .expect("mount");
        assert!(
            tab.last_response().is_none(),
            "a local mount keeps the previous network response"
        );
    }

    #[test]
    fn double_click_dispatches_a_trusted_dblclick_event() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = tab(&context, "https://one.test/page");
        tab.eval(
            "window.__trusted = null; document.addEventListener('dblclick', event => { window.__trusted = event.isTrusted; }, true);".to_owned(),
        )
        .expect("listener");
        tab.dispatch_input(InputEvent::DoubleClick(PointerEvent {
            x: 4.0,
            y: 4.0,
            button: 0,
        }))
        .expect("dispatch");

        assert_eq!(
            tab.eval("window.__trusted".to_owned()).expect("trusted"),
            "true",
            "a double click does not dispatch a trusted dblclick event"
        );
    }

    #[test]
    fn storage_state_round_trips_cookies_and_origin_storage() {
        let source = context();
        store_cookie(
            &source,
            "https://app.test/",
            "session=abc; Path=/; HttpOnly; SameSite=Lax",
        );
        store_cookie(
            &source,
            "https://app.test/",
            "persist=def; Path=/; Max-Age=3600; Secure; SameSite=Strict",
        );
        store_cookie(&source, "https://app.test/", "default=ghi; Path=/");
        let chips = url::Url::parse("https://app.test/").expect("a valid url");
        assert!(source.state.agent.set_cookie_partition(
            "chips=jkl; Path=/; Secure; Partitioned; SameSite=None",
            &chips,
            Some("https://top.test"),
        ));

        let one = StorageKey::parse("https://one.test").expect("a tuple origin");
        let two = StorageKey::parse("https://two.test").expect("a tuple origin");
        let _ = source.state.storage.local().set(&one, "a", "1");
        let _ = source.state.storage.local().set(&two, "b", "2");
        let _ = source.state.storage.indexed_db().set(&one, "c", "3");
        let _ = source.state.storage.indexed_db().set(&two, "d", "4");

        let exported = source.export_storage_state();
        assert_eq!(exported.cookies.len(), 4);
        assert_eq!(exported.local_storage.len(), 2);
        assert_eq!(exported.indexed_db.len(), 2);
        assert_eq!(
            exported
                .cookies
                .iter()
                .find(|cookie| cookie.name == "session")
                .expect("the session cookie")
                .expires,
            None
        );
        assert!(
            exported
                .cookies
                .iter()
                .find(|cookie| cookie.name == "persist")
                .expect("the persistent cookie")
                .expires
                .is_some()
        );
        assert_eq!(
            exported
                .cookies
                .iter()
                .find(|cookie| cookie.name == "chips")
                .expect("the partitioned cookie")
                .partition_key
                .as_deref(),
            Some("https://top.test")
        );

        let target = context();
        target
            .import_storage_state(StorageState {
                cookies: exported.cookies.clone(),
                local_storage: exported.local_storage.clone(),
                indexed_db: exported.indexed_db.clone(),
            })
            .expect("import");

        let restored = target.export_storage_state();
        assert_eq!(
            cookie_rows(&restored),
            cookie_rows(&exported),
            "import drops a cookie field, including a session cookie or partition key"
        );
        assert_eq!(
            origin_rows(&restored.local_storage),
            origin_rows(&exported.local_storage),
            "import drops a localStorage origin or entry"
        );
        assert_eq!(
            origin_rows(&restored.indexed_db),
            origin_rows(&exported.indexed_db),
            "import drops an IndexedDB origin or entry"
        );
    }

    #[test]
    fn import_storage_state_rejects_invalid_values_without_mutating_the_context() {
        let source = context();
        store_cookie(
            &source,
            "https://app.test/",
            "session=abc; Path=/; HttpOnly",
        );
        let _ = source.state.storage.local().set(
            &StorageKey::parse("https://app.test").expect("origin"),
            "k",
            "v",
        );

        let target = context();
        store_cookie(&target, "https://keep.test/", "keep=1; Path=/");
        let before = target.export_storage_state();

        let mut bad_same_site = source.export_storage_state();
        bad_same_site.cookies[0].same_site = "strict".to_owned();
        assert!(
            target.import_storage_state(bad_same_site).is_err(),
            "import accepts a same-site spelling it should reject"
        );
        assert_eq!(
            cookie_rows(&target.export_storage_state()),
            cookie_rows(&before),
            "a rejected import clears or replaces the existing cookies"
        );

        let mut bad_local = source.export_storage_state();
        bad_local.local_storage[0].origin = "not an origin".to_owned();
        assert!(
            target.import_storage_state(bad_local).is_err(),
            "import silently drops an invalid localStorage origin"
        );

        let mut bad_indexed = source.export_storage_state();
        bad_indexed.indexed_db = vec![OriginStorage {
            origin: "about:blank".to_owned(),
            entries: Vec::new(),
        }];
        assert!(
            target.import_storage_state(bad_indexed).is_err(),
            "import silently drops an invalid IndexedDB origin"
        );
        assert_eq!(
            origin_rows(&target.export_storage_state().local_storage),
            Vec::new(),
            "a rejected import leaves partial localStorage behind"
        );
    }

    #[test]
    fn tab_state_round_trips_history_index_and_session_storage() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let source = tab(&context, "https://one.test/page");
        let one = StorageKey::parse("https://one.test").expect("a tuple origin");
        let two = StorageKey::parse("https://two.test").expect("a tuple origin");
        let _ = context.storage.session().set(source.owner, &one, "a", "1");
        let _ = context.storage.session().set(source.owner, &two, "b", "2");
        {
            let mut history = source.history.borrow_mut();
            history.push(HistoryEntry::Local {
                url: "https://local.test/other".to_owned(),
                html: "<p>other</p>".to_owned(),
            });
            history.push(HistoryEntry::Remote("https://remote.test/next".to_owned()));
            assert!(history.step_back().is_some());
        }
        let exported = source.export_tab_state().expect("export");
        assert_eq!(exported.url, "https://one.test/page");
        assert_eq!(exported.history.len(), 3);
        assert_eq!(exported.history_index, 1);
        assert_eq!(origin_rows(&exported.session_storage).len(), 2);

        let target = tab(&context, "https://one.test/page");
        target.import_tab_state(exported.clone()).expect("import");
        let restored = target.export_tab_state().expect("export");
        assert_eq!(restored.url, exported.url);
        assert_eq!(
            history_rows(&restored),
            history_rows(&exported),
            "import loses a remote or local history entry"
        );
        assert_eq!(
            restored.history_index, exported.history_index,
            "import resets the history index"
        );
        assert_eq!(
            origin_rows(&restored.session_storage),
            origin_rows(&exported.session_storage),
            "import drops a sessionStorage origin or entry"
        );
        assert!(target.can_go_back());
        assert!(target.can_go_forward());

        assert!(target.back().expect("back"));
        assert_eq!(
            target.history.borrow().index,
            0,
            "back does not move through imported history"
        );
        assert!(target.can_go_forward());
        assert!(target.forward().expect("forward"));
        assert_eq!(
            target.history.borrow().index,
            1,
            "forward does not move through imported history"
        );
        assert!(target.can_go_back());
        assert!(target.can_go_forward());
    }

    #[test]
    fn goto_to_the_current_url_keeps_forward_history() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = tab(&context, "https://one.test/page");
        tab.import_tab_state(WitTabState {
            url: "https://one.test/page".to_owned(),
            history: vec![
                WitHistoryEntry::Local((
                    "https://one.test/page".to_owned(),
                    "<html></html>".to_owned(),
                )),
                WitHistoryEntry::Local((
                    "https://one.test/other".to_owned(),
                    "<html></html>".to_owned(),
                )),
                WitHistoryEntry::Remote("https://remote.test/next".to_owned()),
            ],
            history_index: 1,
            session_storage: Vec::new(),
        })
        .expect("import");

        tab.record_navigation(HistoryEntry::Remote("https://one.test/other".to_owned()));
        assert_eq!(
            tab.history.borrow().entries.len(),
            3,
            "goto duplicates the current URL or truncates forward history"
        );
        assert_eq!(tab.history.borrow().index, 1);
        assert!(tab.can_go_forward());
    }

    #[test]
    fn import_tab_state_rejects_invalid_index_and_origin() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let source = tab(&context, "https://one.test/page");
        source
            .history
            .borrow_mut()
            .push(HistoryEntry::Remote("https://remote.test/next".to_owned()));
        let exported = source.export_tab_state().expect("export");

        let target = tab(&context, "https://one.test/page");
        let before = target.export_tab_state().expect("export");

        let mut bad_index = WitTabState {
            url: exported.url,
            history: vec![WitHistoryEntry::Remote(
                "https://remote.test/next".to_owned(),
            )],
            history_index: 1,
            session_storage: Vec::new(),
        };
        assert!(
            target.import_tab_state(bad_index.clone()).is_err(),
            "import accepts a history index equal to the history length"
        );
        bad_index.history_index = 0;
        bad_index.session_storage = vec![OriginStorage {
            origin: "not an origin".to_owned(),
            entries: Vec::new(),
        }];
        assert!(
            target.import_tab_state(bad_index).is_err(),
            "import silently drops an invalid sessionStorage origin"
        );
        assert!(
            target
                .import_tab_state(WitTabState {
                    url: "not a url".to_owned(),
                    history: Vec::new(),
                    history_index: 0,
                    session_storage: Vec::new(),
                })
                .is_err(),
            "import accepts a URL that does not parse"
        );
        assert!(
            target
                .import_tab_state(WitTabState {
                    url: String::new(),
                    history: Vec::new(),
                    history_index: 0,
                    session_storage: Vec::new(),
                })
                .is_err(),
            "import accepts a tab with no URL and no history"
        );

        assert_eq!(
            history_rows(&target.export_tab_state().expect("export")),
            history_rows(&before),
            "a rejected import replaces the tab history"
        );
        assert_eq!(
            u32::try_from(target.history.borrow().index).expect("a small index"),
            before.history_index
        );
    }

    #[test]
    fn import_tab_state_rejects_invalid_history_url_without_mutating() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = tab(&context, "https://one.test/page");
        let one = StorageKey::parse("https://one.test").expect("a tuple origin");
        let _ = context.storage.session().set(tab.owner, &one, "keep", "1");
        let before = tab.export_tab_state().expect("export");

        let result = tab.import_tab_state(WitTabState {
            url: "https://two.test/other".to_owned(),
            history: vec![
                WitHistoryEntry::Remote("https://two.test/other".to_owned()),
                WitHistoryEntry::Local(("not a url".to_owned(), "<p>bad</p>".to_owned())),
            ],
            history_index: 0,
            session_storage: vec![OriginStorage {
                origin: "https://one.test".to_owned(),
                entries: vec![StorageEntry {
                    key: "keep".to_owned(),
                    value: "2".to_owned(),
                }],
            }],
        });
        assert_eq!(
            result,
            Err("invalid history url: not a url".to_owned()),
            "import accepts an invalid URL inside the history"
        );

        let after = tab.export_tab_state().expect("export");
        assert_eq!(
            history_rows(&after),
            history_rows(&before),
            "a rejected import replaces the tab history"
        );
        assert_eq!(after.history_index, before.history_index);
        assert_eq!(
            origin_rows(&after.session_storage),
            origin_rows(&before.session_storage),
            "a rejected import replaces sessionStorage"
        );
    }

    #[test]
    fn import_tab_state_seeds_history_from_the_url_when_empty() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = tab(&context, "https://one.test/page");
        tab.import_tab_state(WitTabState {
            url: "https://seeded.test/page".to_owned(),
            history: Vec::new(),
            history_index: 0,
            session_storage: Vec::new(),
        })
        .expect("import");

        let history = tab.history.borrow();
        assert_eq!(history.entries.len(), 1);
        assert_eq!(history.index, 0);
        assert_eq!(
            history.entries[0].url(),
            "https://seeded.test/page",
            "import does not seed the history from a non-empty URL"
        );
    }

    #[test]
    fn import_tab_state_restores_metadata_without_navigating() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = tab(&context, "https://one.test/page");
        tab.import_tab_state(WitTabState {
            url: "https://two.test/next".to_owned(),
            history: vec![
                WitHistoryEntry::Local((
                    "https://one.test/page".to_owned(),
                    "<p>one</p>".to_owned(),
                )),
                WitHistoryEntry::Remote("https://two.test/next".to_owned()),
            ],
            history_index: 1,
            session_storage: Vec::new(),
        })
        .expect("import");

        assert_eq!(
            tab.url().expect("url"),
            "https://one.test/page",
            "import starts a navigation to the restored entry"
        );
        assert!(
            tab.active_navigation_dial.borrow().is_none(),
            "import starts a navigation dial"
        );
    }

    #[test]
    fn reload_restores_the_current_entry_without_touching_history() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = tab(&context, "https://one.test/page");
        tab.import_tab_state(WitTabState {
            url: "https://two.test/next".to_owned(),
            history: vec![
                WitHistoryEntry::Local((
                    "https://one.test/page".to_owned(),
                    "<p>one</p>".to_owned(),
                )),
                WitHistoryEntry::Local((
                    "https://two.test/next".to_owned(),
                    "<p>two</p>".to_owned(),
                )),
            ],
            history_index: 1,
            session_storage: Vec::new(),
        })
        .expect("import");

        tab.reload().expect("reload");

        {
            let history = tab.history.borrow();
            assert_eq!(
                history.entries.len(),
                2,
                "reload duplicates or truncates the history"
            );
            assert_eq!(history.index, 1, "reload moves the history index");
        }
        assert_eq!(
            tab.url().expect("url"),
            "https://two.test/next",
            "reload does not restore the current entry"
        );
        assert_eq!(
            tab.text().expect("text"),
            "two",
            "reload does not mount the current entry"
        );
    }

    #[test]
    fn reload_of_a_blank_entry_mounts_the_blank_document() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = tab(&context, "https://one.test/page");
        tab.import_tab_state(WitTabState {
            url: "about:blank".to_owned(),
            history: vec![WitHistoryEntry::Remote("about:blank".to_owned())],
            history_index: 0,
            session_storage: Vec::new(),
        })
        .expect("import");

        tab.reload().expect("reload");

        assert_eq!(tab.url().expect("url"), "about:blank");
        assert_eq!(tab.text().expect("text"), "");
        assert!(
            tab.active_navigation_dial.borrow().is_none(),
            "reload of about:blank starts a network navigation"
        );
    }
}
