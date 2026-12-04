mod ax;
mod driver;
mod host_transport;
mod input;
mod windows;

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
    BrowserEvent, BrowsingContextHost, DeviceScaleFactor, DialCancellation, DialCompletion,
    DialFailure, DialOutcome, DialRequest, EmbeddedRenderer, HistoryHandling, MessagingHost, Mount,
    NetworkHost, RemoteValue, RendererEvent, StorageChange, StorageHost, StorageKey, StorageKind,
    Viewport,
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
    AxNode, AxTree, AxTreeOptions, ConsoleLevel as WitConsoleLevel, ContentSize, Cookie, DomError,
    Event, Exception as WitException, Frame as WitFrame, FrameEvent, Guest, GuestContext, GuestTab,
    HistoryEntry as WitHistoryEntry, HistoryHandling as HostHistoryHandling, InputEvent,
    NavigationResponse, NavigationStart, NodeHandle, NodeState, OpenedTab, OriginStorage, Rect,
    RenderedFrame, ScreenshotFormat as WitScreenshotFormat, ScreenshotRequest, StorageEntry,
    StorageState, Tab as ExportTab, TabState as WitTabState, UploadFile,
};
use crate::bindings::tinybrowser::browser::types::{FetchError, FetchResponse, Header};
use crate::host_transport::HostTransport;
use crate::windows::{QueuedEvent, WindowInit, WindowRecord, WindowTable};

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
    windows: WindowTable,
    time_zone: renderer::TimeZone,
    #[cfg(test)]
    test_transport: Option<Arc<dyn Transport>>,
    #[cfg(test)]
    prompts: Mutex<Vec<PromptCall>>,
    #[cfg(test)]
    prompt_answers: Mutex<VecDeque<renderer::PromptOutcome>>,
}

#[cfg(test)]
type PromptCall = (u64, renderer::PromptKind, String, Option<String>);

impl ContextState {
    fn new(identity: net::ValidIdentity) -> Self {
        Self::with_time_zone(identity, renderer::TimeZone::host())
    }

    fn with_time_zone(identity: net::ValidIdentity, time_zone: renderer::TimeZone) -> Self {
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
            windows: WindowTable::default(),
            time_zone,
            #[cfg(test)]
            test_transport: None,
            #[cfg(test)]
            prompts: Mutex::new(Vec::new()),
            #[cfg(test)]
            prompt_answers: Mutex::new(VecDeque::new()),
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

    #[cfg(test)]
    fn prompt(
        &self,
        frame: renderer::FrameId,
        kind: renderer::PromptKind,
        message: &str,
        default_value: Option<&str>,
    ) -> renderer::PromptOutcome {
        lock(&self.prompts).push((
            frame.get(),
            kind,
            message.to_owned(),
            default_value.map(str::to_owned),
        ));
        lock(&self.prompt_answers)
            .pop_front()
            .unwrap_or(renderer::PromptOutcome::Dismissed)
    }
}

#[cfg(not(test))]
fn host_prompt(
    frame: renderer::FrameId,
    kind: renderer::PromptKind,
    message: &str,
    default_value: Option<&str>,
) -> renderer::PromptOutcome {
    use crate::bindings::tinybrowser::browser::types::{
        PromptKind as WitPromptKind, PromptOutcome as WitPromptOutcome,
    };
    let kind = match kind {
        renderer::PromptKind::Alert => WitPromptKind::Alert,
        renderer::PromptKind::Confirm => WitPromptKind::Confirm,
        renderer::PromptKind::Prompt => WitPromptKind::Prompt,
    };
    match crate::bindings::tinybrowser::browser::host::user_prompt(
        frame.get(),
        kind,
        message,
        default_value,
    ) {
        WitPromptOutcome::Accepted(text) => renderer::PromptOutcome::Accepted { text },
        WitPromptOutcome::Dismissed => renderer::PromptOutcome::Dismissed,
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
    fn new(user_agent: Option<String>, time_zone: Option<String>) -> Result<Self, String> {
        let identity = match user_agent {
            Some(spec) => {
                net::ValidIdentity::parse_spec(&spec).map_err(|error| error.to_string())?
            }
            None => net::ValidIdentity::default(),
        };
        let time_zone = match time_zone {
            Some(name) => renderer::TimeZoneId::parse(&name)
                .map(renderer::TimeZone::parse)
                .map_err(|error| error.to_string())?,
            None => renderer::TimeZone::host(),
        };
        Ok(Self {
            state: Arc::new(ContextState::with_time_zone(identity, time_zone)),
        })
    }

    fn user_agent(&self) -> String {
        self.state.agent.identity().user_agent.as_str().to_owned()
    }

    fn open_tab(&self, url: String, html: String) -> Result<ExportTab, String> {
        let tab = Tab::in_context(Arc::clone(&self.state), &url, &html)?;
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

    fn add_init_script(&self, script: String) -> u64 {
        let id = self
            .state
            .next_init_script_id
            .fetch_add(1, Ordering::Relaxed);
        lock(&self.state.init_scripts).push((id, script));
        id
    }

    fn remove_init_script(&self, id: u64) {
        lock(&self.state.init_scripts).retain(|(script_id, _)| *script_id != id);
    }

    fn clear_cache(&self) {
        self.state.cache.clear();
    }

    fn set_cache_disabled(&self, disabled: bool) {
        self.state.cache.set_disabled(disabled);
    }

    fn take_opened_tabs(&self) -> Vec<OpenedTab> {
        materialize_opened_tabs(&self.state)
            .into_iter()
            .map(|(id, opener, tab)| OpenedTab {
                id,
                opener,
                tab: ExportTab::new(tab),
            })
            .collect()
    }

    fn take_closed_tabs(&self) -> Vec<u64> {
        self.state.windows.take_closed()
    }
}

fn materialize_opened_tabs(state: &Arc<ContextState>) -> Vec<(u64, Option<u64>, Tab)> {
    let mut tabs = Vec::new();
    for (id, url) in state.windows.take_opened() {
        let Some(record) = state.windows.record(id) else {
            continue;
        };
        let opener = lock(&record).opener;
        let Ok(tab) = Tab::with_window(Arc::clone(state), WindowInit { id, record }, BLANK_URL, "")
        else {
            continue;
        };
        if let Some(url) = url
            && url.as_str() != BLANK_URL
            && let Err(error) = tab.start_navigation(url)
        {
            tab.navigation_errors.borrow_mut().push(error);
        }
        tabs.push((id, opener, tab));
    }
    tabs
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
    window: Arc<Mutex<WindowRecord>>,
    renderer: RefCell<EmbeddedRenderer>,
    pending_navigation: PendingNavigation,
    active_navigation_dial: RefCell<Option<u64>>,
    navigation_errors: RefCell<Vec<String>>,
    history: RefCell<TabHistory>,
    viewport: RefCell<Option<Viewport>>,
    init_scripts: RefCell<Vec<(u64, String)>>,
    bindings: RefCell<Vec<String>>,
    last_response: RefCell<Option<NavigationResponse>>,
}

impl GuestTab for Tab {
    fn new(url: String, html: String) -> Result<Self, String> {
        Self::in_context(Arc::clone(default_context()), &url, &html)
    }

    fn mount(&self, url: String, html: String) -> Result<(), String> {
        self.mount_entry(&url, &html)?;
        self.history
            .borrow_mut()
            .push(HistoryEntry::Local { url, html });
        Ok(())
    }

    fn goto(&self, url: String) -> Result<(), String> {
        self.ensure_open()?;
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
        self.ensure_open()?;
        self.with_renderer(|renderer| renderer.eval("location.href"))
    }

    fn last_response(&self) -> Option<NavigationResponse> {
        self.last_response.borrow().clone()
    }

    fn add_init_script(&self, script: String) -> u64 {
        let id = self
            .context
            .next_init_script_id
            .fetch_add(1, Ordering::Relaxed);
        self.init_scripts.borrow_mut().push((id, script));
        id
    }

    fn remove_init_script(&self, id: u64) {
        self.init_scripts
            .borrow_mut()
            .retain(|(script_id, _)| *script_id != id);
    }

    fn add_binding(&self, name: String) {
        if !self.bindings.borrow().contains(&name) {
            self.bindings.borrow_mut().push(name.clone());
        }
        self.renderer.borrow_mut().add_binding(&name);
    }

    fn eval(&self, source: String) -> Result<String, String> {
        self.ensure_open()?;
        self.with_renderer(|renderer| renderer.eval(&source))
    }

    fn eval_bounded(&self, source: String, timeout_ms: u64) -> Result<String, String> {
        self.ensure_open()?;
        let timeout = Duration::from_millis(timeout_ms.max(1));
        self.renderer
            .borrow_mut()
            .execute(&source, Some(timeout))
            .map(|value| format_remote_value(&value))
            .map_err(|error| error.to_string())
    }

    fn eval_in(&self, frame: u64, source: String) -> Result<String, String> {
        self.ensure_open()?;
        self.renderer
            .borrow_mut()
            .eval_in(renderer::FrameId::new(frame), &source)
            .map_err(|error| error.to_string())
    }

    fn eval_bounded_in(
        &self,
        frame: u64,
        source: String,
        timeout_ms: u64,
    ) -> Result<String, String> {
        self.ensure_open()?;
        let timeout = Duration::from_millis(timeout_ms.max(1));
        self.renderer
            .borrow_mut()
            .execute_in(renderer::FrameId::new(frame), &source, Some(timeout))
            .map(|value| format_remote_value(&value))
            .map_err(|error| error.to_string())
    }

    fn frames(&self) -> Result<Vec<WitFrame>, String> {
        self.ensure_open()?;
        let renderer = self.renderer.borrow_mut();
        let mut frames = Vec::new();
        for (id, parent) in self.services.frames() {
            let url = renderer
                .document_state(renderer::FrameId::new(id))
                .map_err(|error| error.to_string())?
                .url;
            frames.push(WitFrame { id, parent, url });
        }
        Ok(frames)
    }

    fn content_size(&self, frame: u64) -> Result<ContentSize, String> {
        self.ensure_open()?;
        ax::content_size(self, frame)
    }

    fn document_generation(&self, frame: u64) -> Result<u64, String> {
        self.ensure_open()?;
        self.renderer
            .borrow()
            .document_generation(renderer::FrameId::new(frame))
            .map_err(|error| error.to_string())
    }

    fn ax_tree(&self, options: Option<AxTreeOptions>) -> Result<AxTree, String> {
        ax::ax_tree(self, options)
    }

    fn ax_node(&self, node: NodeHandle) -> Result<AxNode, DomError> {
        ax::ax_node(self, node)
    }

    fn node_box(&self, node: NodeHandle) -> Result<Option<Rect>, DomError> {
        ax::node_box(self, node)
    }

    fn node_quads(&self, node: NodeHandle) -> Result<Vec<Rect>, DomError> {
        ax::node_quads(self, node)
    }

    fn node_state(&self, node: NodeHandle) -> Result<NodeState, DomError> {
        ax::node_state(self, node)
    }

    fn node_attributes(&self, node: NodeHandle) -> Result<Vec<(String, String)>, DomError> {
        ax::node_attributes(self, node)
    }

    fn scroll_into_view(&self, node: NodeHandle) -> Result<(), DomError> {
        ax::scroll_into_view(self, node)
    }

    fn focus_node(&self, node: NodeHandle) -> Result<Option<NodeHandle>, DomError> {
        ax::focus_node(self, node)
    }

    fn hit_test(&self, x: f64, y: f64) -> Result<Option<NodeHandle>, String> {
        ax::hit_test(self, x, y)
    }

    fn query_selector(
        &self,
        root: Option<NodeHandle>,
        selector: String,
    ) -> Result<Option<NodeHandle>, DomError> {
        ax::query_selector(self, root, &selector)
    }

    fn query_selector_all(
        &self,
        root: Option<NodeHandle>,
        selector: String,
    ) -> Result<Vec<NodeHandle>, DomError> {
        ax::query_selector_all(self, root, &selector)
    }

    fn set_file_input(
        &self,
        selector: String,
        files: Vec<UploadFile>,
        append: bool,
    ) -> Result<(), String> {
        self.ensure_open()?;
        let script = input::upload_script(&selector, &files, append)?;
        let value = self
            .renderer
            .borrow_mut()
            .execute_browser(&script, None)
            .map_err(|error| error.to_string())?;
        match &value {
            RemoteValue::String(status) if status == "ok" => Ok(()),
            RemoteValue::String(status) => Err(format!("set-file-input: {status}")),
            other => Err(format!("set-file-input: unexpected {other:?}")),
        }
    }

    fn set_extra_headers(&self, headers: Vec<Header>) -> Result<(), String> {
        let pairs: Vec<(String, String)> = headers
            .into_iter()
            .map(|header| (header.name, header.value))
            .collect();
        let parsed = net::RequestOverrides::parse_extra_headers(&pairs)
            .map_err(|error| error.to_string())?;
        lock(&self.services.overrides).extra_headers = parsed;
        Ok(())
    }

    fn set_blocked_urls(&self, patterns: Vec<String>) {
        self.services.set_blocked_urls(patterns);
    }

    fn stop_loading(&self) {
        let _result = self
            .renderer
            .borrow_mut()
            .stop_loading(renderer::FrameId::MAIN);
    }

    fn screenshot(&self, request: ScreenshotRequest) -> Result<Vec<u8>, String> {
        self.ensure_open()?;
        if request.width == 0 || request.height == 0 {
            return Err("viewport dimensions must be positive".into());
        }
        let format = match request.format {
            WitScreenshotFormat::Png => renderer::ScreenshotFormat::Png,
            WitScreenshotFormat::Jpeg(quality) => renderer::ScreenshotFormat::Jpeg { quality },
        };
        let clip = request.clip.map(|clip| renderer::ScreenshotClip {
            x: clip.x,
            y: clip.y,
            width: clip.width,
            height: clip.height,
        });
        self.renderer
            .borrow_mut()
            .screenshot_in(
                renderer::FrameId::new(request.frame),
                &renderer::ScreenshotRequest {
                    viewport_width: request.width,
                    viewport_height: request.height,
                    clip,
                    format,
                    omit_background: request.omit_background,
                },
            )
            .map_err(|error| error.to_string())
    }

    fn dispatch_input(&self, event: InputEvent) -> Result<(), String> {
        self.ensure_open()?;
        let script = input::action_script(&event)?;
        self.renderer
            .borrow_mut()
            .execute_browser(&script, None)
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    fn set_user_agent(&self, value: Option<String>) -> Result<(), String> {
        self.ensure_open()?;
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
        self.ensure_open()?;
        if width == 0 || height == 0 {
            return Err("viewport dimensions must be positive".into());
        }
        let viewport = self
            .viewport
            .borrow()
            .unwrap_or(Viewport::DEFAULT)
            .with_size(width, height);
        *self.viewport.borrow_mut() = Some(viewport);
        self.renderer
            .borrow_mut()
            .set_viewport(viewport)
            .map_err(|error| error.to_string())
    }

    fn set_device_scale_factor(&self, value: f64) -> Result<(), String> {
        self.ensure_open()?;
        let device_scale_factor = DeviceScaleFactor::new(value)
            .ok_or_else(|| "device scale factor must be a positive finite number".to_owned())?;
        let mut viewport = self.viewport.borrow().unwrap_or(Viewport::DEFAULT);
        viewport.device_scale_factor = device_scale_factor;
        *self.viewport.borrow_mut() = Some(viewport);
        self.renderer
            .borrow_mut()
            .set_viewport(viewport)
            .map_err(|error| error.to_string())
    }

    fn device_scale_factor(&self) -> f64 {
        self.viewport
            .borrow()
            .unwrap_or(Viewport::DEFAULT)
            .device_scale_factor
            .get()
    }

    fn render(&self, width: u32, height: u32) -> Result<RenderedFrame, String> {
        self.ensure_open()?;
        if width == 0 || height == 0 {
            return Err("viewport dimensions must be positive".into());
        }
        let image = self
            .renderer
            .borrow_mut()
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
        if self.is_closed() {
            return None;
        }
        drain_ready_dials();
        let queued = self.drain_inbox();
        for event in &queued {
            if let QueuedEvent::Navigate(url) = event
                && let Err(error) = self.start_navigation(url.clone())
            {
                self.navigation_errors.borrow_mut().push(error);
            }
        }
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
        for event in queued {
            match event {
                QueuedEvent::Navigate(_) => {}
                QueuedEvent::Message(message) => renderer.receive_remote_window_message(message),
                QueuedEvent::Broadcast {
                    origin,
                    name,
                    payload,
                    source_channel,
                } => renderer.receive_broadcast_message(&origin, &name, &payload, source_channel),
                QueuedEvent::Storage(event) => renderer.receive_storage_event(event),
            }
        }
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
        drop(renderer);
        if self.has_queued_events() {
            return Some(0);
        }
        if ran {
            return Some(0);
        }
        self.renderer.borrow().time_until_deadline().map(|delay| {
            let milliseconds = delay.as_nanos().saturating_add(999_999) / 1_000_000;
            u64::try_from(milliseconds).unwrap_or(u64::MAX)
        })
    }

    fn events(&self) -> Result<Vec<FrameEvent>, String> {
        if self.is_closed() {
            return Ok(Vec::new());
        }
        let mut out: Vec<FrameEvent> = self
            .renderer
            .borrow_mut()
            .take_events()
            .map(|events| {
                events
                    .into_iter()
                    .map(|(frame, event)| {
                        if frame.get() == 0
                            && let RendererEvent::Browser(BrowserEvent::Navigated {
                                ref url, ..
                            }) = event
                        {
                            self.services.set_committed_origin(StorageKey::parse(url));
                            self.record_navigation(HistoryEntry::Remote(url.clone()));
                        }
                        FrameEvent {
                            frame: frame.get(),
                            event: to_event(event),
                        }
                    })
                    .collect()
            })
            .map_err(|error| error.to_string())?;
        out.extend(self.services.take_pending_events());
        for error in self.navigation_errors.borrow_mut().drain(..) {
            out.push(FrameEvent {
                frame: 0,
                event: Event::NavigationFailed(error),
            });
        }
        Ok(out)
    }

    fn title(&self) -> Result<String, String> {
        self.ensure_open()?;
        self.with_renderer(|renderer| renderer.eval("document.title"))
    }

    fn text(&self) -> Result<String, String> {
        self.ensure_open()?;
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

    fn window_id(&self) -> Option<u64> {
        Some(self.owner)
    }

    fn window_opener(&self) -> Option<u64> {
        lock(&self.window).opener
    }

    fn is_closed(&self) -> bool {
        self.services.is_closed()
    }
}

impl Tab {
    fn in_context(context: Arc<ContextState>, url: &str, html: &str) -> Result<Self, String> {
        let window = context.windows.register(next_owner());
        Self::with_window(context, window, url, html)
    }

    fn with_window(
        context: Arc<ContextState>,
        window: WindowInit,
        url: &str,
        html: &str,
    ) -> Result<Self, String> {
        let parsed = url::Url::parse(url).map_err(|_| format!("invalid url: {url}"))?;
        let services = Arc::new(WasmServices::new(
            Arc::clone(&context),
            StorageKey::from_origin(&parsed.origin()),
            window,
        ));
        let owner = services.owner;
        let record = Arc::clone(&services.window);
        let shared_fonts = lock(fonts()).clone();
        let mut renderer = EmbeddedRenderer::with_fonts(
            Arc::clone(&services) as Arc<dyn renderer::BrowserServices>,
            context.agent.identity().clone(),
            &shared_fonts,
        );
        renderer.set_time_zone(context.time_zone.clone());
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
            window: record,
            renderer: RefCell::new(renderer),
            pending_navigation: Arc::new(Mutex::new(None)),
            active_navigation_dial: RefCell::new(None),
            navigation_errors: RefCell::new(Vec::new()),
            history: RefCell::new(TabHistory::new(HistoryEntry::Local {
                url: url.to_owned(),
                html: html.to_owned(),
            })),
            viewport: RefCell::new(None),
            init_scripts: RefCell::new(Vec::new()),
            bindings: RefCell::new(Vec::new()),
            last_response: RefCell::new(None),
        };
        tab.mount_document(mount)?;
        Ok(tab)
    }

    fn ensure_open(&self) -> Result<(), String> {
        if self.is_closed() {
            Err("tab is closed".to_owned())
        } else {
            Ok(())
        }
    }

    fn is_closed(&self) -> bool {
        self.services.is_closed()
    }

    fn mount_entry(&self, url: &str, html: &str) -> Result<(), String> {
        self.ensure_open()?;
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
        mount.head.bindings.clone_from(&self.bindings.borrow());
        mount.tab = self.tab_state();
    }

    fn tab_state(&self) -> renderer::TabState {
        let window = lock(&self.window);
        renderer::TabState {
            id: Some(renderer::WindowId::new(self.owner)),
            name: window.name.clone(),
            auxiliary_with_opener: window.opener.is_some(),
            popup_sandbox: window.popup_sandbox,
            secure_context: window.secure_context,
        }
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
        self.start_navigation(parsed)
    }

    fn start_navigation(&self, parsed: url::Url) -> Result<(), String> {
        if !matches!(parsed.scheme(), "http" | "https") {
            return Err(format!("unsupported url scheme: {}", parsed.scheme()));
        }
        if self.services.is_blocked(parsed.as_str()) {
            return Err(format!("blocked url: {parsed}"));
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

    fn drain_inbox(&self) -> Vec<QueuedEvent> {
        lock(&self.window).drain()
    }

    fn has_queued_events(&self) -> bool {
        lock(&self.window).has_queued_events()
    }

    fn cancel_pending_navigation(&self) {
        if let Some(id) = self.active_navigation_dial.borrow_mut().take() {
            self.services.registry.cancel(id);
        }
        let _discarded = lock(&self.pending_navigation).take();
    }
}

impl Drop for Tab {
    fn drop(&mut self) {
        self.context
            .windows
            .release(self.owner, &Arc::clone(&self.window));
        self.context.storage.remove_session(self.owner);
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

fn console_level(level: renderer::ConsoleLevel) -> WitConsoleLevel {
    match level {
        renderer::ConsoleLevel::Log => WitConsoleLevel::Log,
        renderer::ConsoleLevel::Debug => WitConsoleLevel::Debug,
        renderer::ConsoleLevel::Info => WitConsoleLevel::Info,
        renderer::ConsoleLevel::Warning => WitConsoleLevel::Warning,
        renderer::ConsoleLevel::Error => WitConsoleLevel::Error,
        renderer::ConsoleLevel::Assert => WitConsoleLevel::Assert,
        renderer::ConsoleLevel::Trace => WitConsoleLevel::Trace,
        renderer::ConsoleLevel::Dir => WitConsoleLevel::Dir,
        renderer::ConsoleLevel::Table => WitConsoleLevel::Table,
        renderer::ConsoleLevel::StartGroup => WitConsoleLevel::StartGroup,
        renderer::ConsoleLevel::StartGroupCollapsed => WitConsoleLevel::StartGroupCollapsed,
        renderer::ConsoleLevel::EndGroup => WitConsoleLevel::EndGroup,
    }
}

fn to_event(event: RendererEvent) -> Event {
    match event {
        RendererEvent::Browser(event) => match event {
            BrowserEvent::Navigated { url, .. } => Event::Navigated(url),
            BrowserEvent::NavigationStarted {
                url,
                replace,
                entry: _,
                pending,
            } => Event::NavigationStarted(NavigationStart {
                url,
                replace,
                pending,
            }),
            BrowserEvent::FrameAdded { url, .. } => Event::FrameAdded(url),
            BrowserEvent::FrameRemoved => Event::FrameRemoved,
            BrowserEvent::DocumentOpened => Event::DocumentOpened,
            BrowserEvent::LoadStopped => Event::LoadStopped,
            BrowserEvent::Binding { name, payload } => Event::Binding((name, payload)),
            BrowserEvent::Console { level, args } => Event::Console((console_level(level), args)),
            BrowserEvent::ExceptionThrown {
                text,
                filename,
                line,
                column,
            } => Event::ExceptionThrown(WitException {
                text,
                filename,
                line,
                column,
            }),
            BrowserEvent::HistoryUpdated {
                url,
                state,
                handling,
            } => Event::HistoryUpdated((
                url,
                state,
                match handling {
                    HistoryHandling::Push => HostHistoryHandling::Push,
                    HistoryHandling::Replace => HostHistoryHandling::Replace,
                },
            )),
            BrowserEvent::HistoryTraversal { delta } => Event::HistoryTraversal(delta),
            BrowserEvent::Load => Event::Load,
            BrowserEvent::DomContentLoaded => Event::DomContentLoaded,
        },
        RendererEvent::Timer(id) => Event::Timer(id.get()),
        RendererEvent::Fetch { status } => Event::Fetch(status),
        RendererEvent::FetchFailed => Event::FetchFailed,
        RendererEvent::ScriptFailed => Event::ScriptFailed,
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

fn next_owner() -> u64 {
    NEXT_OWNER.fetch_add(1, Ordering::Relaxed)
}

struct FrameEntry {
    parent: Option<u64>,
    sandbox: renderer::SandboxFlags,
}

struct WasmServices {
    owner: u64,
    context: Arc<ContextState>,
    agent: Agent,
    dialer: Dialer,
    overrides: Mutex<net::RequestOverrides>,
    committed_origin: Mutex<Option<StorageKey>>,
    registry: Arc<DialRegistry>,
    window: Arc<Mutex<WindowRecord>>,
    frames: Mutex<HashMap<u64, FrameEntry>>,
    pending_events: Mutex<Vec<FrameEvent>>,
    blocked_urls: Mutex<Vec<String>>,
}

impl WasmServices {
    fn new(
        context: Arc<ContextState>,
        initial_origin: Option<StorageKey>,
        window: WindowInit,
    ) -> Self {
        let owner = window.id;
        let popup_sandbox = lock(&window.record).popup_sandbox;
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
            window: window.record,
            frames: Mutex::new(HashMap::from([(
                0,
                FrameEntry {
                    parent: None,
                    sandbox: popup_sandbox,
                },
            )])),
            pending_events: Mutex::new(Vec::new()),
            blocked_urls: Mutex::new(Vec::new()),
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

    fn is_closed(&self) -> bool {
        lock(&self.window).closed
    }

    fn frames(&self) -> Vec<(u64, Option<u64>)> {
        let mut frames: Vec<(u64, Option<u64>)> = lock(&self.frames)
            .iter()
            .map(|(id, entry)| (*id, entry.parent))
            .collect();
        frames.sort_unstable_by_key(|(id, _)| *id);
        frames
    }

    fn child_frames(&self) -> Vec<u64> {
        self.frames()
            .into_iter()
            .filter_map(|(id, _)| (id != 0).then_some(id))
            .collect()
    }

    fn frame_sandbox(&self, frame: renderer::FrameId) -> renderer::SandboxFlags {
        lock(&self.frames)
            .get(&frame.get())
            .map_or(renderer::SandboxFlags::empty(), |entry| entry.sandbox)
    }

    fn set_blocked_urls(&self, patterns: Vec<String>) {
        *lock(&self.blocked_urls) = patterns;
    }

    fn is_blocked(&self, url: &str) -> bool {
        lock(&self.blocked_urls)
            .iter()
            .any(|pattern| net::wildcard_matches(pattern, url))
    }

    fn push_event(&self, event: FrameEvent) {
        lock(&self.pending_events).push(event);
    }

    fn take_pending_events(&self) -> Vec<FrameEvent> {
        std::mem::take(&mut *lock(&self.pending_events))
    }
}

impl NetworkHost for WasmServices {
    fn start_dial(&self, request: DialRequest, completion: DialCompletion) -> DialCancellation {
        if self.is_blocked(request.url.as_str()) {
            completion(Err(DialFailure::Cancelled));
            return Box::new(|| {});
        }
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

    // https://fetch.spec.whatwg.org/#synchronous-flag — the host settles exchanges on the JS event loop this call blocks, so a blocking dial can never finish; fail it now instead of waiting out the deadline.
    fn dial_blocking(
        &self,
        _request: DialRequest,
        _timeout: Duration,
    ) -> Result<DialOutcome, DialFailure> {
        Err(DialFailure::Connect)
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

    // https://html.spec.whatwg.org/multipage/webstorage.html#the-sessionstorage-attribute
    fn remote_session_get(
        &self,
        window: renderer::WindowId,
        origin: &StorageKey,
        key: &str,
    ) -> Option<String> {
        self.context
            .storage
            .get(StorageKind::Session, window.get(), origin, key)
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
        url: &str,
        key: &str,
        value: &str,
        source: renderer::FrameId,
    ) -> Result<Option<StorageChange>, renderer::StorageError> {
        let Some(authorized) = self.authorize_storage(origin) else {
            return Ok(None);
        };
        let change = self
            .context
            .storage
            .set(kind, self.owner, &authorized, key, value)?;
        if let Some(change) = &change {
            self.context.windows.storage_changed(
                self.owner,
                source,
                &authorized,
                kind,
                url,
                change,
            );
        }
        Ok(change)
    }

    fn storage_remove(
        &self,
        kind: StorageKind,
        origin: &StorageKey,
        url: &str,
        key: &str,
        source: renderer::FrameId,
    ) -> Option<StorageChange> {
        let authorized = self.authorize_storage(origin)?;
        let change = self
            .context
            .storage
            .remove(kind, self.owner, &authorized, key)?;
        self.context
            .windows
            .storage_changed(self.owner, source, &authorized, kind, url, &change);
        Some(change)
    }

    fn storage_clear(
        &self,
        kind: StorageKind,
        origin: &StorageKey,
        url: &str,
        source: renderer::FrameId,
    ) -> Option<StorageChange> {
        let authorized = self.authorize_storage(origin)?;
        let change = self.context.storage.clear(kind, self.owner, &authorized)?;
        self.context
            .windows
            .storage_changed(self.owner, source, &authorized, kind, url, &change);
        Some(change)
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
    // https://html.spec.whatwg.org/multipage/timers-and-user-prompts.html#simple-dialogs
    fn user_prompt(
        &self,
        frame: renderer::FrameId,
        kind: renderer::PromptKind,
        message: &str,
        default_value: Option<&str>,
    ) -> renderer::PromptOutcome {
        #[cfg(test)]
        {
            self.context.prompt(frame, kind, message, default_value)
        }
        #[cfg(not(test))]
        {
            host_prompt(frame, kind, message, default_value)
        }
    }

    // https://html.spec.whatwg.org/multipage/nav-history-apis.html#window-open-steps
    fn window_open(
        &self,
        url: Option<&url::Url>,
        target: &renderer::TargetName,
        opener: renderer::OpenerPolicy,
        source: &renderer::NavigationSource,
    ) -> Option<renderer::OpenedWindow> {
        let sandbox = self.frame_sandbox(source.frame);
        let window = self.context.windows.window_open(
            url,
            target,
            self.owner,
            opener,
            sandbox,
            source.secure_context,
        )?;
        self.push_event(FrameEvent {
            frame: 0,
            event: Event::WindowOpened(window.id.get()),
        });
        Some(window)
    }

    fn navigate_named(
        &self,
        name: &renderer::ContextName,
        url: Option<&url::Url>,
        _opener: renderer::OpenerPolicy,
        _source: &renderer::NavigationSource,
    ) -> Option<renderer::WindowId> {
        let id = self.context.windows.lookup_name(name)?;
        if let Some(url) = url {
            self.context.windows.navigate(id, url.clone());
        }
        Some(renderer::WindowId::new(id))
    }

    fn set_window_name(&self, change: renderer::NameChange) {
        let name = match change {
            renderer::NameChange::Assigned(name) => name,
            renderer::NameChange::Reset => None,
        };
        self.context.windows.set_window_name(self.owner, name);
    }

    fn frame_created(
        &self,
        frame: renderer::FrameId,
        parent: renderer::FrameId,
        _kind: renderer::FrameKind,
        sandbox: renderer::SandboxFlags,
    ) {
        lock(&self.frames).insert(
            frame.get(),
            FrameEntry {
                parent: Some(parent.get()),
                sandbox,
            },
        );
    }

    fn frame_destroyed(&self, frame: renderer::FrameId) {
        let _removed = lock(&self.frames).remove(&frame.get());
        self.push_event(FrameEvent {
            frame: frame.get(),
            event: Event::FrameRemoved,
        });
    }

    fn window_close(&self, window: renderer::WindowId) {
        if self.context.windows.may_close(window.get(), self.owner) {
            self.context.windows.close(window.get());
        }
    }

    fn window_opener(&self) -> Option<renderer::WindowId> {
        lock(&self.window).opener.map(renderer::WindowId::new)
    }

    fn window_post_message(&self, window: renderer::WindowId, message: renderer::PostedMessage) {
        self.context.windows.window_post_message(window, message);
    }
}

impl MessagingHost for WasmServices {
    fn broadcast_post(&self, origin: &StorageKey, name: &str, payload: &str, channel: u64) {
        self.context
            .windows
            .broadcast_post(self.owner, origin, name, payload, channel);
    }
}

impl Drop for WasmServices {
    fn drop(&mut self) {
        let ids: Vec<u64> = lock(&self.registry.dials).keys().copied().collect();
        for id in ids {
            self.registry.cancel(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AxTreeOptions, Context, ContextState, Cookie, DomError, Event, GuestContext, GuestTab,
        Header, HistoryEntry, InputEvent, NavigationResponse, NodeHandle, OriginStorage,
        ScreenshotRequest, StorageEntry, StorageKey, StorageState, Tab, UploadFile,
        WitHistoryEntry, WitTabState, lock,
    };
    use crate::bindings::exports::tinybrowser::browser::engine::{
        ConsoleLevel, KeyEvent, PointerEvent, ScreenshotClip, ScreenshotFormat, WheelEvent,
    };
    use std::future::Future;
    use std::pin::Pin;
    use std::sync::{Arc, Mutex};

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

    fn tab(context: &Arc<ContextState>, url: &str) -> Tab {
        tab_with_html(context, url, "<html><body>page</body></html>")
    }

    fn tab_with_html(context: &Arc<ContextState>, url: &str, html: &str) -> Tab {
        Tab::in_context(Arc::clone(context), url, html).expect("a mounted tab")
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

    type RequestLog = Vec<(String, Vec<(String, String)>)>;

    struct MockTransport {
        status: u16,
        headers: Vec<(String, String)>,
        body: &'static [u8],
        requests: Mutex<RequestLog>,
    }

    impl MockTransport {
        fn new(status: u16, headers: Vec<(String, String)>, body: &'static [u8]) -> Self {
            Self {
                status,
                headers,
                body,
                requests: Mutex::new(Vec::new()),
            }
        }

        fn requests(&self) -> std::sync::MutexGuard<'_, RequestLog> {
            self.requests
                .lock()
                .expect("the request log is not poisoned")
        }
    }

    impl net::Transport for MockTransport {
        fn exchange(
            &self,
            request: net::WireRequest,
            _budget: net::HopBudget,
        ) -> Pin<Box<dyn Future<Output = Result<net::WireResponse, net::NetError>> + Send + '_>>
        {
            self.requests().push((
                request.url.to_string(),
                request
                    .headers
                    .iter()
                    .map(|(name, value)| {
                        (name.to_owned(), String::from_utf8_lossy(value).into_owned())
                    })
                    .collect(),
            ));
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
        for _ in 0..64 {
            super::drain_ready_dials();
            if lock(&tab.pending_navigation).is_some() {
                tab.step();
                return;
            }
        }
        panic!("the navigation dial did not settle");
    }

    fn settle(tab: &Tab) {
        for _ in 0..64 {
            if tab.step().is_none() {
                return;
            }
        }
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
    fn device_scale_factor_scales_render_and_screenshot() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = tab_with_html(
            &context,
            "https://scale.test/page",
            "<html><body style='margin:0;background:#ff0000'></body></html>",
        );
        tab.set_device_scale_factor(2.0)
            .expect("device scale factor");
        tab.set_viewport(120, 90).expect("viewport");

        assert_eq!(
            tab.eval("window.devicePixelRatio".to_owned())
                .expect("devicePixelRatio"),
            "2",
            "devicePixelRatio does not follow the tab scale factor"
        );
        assert_eq!(
            tab.eval("matchMedia('(resolution: 2dppx)').matches".to_owned())
                .expect("resolution media query"),
            "true",
            "the resolution media feature does not follow the tab scale factor"
        );

        let frame = tab.render(120, 90).expect("render");
        assert_eq!((frame.width, frame.height), (240, 180));

        let png = tab
            .screenshot(ScreenshotRequest {
                frame: 0,
                width: 120,
                height: 90,
                clip: None,
                format: ScreenshotFormat::Png,
                omit_background: false,
            })
            .expect("screenshot");
        assert_eq!(png_dimensions(&png), (240, 180));

        let clipped = tab
            .screenshot(ScreenshotRequest {
                frame: 0,
                width: 120,
                height: 90,
                clip: Some(ScreenshotClip {
                    x: 10.0,
                    y: 5.0,
                    width: 20.0,
                    height: 15.0,
                }),
                format: ScreenshotFormat::Png,
                omit_background: false,
            })
            .expect("clipped screenshot");
        assert_eq!(
            png_dimensions(&clipped),
            (40, 30),
            "screenshot clips are CSS pixels, not device pixels"
        );
    }

    #[test]
    fn fractional_device_scale_factor_keeps_the_css_viewport() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = tab(&context, "https://fractional.test/page");
        tab.set_viewport(801, 601).expect("viewport");
        tab.set_device_scale_factor(1.25)
            .expect("device scale factor");

        assert_eq!(
            tab.eval("matchMedia('(width: 801px)').matches".to_owned())
                .expect("width media query"),
            "true",
            "the layout viewport drifted from the CSS size"
        );
        assert_eq!(
            tab.eval("document.documentElement.getBoundingClientRect().width".to_owned())
                .expect("root width"),
            "801",
            "the root box drifted from the CSS viewport width"
        );

        let frame = tab.render(801, 601).expect("render");
        assert_eq!((frame.width, frame.height), (1001, 751));
    }

    #[test]
    fn rejects_invalid_device_scale_factors() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = tab(&context, "https://scale.test/page");
        for value in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(
                tab.set_device_scale_factor(value).is_err(),
                "accepted an invalid device scale factor: {value}"
            );
        }
        assert_eq!(tab.device_scale_factor(), 1.0);
    }

    #[test]
    fn render_does_not_change_the_viewport() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = tab(&context, "https://one.test/page");
        tab.set_viewport(640, 480).expect("viewport");
        let frame = tab.render(120, 90).expect("render");
        assert_eq!(frame.width, 120);
        assert_eq!(frame.height, 90);
        assert_eq!(
            tab.eval("window.innerWidth".to_owned()).expect("width"),
            "640",
            "render overwrites the live viewport width"
        );
        assert_eq!(
            tab.eval("window.innerHeight".to_owned()).expect("height"),
            "480",
            "render overwrites the live viewport height"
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
    fn removed_init_script_does_not_run_on_the_next_mount() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = tab(&context, "https://one.test/page");
        let id = tab.add_init_script("window.__ran = true".to_owned());
        tab.mount(
            "https://two.test/next".to_owned(),
            "<html><body>next</body></html>".to_owned(),
        )
        .expect("mount");
        assert_eq!(tab.eval("window.__ran".to_owned()).expect("ran"), "true");

        tab.remove_init_script(id);
        tab.mount(
            "https://three.test/next".to_owned(),
            "<html><body>next</body></html>".to_owned(),
        )
        .expect("mount");
        assert_eq!(
            tab.eval("typeof window.__ran".to_owned()).expect("ran"),
            "undefined",
            "a removed init script still runs"
        );
    }

    #[test]
    fn last_response_reports_the_http_navigation_and_resets_on_local_mount() {
        let transport = Arc::new(MockTransport::new(
            203,
            vec![
                ("content-type".to_owned(), "text/html".to_owned()),
                ("x-test".to_owned(), "one".to_owned()),
            ],
            b"<html><body>network</body></html>",
        ));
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
            modifiers: 0,
        }))
        .expect("dispatch");

        assert_eq!(
            tab.eval("window.__trusted".to_owned()).expect("trusted"),
            "true",
            "a double click does not dispatch a trusted dblclick event"
        );
    }

    #[test]
    fn pointer_modifiers_reach_the_event() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = tab(&context, "https://one.test/page");
        tab.eval(
            "window.__mods = null; document.addEventListener('mousedown', event => { window.__mods = [event.altKey, event.ctrlKey, event.metaKey, event.shiftKey].join(','); }, true);".to_owned(),
        )
        .expect("listener");
        tab.dispatch_input(InputEvent::PointerDown(PointerEvent {
            x: 2.0,
            y: 2.0,
            button: 0,
            modifiers: 1 | 2 | 8,
        }))
        .expect("dispatch");

        assert_eq!(
            tab.eval("window.__mods".to_owned()).expect("modifiers"),
            "true,true,false,true",
            "pointer modifiers are not delivered as KeyboardEvent modifier flags"
        );
    }

    #[test]
    fn insert_text_targets_the_focused_element() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = tab_with_html(
            &context,
            "https://one.test/page",
            "<html><body><input id=field></body></html>",
        );
        tab.eval("document.getElementById('field').focus()".to_owned())
            .expect("focus");
        tab.dispatch_input(InputEvent::InsertText("hello".to_owned()))
            .expect("insert");
        assert_eq!(
            tab.eval("document.getElementById('field').value".to_owned())
                .expect("value"),
            "hello",
            "insertText does not reach the focused editable element"
        );
    }

    #[test]
    fn wheel_event_reaches_the_page() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = tab(&context, "https://one.test/page");
        tab.eval(
            "window.__wheel = null; document.addEventListener('wheel', event => { window.__wheel = [event.deltaX, event.deltaY].join(','); }, true);".to_owned(),
        )
        .expect("listener");
        tab.dispatch_input(InputEvent::Wheel(WheelEvent {
            x: 3.0,
            y: 4.0,
            delta_x: 5.0,
            delta_y: 6.0,
            modifiers: 0,
        }))
        .expect("dispatch");
        assert_eq!(
            tab.eval("window.__wheel".to_owned()).expect("wheel"),
            "5,6",
            "a wheel event does not carry its scroll deltas"
        );
    }

    #[test]
    fn key_down_reports_the_named_key_and_modifiers() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = tab(&context, "https://one.test/page");
        tab.eval(
            "window.__key = null; document.addEventListener('keydown', event => { window.__key = [event.key, event.shiftKey].join(','); }, true);".to_owned(),
        )
        .expect("listener");
        tab.dispatch_input(InputEvent::KeyDown(KeyEvent {
            key: "A".to_owned(),
            modifiers: 8,
        }))
        .expect("dispatch");
        assert_eq!(
            tab.eval("window.__key".to_owned()).expect("key"),
            "A,true",
            "a key event loses its key value or modifier flags"
        );
    }

    #[test]
    fn touch_pointer_down_is_trusted_and_typed() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = tab(&context, "https://one.test/page");
        tab.eval(
            "window.__touch = null; document.addEventListener('pointerdown', event => { window.__touch = [event.pointerType, event.isTrusted].join(','); }, true);".to_owned(),
        )
        .expect("listener");
        tab.dispatch_input(InputEvent::TouchStart(PointerEvent {
            x: 5.0,
            y: 5.0,
            button: 0,
            modifiers: 0,
        }))
        .expect("dispatch");
        assert_eq!(
            tab.eval("window.__touch".to_owned()).expect("touch"),
            "touch,true",
            "a touch start does not dispatch a trusted touch pointer event"
        );
    }

    #[test]
    fn set_file_input_uploads_named_files_and_respects_append() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = tab_with_html(
            &context,
            "https://one.test/page",
            "<html><body><input id=file type=file></body></html>",
        );
        tab.set_viewport(800, 600).expect("viewport");
        let first = UploadFile {
            name: "one.txt".to_owned(),
            data: b"one".to_vec(),
            mime_type: "text/plain".to_owned(),
            last_modified: 1,
        };
        let second = UploadFile {
            name: "two.txt".to_owned(),
            data: b"two".to_vec(),
            mime_type: "text/plain".to_owned(),
            last_modified: 2,
        };
        tab.set_file_input("#file".to_owned(), vec![first.clone()], false)
            .expect("upload");
        assert_eq!(
            tab.eval("document.getElementById('file').files.length".to_owned())
                .expect("length"),
            "1"
        );
        assert_eq!(
            tab.eval("document.getElementById('file').files[0].name".to_owned())
                .expect("name"),
            "one.txt"
        );
        tab.set_file_input("#file".to_owned(), vec![second], true)
            .expect("append");
        assert_eq!(
            tab.eval("document.getElementById('file').files.length".to_owned())
                .expect("length"),
            "2",
            "append replaces the previous selection instead of adding to it"
        );
        tab.set_file_input("#file".to_owned(), vec![first], false)
            .expect("replace");
        assert_eq!(
            tab.eval("document.getElementById('file').files[0].name".to_owned())
                .expect("name"),
            "one.txt",
            "a non-append upload keeps the previous selection"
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

    fn ax_tab(context: &Arc<ContextState>) -> Tab {
        let tab = tab_with_html(
            context,
            "https://ax.test/page",
            "<!doctype html><html><body>\
             <button id=b>Click</button>\
             <input id=i value=hello>\
             <div style='height:1200px'>tall</div>\
             <iframe srcdoc=\"<button id=child>Child</button>\"></iframe>\
             </body></html>",
        );
        tab.set_viewport(800, 600).expect("viewport");
        settle(&tab);
        tab
    }

    fn find_ax(tab: &Tab, role: &str, name: &str) -> NodeHandle {
        let tree = tab.ax_tree(None).expect("ax tree");
        tree.nodes
            .iter()
            .find(|node| node.role == role && node.name.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("no {role} named {name} in the AX tree"))
            .handle
    }

    #[test]
    fn ax_tree_and_node_apis_describe_a_document() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = ax_tab(&context);
        let tree = tab.ax_tree(None).expect("ax tree");
        assert!(tree.root.is_some(), "the AX tree has no root");
        assert!(!tree.nodes.is_empty());

        let button = find_ax(&tab, "button", "Click");
        let node = tab.ax_node(button).expect("ax node");
        assert_eq!(node.role, "button");
        assert_eq!(node.name.as_deref(), Some("Click"));

        let state = tab.node_state(button).expect("node state");
        assert_eq!(state.tag_name, "BUTTON");
        assert!(state.visible);
        assert!(state.focusable);
        assert!(!state.focused);

        let attributes = tab.node_attributes(button).expect("attributes");
        assert!(
            attributes.contains(&("id".to_owned(), "b".to_owned())),
            "node attributes drop the id: {attributes:?}"
        );

        let rect = tab
            .node_box(button)
            .expect("box")
            .expect("a laid-out button");
        assert!(rect.width > 0.0 && rect.height > 0.0, "{rect:?}");
        assert!(
            !tab.node_quads(button).expect("quads").is_empty(),
            "a visible button has no client rects"
        );

        tab.scroll_into_view(button).expect("scroll");
        tab.focus_node(button).expect("focus");
        let focused = tab.node_state(button).expect("focused state");
        assert!(focused.focused, "focus-node did not focus the button");

        let hit = tab.hit_test(1.0, 1.0).expect("hit test");
        assert!(hit.is_some(), "hit-testing the document misses every node");

        let found = tab
            .query_selector(None, "#i".to_owned())
            .expect("selector")
            .expect("the input");
        let found_state = tab.node_state(found).expect("input state");
        assert_eq!(found_state.tag_name, "INPUT");
        assert_eq!(found_state.value.as_deref(), Some("hello"));

        let buttons = tab
            .query_selector_all(None, "button".to_owned())
            .expect("selector all");
        assert_eq!(buttons.len(), 1);

        let size = tab.content_size(0).expect("content size");
        assert!(
            size.height >= 1200.0,
            "content height ignores the tall child: {size:?}"
        );
    }

    #[test]
    fn stale_and_missing_node_handles_are_reported() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = ax_tab(&context);
        let button = find_ax(&tab, "button", "Click");
        let generation = tab.document_generation(0).expect("generation");

        tab.mount(
            "https://ax.test/next".to_owned(),
            "<html><body><button>Next</button></body></html>".to_owned(),
        )
        .expect("mount");
        assert_ne!(
            tab.document_generation(0).expect("generation"),
            generation,
            "a mount keeps the document generation"
        );
        assert!(matches!(tab.ax_node(button), Err(DomError::Stale)));
        assert!(matches!(tab.node_box(button), Err(DomError::Stale)));

        let missing = NodeHandle {
            frame: 0,
            node: u64::MAX,
            document_generation: tab.document_generation(0).expect("generation"),
        };
        assert!(matches!(tab.ax_node(missing), Err(DomError::Missing)));
        assert!(matches!(tab.node_box(missing), Err(DomError::Missing)));
        assert!(matches!(tab.node_state(missing), Err(DomError::Missing)));
        assert!(tab.document_generation(99).is_err());
        assert!(tab.eval_in(99, "1".to_owned()).is_err());
    }

    #[test]
    fn ax_tree_includes_child_frames() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = ax_tab(&context);
        let frames = tab.frames().expect("frames");
        let child = frames
            .iter()
            .find(|frame| frame.id != 0)
            .expect("an iframe frame");

        assert_eq!(
            child.parent,
            Some(0),
            "the iframe parent is not the main frame"
        );
        assert_eq!(
            tab.eval_in(child.id, "document.body.textContent".to_owned())
                .expect("eval in"),
            "Child"
        );

        let tree = tab
            .ax_tree(Some(AxTreeOptions {
                root: None,
                include_ignored: true,
                include_text: true,
                max_nodes: 0,
                include_frames: true,
            }))
            .expect("cross-frame ax tree");
        let child_button = tree
            .nodes
            .iter()
            .find(|node| node.role == "button" && node.name.as_deref() == Some("Child"));
        assert!(
            child_button.is_some(),
            "include-frames drops the child frame's button"
        );
        assert!(child_button.expect("child button").handle.frame != 0);
    }

    #[test]
    fn console_exception_and_binding_events_are_reported() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = tab(&context, "https://events.test/page");
        tab.add_binding("probe".to_owned());
        tab.eval("console.log('hello')".to_owned())
            .expect("console");
        tab.eval("probe('payload')".to_owned()).expect("binding");
        tab.eval("setTimeout(function () { throw new Error('boom') }, 0)".to_owned())
            .expect("timer");
        settle(&tab);

        let events = tab.events().expect("events");
        assert!(
            events.iter().any(|event| matches!(
                &event.event,
                Event::Console((ConsoleLevel::Log, args)) if args.contains("hello")
            )),
            "console.log did not produce a console event: {events:?}"
        );
        assert!(
            events.iter().any(|event| matches!(
                &event.event,
                Event::Binding((name, payload)) if name == "probe" && payload.contains("payload")
            )),
            "a registered binding did not produce a binding event: {events:?}"
        );
        assert!(
            events.iter().any(|event| matches!(
                &event.event,
                Event::ExceptionThrown(exception) if exception.text.contains("boom")
            )),
            "an uncaught exception did not produce an exception event: {events:?}"
        );
    }

    #[test]
    fn screenshot_encodes_png_jpeg_and_clip() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = tab_with_html(
            &context,
            "https://shot.test/page",
            "<html><body style='margin:0;background:#ff0000'>\
             <div style='width:400px;height:300px;background:#00ff00'></div></body></html>",
        );
        tab.set_viewport(320, 240).expect("viewport");

        let png = tab
            .screenshot(ScreenshotRequest {
                frame: 0,
                width: 100,
                height: 80,
                clip: None,
                format: ScreenshotFormat::Png,
                omit_background: false,
            })
            .expect("png");
        assert!(png.starts_with(&[0x89, b'P', b'N', b'G']), "not a PNG");
        assert_eq!(png_dimensions(&png), (100, 80));

        let jpeg = tab
            .screenshot(ScreenshotRequest {
                frame: 0,
                width: 64,
                height: 48,
                clip: None,
                format: ScreenshotFormat::Jpeg(75),
                omit_background: false,
            })
            .expect("jpeg");
        assert!(jpeg.starts_with(&[0xFF, 0xD8]), "not a JPEG");

        let clipped = tab
            .screenshot(ScreenshotRequest {
                frame: 0,
                width: 100,
                height: 80,
                clip: Some(ScreenshotClip {
                    x: 10.0,
                    y: 5.0,
                    width: 20.0,
                    height: 15.0,
                }),
                format: ScreenshotFormat::Png,
                omit_background: true,
            })
            .expect("clip");
        assert_eq!(png_dimensions(&clipped), (20, 15));

        assert!(
            tab.screenshot(ScreenshotRequest {
                frame: 0,
                width: 0,
                height: 10,
                clip: None,
                format: ScreenshotFormat::Png,
                omit_background: false,
            })
            .is_err(),
            "a zero-width screenshot is accepted"
        );
    }

    fn png_dimensions(bytes: &[u8]) -> (u32, u32) {
        assert!(bytes.len() >= 24, "a truncated PNG");
        let width = u32::from_be_bytes(bytes[16..20].try_into().expect("four bytes"));
        let height = u32::from_be_bytes(bytes[20..24].try_into().expect("four bytes"));
        (width, height)
    }

    #[test]
    fn stop_loading_reports_load_stopped() {
        let context = Arc::new(ContextState::new(net::ValidIdentity::default()));
        let tab = tab(&context, "https://stop.test/page");
        tab.stop_loading();
        let events = tab.events().expect("events");
        assert!(
            events
                .iter()
                .any(|event| matches!(event.event, Event::LoadStopped)),
            "stop-loading does not report load-stopped: {events:?}"
        );
    }

    #[test]
    fn extra_headers_reach_the_wire() {
        let transport = Arc::new(MockTransport::new(
            200,
            vec![("content-type".to_owned(), "text/html".to_owned())],
            b"<html><body>ok</body></html>",
        ));
        let context = context_with_transport(Arc::clone(&transport) as Arc<dyn net::Transport>);
        let tab = tab(&context, "https://start.test/");

        tab.set_extra_headers(vec![Header {
            name: "x-probe".to_owned(),
            value: "on".to_owned(),
        }])
        .expect("headers");
        tab.goto("https://example.test/page".to_owned())
            .expect("goto");
        drive_navigation(&tab);
        let requests = transport.requests();
        let navigation = requests
            .iter()
            .find(|(url, _)| url == "https://example.test/page")
            .expect("the navigation request");
        assert!(
            navigation
                .1
                .iter()
                .any(|(name, value)| name.eq_ignore_ascii_case("x-probe") && value == "on"),
            "set-extra-headers does not reach the wire: {navigation:?}"
        );
    }

    #[test]
    fn blocked_urls_stop_subresources_and_navigation() {
        let transport = Arc::new(MockTransport::new(
            200,
            vec![("content-type".to_owned(), "text/html".to_owned())],
            b"<html><body>ok</body></html>",
        ));
        let context = context_with_transport(Arc::clone(&transport) as Arc<dyn net::Transport>);
        let tab = tab(&context, "https://start.test/");

        tab.set_blocked_urls(vec!["https://blocked.test/*".to_owned()]);
        tab.mount(
            "https://start.test/images".to_owned(),
            "<html><body><script src=\"https://blocked.test/app.js\"></script>ok</body></html>"
                .to_owned(),
        )
        .expect("mount");
        settle(&tab);
        assert!(
            !transport
                .requests()
                .iter()
                .any(|(url, _)| url.contains("blocked.test")),
            "a blocked subresource still reached the transport"
        );

        tab.set_blocked_urls(Vec::new());
        tab.mount(
            "https://start.test/unblocked".to_owned(),
            "<html><body><script src=\"https://control.test/app.js\"></script>ok</body></html>"
                .to_owned(),
        )
        .expect("mount");
        settle(&tab);
        assert!(
            transport
                .requests()
                .iter()
                .any(|(url, _)| url.contains("control.test")),
            "an unblocked script never reached the transport, so script fetching was not exercised"
        );

        tab.set_blocked_urls(vec!["https://blocked.test/*".to_owned()]);
        assert!(
            tab.goto("https://blocked.test/page".to_owned()).is_err(),
            "a blocked navigation is accepted"
        );
    }

    #[test]
    fn cache_controls_reach_the_context_cache() {
        let context = context();
        assert!(!context.state.cache.is_disabled());
        context.set_cache_disabled(true);
        assert!(
            context.state.cache.is_disabled(),
            "set-cache-disabled does not reach the context cache"
        );
        context.set_cache_disabled(false);
        assert!(!context.state.cache.is_disabled());
        context.clear_cache();
    }

    #[test]
    fn user_prompt_uses_the_host_answer() {
        let context = context();
        lock(&context.state.prompt_answers).push_back(renderer::PromptOutcome::Accepted {
            text: Some("typed".to_owned()),
        });
        let tab = tab(&context.state, "https://prompt.test/page");
        tab.eval("window.__answer = prompt('Question', 'default')".to_owned())
            .expect("prompt");
        assert_eq!(
            tab.eval("window.__answer".to_owned()).expect("answer"),
            "typed",
            "the host's accepted prompt answer does not reach the page"
        );

        let calls = lock(&context.state.prompts);
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].0, 0);
        assert_eq!(calls[0].1, renderer::PromptKind::Prompt);
        assert_eq!(calls[0].2, "Question");
        assert_eq!(calls[0].3.as_deref(), Some("default"));
    }

    #[test]
    fn window_open_materializes_tabs_with_and_without_an_opener() {
        let context = context();
        let opener = tab(&context.state, "https://open.test/page");
        opener
            .eval("window.__child = window.open('about:blank', 'child'); 1".to_owned())
            .expect("open");
        let mut tabs = super::materialize_opened_tabs(&context.state);
        assert_eq!(tabs.len(), 1);
        let (id, opener_id, popup) = tabs.pop().expect("the opened tab");
        assert_eq!(opener_id, Some(opener.owner));
        assert_eq!(popup.window_id(), Some(id));
        assert_eq!(popup.window_opener(), Some(opener.owner));
        assert_eq!(
            popup
                .eval("window.opener === null".to_owned())
                .expect("opener"),
            "false",
            "a popup opened with an opener reports a null window.opener"
        );

        opener
            .eval("window.open('about:blank', 'detached', 'noopener'); 1".to_owned())
            .expect("open noopener");
        let mut tabs = super::materialize_opened_tabs(&context.state);
        assert_eq!(tabs.len(), 1);
        let (_, opener_id, detached) = tabs.pop().expect("the noopener tab");
        assert_eq!(opener_id, None);
        assert_eq!(detached.window_opener(), None);
        assert_eq!(
            detached
                .eval("window.opener === null".to_owned())
                .expect("opener"),
            "true",
            "a noopener popup exposes window.opener"
        );
    }

    #[test]
    fn script_popup_cap_includes_noopener_windows() {
        let context = context();
        let opener = tab(&context.state, "https://cap.test/page");
        for index in 0..super::windows::MAX_SCRIPT_POPUPS {
            opener
                .eval(format!(
                    "window.open('about:blank', 'p{index}', 'noopener'); 1"
                ))
                .expect("open");
            assert_eq!(
                context.state.windows.popup_count(),
                index + 1,
                "popup {index} did not count toward the script-popup cap"
            );
        }
        opener
            .eval("window.open('about:blank', 'overflow', 'noopener'); 1".to_owned())
            .expect("overflow");
        assert_eq!(
            context.state.windows.popup_count(),
            super::windows::MAX_SCRIPT_POPUPS,
            "the popup cap ignores noopener windows"
        );
    }

    #[test]
    fn post_message_reaches_the_opened_tab() {
        let context = context();
        let opener = tab(&context.state, "https://message.test/page");
        opener
            .eval("window.__child = window.open('about:blank', 'message'); 1".to_owned())
            .expect("open");
        let popup = super::materialize_opened_tabs(&context.state)
            .pop()
            .expect("the opened tab")
            .2;
        popup
            .eval(
                "window.__message = null; addEventListener('message', function (event) { window.__message = event.data + '|' + event.origin; });".to_owned(),
            )
            .expect("listener");
        opener
            .eval("window.__child.postMessage('hello', '*')".to_owned())
            .expect("post");
        popup.step();
        let message = popup.eval("window.__message".to_owned()).expect("message");
        assert!(
            message.starts_with("hello|"),
            "postMessage did not reach the opened tab: {message}"
        );
    }

    #[test]
    fn broadcast_channel_and_storage_events_fan_out() {
        let context = context();
        let first = tab(&context.state, "https://fan.test/one");
        let second = tab(&context.state, "https://fan.test/two");

        first
            .eval(
                "window.__bc = new BroadcastChannel('channel'); window.__broadcast = null; window.__bc.onmessage = function (event) { window.__broadcast = event.data; };".to_owned(),
            )
            .expect("first channel");
        second
            .eval(
                "window.__bc = new BroadcastChannel('channel'); window.__broadcast = null; window.__bc.onmessage = function (event) { window.__broadcast = event.data; };".to_owned(),
            )
            .expect("second channel");
        first
            .eval("window.__bc.postMessage('hello')".to_owned())
            .expect("broadcast");
        second.step();
        first.step();
        assert_eq!(
            second
                .eval("window.__broadcast".to_owned())
                .expect("second broadcast"),
            "hello",
            "a broadcast does not reach the other tab"
        );
        assert_eq!(
            first
                .eval("window.__broadcast === null".to_owned())
                .expect("first broadcast"),
            "true",
            "a broadcast is delivered back to its source channel"
        );

        first
            .eval(
                "window.__storage = null; addEventListener('storage', function (event) { window.__storage = event.key + '=' + event.newValue + '@' + event.url; });".to_owned(),
            )
            .expect("first storage listener");
        second
            .eval(
                "window.__storage = null; addEventListener('storage', function (event) { window.__storage = event.key + '=' + event.newValue + '@' + event.url; });".to_owned(),
            )
            .expect("second storage listener");
        first
            .eval("localStorage.setItem('key', 'value')".to_owned())
            .expect("set");
        second.step();
        first.step();
        let storage = second
            .eval("window.__storage".to_owned())
            .expect("second storage");
        assert!(
            storage.starts_with("key=value@") && storage.contains("fan.test/one"),
            "a localStorage change does not reach the other tab: {storage}"
        );
        assert_eq!(
            first
                .eval("window.__storage === null".to_owned())
                .expect("first storage"),
            "true",
            "a storage event is delivered to the tab that made the change"
        );
    }

    #[test]
    fn window_close_reports_the_closed_tab_and_closed_tabs_short_circuit() {
        let context = context();
        let opener = tab(&context.state, "https://close.test/page");
        opener
            .eval("window.__child = window.open('about:blank', 'closer'); 1".to_owned())
            .expect("open");
        let popup = super::materialize_opened_tabs(&context.state)
            .pop()
            .expect("the opened tab")
            .2;
        let id = popup.window_id().expect("a popup window id");
        popup
            .eval("window.opener.close()".to_owned())
            .expect("close opener");
        assert!(
            !opener.is_closed(),
            "a popup closed the host tab that opened it"
        );
        popup.eval("window.close()".to_owned()).expect("close");
        assert!(popup.is_closed(), "window.close does not close the tab");
        assert_eq!(context.take_closed_tabs(), vec![id]);
        assert!(popup.step().is_none(), "a closed tab still steps");
        assert!(
            popup.eval("1".to_owned()).is_err(),
            "a closed tab still evaluates script"
        );
        assert!(popup.url().is_err(), "a closed tab still reports its URL");
        assert!(
            popup.events().expect("events").is_empty(),
            "a closed tab still reports events"
        );
    }

    #[test]
    fn dropping_a_tab_releases_its_window_and_session_storage() {
        let context = context();
        let owner;
        {
            let tab = tab(&context.state, "https://drop.test/page");
            owner = tab.owner;
            let origin = StorageKey::parse("https://drop.test").expect("origin");
            let _ = context
                .state
                .storage
                .session()
                .set(owner, &origin, "key", "value");
            assert_eq!(
                context.state.storage.session().export(owner).len(),
                1,
                "the session storage was not created"
            );
        }
        assert!(
            context.state.windows.record(owner).is_none(),
            "dropping a tab leaves its window record behind"
        );
        assert!(
            context.state.storage.session().export(owner).is_empty(),
            "dropping a tab leaves its sessionStorage behind"
        );
    }

    #[test]
    fn set_user_agent_overrides_only_the_tab() {
        let context = context();
        let tab = tab(&context.state, "https://agent.test/page");
        let original = tab.user_agent();
        tab.set_user_agent(Some("chrome".to_owned()))
            .expect("agent");
        let changed = tab.user_agent();
        assert_ne!(
            changed, original,
            "set-user-agent does not change the agent"
        );
        assert!(
            changed.contains("Chrome"),
            "the chrome identity is not in the tab agent: {changed}"
        );
        assert_eq!(
            context.state.agent.identity().user_agent.as_str(),
            original,
            "a tab override changes the context's default agent"
        );
        tab.set_user_agent(None).expect("reset");
        assert_eq!(tab.user_agent(), original);
    }

    #[test]
    fn context_time_zone_backs_date_and_intl() {
        let zone = renderer::TimeZone::parse(
            renderer::TimeZoneId::parse("Asia/Jakarta").expect("iana zone"),
        );
        let context = Arc::new(ContextState::with_time_zone(
            net::ValidIdentity::default(),
            zone,
        ));
        let tab = tab(&context, "https://zone.test/page");
        assert_eq!(
            tab.eval("new Date(0).getTimezoneOffset()".to_owned())
                .expect("offset"),
            "-420",
            "a tab ignores its context time zone"
        );
        assert_eq!(
            tab.eval("Intl.DateTimeFormat().resolvedOptions().timeZone".to_owned())
                .expect("zone name"),
            "Asia/Jakarta",
            "Intl reports a time zone other than the context's"
        );
    }
}
