// https://w3c.github.io/webdriver-bidi/#module-browser

use std::collections::HashMap;
use std::sync::Arc;

use browser::{FrameId, TabId, UserContextId, UserContextOptions};
#[cfg(not(target_family = "wasm"))]
use browser::{Proxy, ProxyRules, SocksProxy, SocksVersion};
use serde_json::{Value, json};

use crate::bidi::BidiState;
use crate::bidi::protocol::{BidiError, BidiResult, optional_bool, require_object, require_str};
use crate::lock;
use crate::session::{
    CapabilityError, SCREEN_SIZE, format_context_id, is_safe_i64, parse_bidi_prompt_handler,
    parse_context_id, validate_proxy_object,
};

// https://w3c.github.io/webdriver-bidi/#command-browser-close
pub(crate) fn close(state: &Arc<BidiState>) -> Value {
    state.flow.request_shutdown();
    json!({})
}

// https://w3c.github.io/webdriver-bidi/#command-browser-createUserContext
pub(crate) async fn create_user_context(state: &Arc<BidiState>, params: &Value) -> BidiResult {
    let map = require_object(params, "params")?;
    let accept_insecure_certs = optional_bool(map, "acceptInsecureCerts")?;
    if let Some(proxy) = map.get("proxy") {
        validate_proxy_object(proxy).map_err(capability_error)?;
        #[cfg(target_family = "wasm")]
        wasm_proxy(proxy)?;
    }
    let prompt_behavior = map
        .get("unhandledPromptBehavior")
        .map(parse_bidi_prompt_handler)
        .transpose()
        .map_err(capability_error)?;
    let options = UserContextOptions {
        accept_insecure_certs,
        prompt_behavior,
        ..UserContextOptions::default()
    };
    #[cfg(not(target_family = "wasm"))]
    let options = UserContextOptions {
        proxy: map.get("proxy").map(proxy_rules).transpose()?.flatten(),
        ..options
    };
    let id = state
        .browser
        .create_user_context_with(options)
        .await
        .map_err(user_context_error)?;
    crate::bidi::script::apply_global_preload_scripts(state, &id).await;
    Ok(json!({ "userContext": id.as_str() }))
}

fn capability_error(err: CapabilityError) -> BidiError {
    match err {
        CapabilityError::InvalidArgument(msg) | CapabilityError::SessionNotCreated(msg) => {
            BidiError::invalid_argument(msg)
        }
    }
}

fn user_context_error(error: browser::BrowserError) -> BidiError {
    match error {
        browser::BrowserError::UnsupportedUserContextOption => {
            BidiError::unsupported_operation(error.to_string())
        }
        browser::BrowserError::UnknownTab
        | browser::BrowserError::UnknownUserContext
        | browser::BrowserError::InvalidOrigin
        | browser::BrowserError::InvalidStorageState
        | browser::BrowserError::PersistFailed
        | browser::BrowserError::TabIdExhausted
        | browser::BrowserError::TooManyTabs
        | browser::BrowserError::InvalidTimeZone
        | browser::BrowserError::OffscreenExists
        | browser::BrowserError::ServiceWorker(_)
        | browser::BrowserError::Stopped => BidiError::unknown_error(error.to_string()),
    }
}

// https://w3c.github.io/webdriver-bidi/#command-browser-createUserContext
#[cfg(target_family = "wasm")]
fn wasm_proxy(value: &Value) -> Result<(), BidiError> {
    match value.get("proxyType").and_then(Value::as_str) {
        Some("system" | "direct") => Ok(()),
        _ => Err(BidiError::unsupported_operation(
            "this build cannot configure a proxy per user context",
        )),
    }
}

// https://w3c.github.io/webdriver/#proxy
// https://w3c.github.io/webdriver-bidi/#type-session-ProxyConfiguration — None keeps the browser's own proxy settings.
#[cfg(not(target_family = "wasm"))]
fn proxy_rules(value: &Value) -> Result<Option<ProxyRules>, BidiError> {
    let proxy_type = value
        .get("proxyType")
        .and_then(Value::as_str)
        .unwrap_or_default();
    match proxy_type {
        "system" => Ok(None),
        "direct" => Ok(Some(ProxyRules::default())),
        "manual" => {
            let http_proxy = |field: &str| -> Result<Option<Proxy>, BidiError> {
                value
                    .get(field)
                    .and_then(Value::as_str)
                    .map(|host| {
                        format!("http://{host}").parse::<Proxy>().map_err(|_| {
                            BidiError::unsupported_operation(format!("unsupported {field}: {host}"))
                        })
                    })
                    .transpose()
            };
            let socks = match value.get("socksProxy").and_then(Value::as_str) {
                Some(host) => {
                    let version = match value.get("socksVersion").and_then(Value::as_u64) {
                        Some(4) => SocksVersion::V4,
                        Some(5) => SocksVersion::V5,
                        other => {
                            return Err(BidiError::unsupported_operation(format!(
                                "unsupported socksVersion: {}",
                                other.map_or_else(|| "none".to_owned(), |v| v.to_string())
                            )));
                        }
                    };
                    Some(SocksProxy::new(host, version).map_err(|_| {
                        BidiError::unsupported_operation(format!("unsupported socksProxy: {host}"))
                    })?)
                }
                None => None,
            };
            let bypass =
                value
                    .get("noProxy")
                    .and_then(Value::as_array)
                    .map_or_else(Vec::new, |entries| {
                        entries
                            .iter()
                            .filter_map(Value::as_str)
                            .map(str::to_owned)
                            .collect()
                    });
            Ok(Some(ProxyRules {
                http: http_proxy("httpProxy")?,
                https: http_proxy("sslProxy")?,
                socks,
                bypass,
            }))
        }
        other => Err(BidiError::unsupported_operation(format!(
            "proxyType {other} is not supported"
        ))),
    }
}

// https://w3c.github.io/webdriver-bidi/#command-browser-getUserContexts
pub(crate) fn get_user_contexts(state: &Arc<BidiState>) -> BidiResult {
    let contexts = state
        .browser
        .user_contexts()
        .map_err(|err| BidiError::unknown_error(err.to_string()))?;
    let list: Vec<Value> = contexts
        .into_iter()
        .map(|uc| json!({ "userContext": uc.as_str() }))
        .collect();
    Ok(json!({ "userContexts": list }))
}

// https://w3c.github.io/webdriver-bidi/#command-browser-removeUserContext
pub(crate) async fn remove_user_context(state: &Arc<BidiState>, params: &Value) -> BidiResult {
    let map = require_object(params, "params")?;
    let raw = require_str(map, "userContext")?;
    let Some(id) = UserContextId::parse(raw) else {
        return Err(BidiError::no_such_user_context(format!(
            "unknown user context: {raw}"
        )));
    };
    if id.is_default() {
        return Err(BidiError::invalid_argument(
            "cannot remove default user context",
        ));
    }
    state
        .browser
        .remove_user_context(&id)
        .await
        .map_err(|err| match err {
            browser::BrowserError::UnknownUserContext => {
                BidiError::no_such_user_context(format!("unknown user context: {raw}"))
            }
            other => BidiError::unknown_error(other.to_string()),
        })?;
    Ok(json!({}))
}

// https://w3c.github.io/webdriver-bidi/#type-browser-ClientWindowInfo
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WindowState {
    Fullscreen { restore_size: (u32, u32) },
    Maximized { restore_size: (u32, u32) },
    Minimized,
    Normal,
}

impl WindowState {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Fullscreen { .. } => "fullscreen",
            Self::Maximized { .. } => "maximized",
            Self::Minimized => "minimized",
            Self::Normal => "normal",
        }
    }

    const fn fills_screen(self) -> bool {
        matches!(self, Self::Fullscreen { .. } | Self::Maximized { .. })
    }

    const fn is_minimized(self) -> bool {
        matches!(self, Self::Minimized)
    }

    const fn restore_size(self) -> Option<(u32, u32)> {
        match self {
            Self::Fullscreen { restore_size } | Self::Maximized { restore_size } => {
                Some(restore_size)
            }
            Self::Minimized | Self::Normal => None,
        }
    }
}

// https://w3c.github.io/webdriver-bidi/#command-browser-setClientWindowState
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RequestedState {
    Fullscreen,
    Maximized,
    Minimized,
    Normal,
}

impl RequestedState {
    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "fullscreen" => Some(Self::Fullscreen),
            "maximized" => Some(Self::Maximized),
            "minimized" => Some(Self::Minimized),
            "normal" => Some(Self::Normal),
            _ => None,
        }
    }
}

// https://w3c.github.io/webdriver-bidi/#cddl-type-browserclientwindowrectstate
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ClientWindowRect {
    width: Option<u32>,
    height: Option<u32>,
    x: Option<i64>,
    y: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ClientWindow {
    state: WindowState,
    x: i64,
    y: i64,
}

impl Default for ClientWindow {
    fn default() -> Self {
        Self {
            state: WindowState::Normal,
            x: 0,
            y: 0,
        }
    }
}

impl ClientWindow {
    // https://w3c.github.io/webdriver-bidi/#command-browser-setClientWindowState
    pub(crate) fn transition(
        self,
        target: RequestedState,
        rect: ClientWindowRect,
        current_size: (u32, u32),
    ) -> (Self, (u32, u32)) {
        match target {
            RequestedState::Fullscreen => (
                Self {
                    state: WindowState::Fullscreen {
                        restore_size: self.state.restore_size().unwrap_or(current_size),
                    },
                    ..self
                },
                SCREEN_SIZE,
            ),
            RequestedState::Maximized => (
                Self {
                    state: WindowState::Maximized {
                        restore_size: self.state.restore_size().unwrap_or(current_size),
                    },
                    ..self
                },
                SCREEN_SIZE,
            ),
            RequestedState::Minimized => (
                Self {
                    state: WindowState::Minimized,
                    ..self
                },
                current_size,
            ),
            RequestedState::Normal => {
                let restore_size = self.state.restore_size().unwrap_or(current_size);
                (
                    Self {
                        state: WindowState::Normal,
                        x: rect.x.unwrap_or(self.x),
                        y: rect.y.unwrap_or(self.y),
                    },
                    (
                        rect.width.unwrap_or(restore_size.0),
                        rect.height.unwrap_or(restore_size.1),
                    ),
                )
            }
        }
    }

    // https://w3c.github.io/webdriver-bidi/#command-browsingContext-activate
    const fn reactivate(self) -> Self {
        match self.state {
            WindowState::Minimized => Self {
                state: WindowState::Normal,
                ..self
            },
            _ => self,
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct ClientWindows {
    windows: HashMap<TabId, ClientWindow>,
    active: Option<TabId>,
}

impl ClientWindows {
    pub(crate) fn active(&mut self, live: &[TabId]) -> Option<TabId> {
        let current = self
            .active
            .filter(|tab| live.contains(tab) && !self.get(*tab).state.is_minimized());
        let next = current.or_else(|| {
            live.iter()
                .copied()
                .find(|tab| !self.get(*tab).state.is_minimized())
        });
        self.active = next;
        next
    }

    pub(crate) fn retain_live(&mut self, live: &[TabId]) {
        self.windows.retain(|tab, _| live.contains(tab));
    }

    pub(crate) fn activate(&mut self, tab: TabId) {
        self.active = Some(tab);
        if let Some(window) = self.windows.get_mut(&tab) {
            *window = window.reactivate();
        }
    }

    pub(crate) fn set(&mut self, tab: TabId, window: ClientWindow) {
        if window.state.is_minimized() && self.active == Some(tab) {
            self.active = None;
        }
        self.windows.insert(tab, window);
    }

    pub(crate) fn remove(&mut self, tab: TabId) {
        self.windows.remove(&tab);
        if self.active == Some(tab) {
            self.active = None;
        }
    }

    fn get(&self, tab: TabId) -> ClientWindow {
        self.windows.get(&tab).copied().unwrap_or_default()
    }
}

fn client_window_info(
    tab: TabId,
    window: ClientWindow,
    viewport: browser::Viewport,
    active: bool,
) -> Value {
    json!({
        "active": active,
        "clientWindow": format_context_id(tab, FrameId::MAIN),
        "height": viewport.height,
        "state": window.state.as_str(),
        "width": viewport.width,
        "x": if window.state.fills_screen() { 0 } else { window.x },
        "y": if window.state.fills_screen() { 0 } else { window.y },
    })
}

// https://w3c.github.io/webdriver-bidi/#command-browser-getClientWindows
pub(crate) async fn get_client_windows(state: &Arc<BidiState>) -> BidiResult {
    let ids = state
        .browser
        .all_tabs()
        .map_err(|err| BidiError::unknown_error(err.to_string()))?;
    let (active, records) = {
        let mut windows = lock(&state.client_windows);
        windows.retain_live(&ids);
        let active = windows.active(&ids);
        let records: Vec<ClientWindow> = ids.iter().map(|id| windows.get(*id)).collect();
        (active, records)
    };
    let mut out = Vec::with_capacity(ids.len());
    for (id, window) in ids.into_iter().zip(records) {
        let viewport = if let Ok(tab) = state.browser.tab(id) {
            tab.viewport().await.unwrap_or(browser::DEFAULT_VIEWPORT)
        } else {
            browser::DEFAULT_VIEWPORT
        };
        out.push(client_window_info(id, window, viewport, active == Some(id)));
    }
    Ok(json!({ "clientWindows": out }))
}

fn parse_js_int(val: &Value, field: &str, non_negative: bool) -> Result<i64, BidiError> {
    let n = if let Some(v) = val.as_i64() {
        v
    } else if let Some(v) = val.as_u64() {
        i64::try_from(v)
            .map_err(|_| BidiError::invalid_argument(format!("{field} out of range")))?
    } else {
        return Err(BidiError::invalid_argument(format!(
            "{field} must be an integer"
        )));
    };
    if !is_safe_i64(n) || (non_negative && n < 0) {
        return Err(BidiError::invalid_argument(format!("{field} out of range")));
    }
    Ok(n)
}

fn parse_optional_int(
    val: Option<&Value>,
    field: &str,
    non_negative: bool,
) -> Result<Option<i64>, BidiError> {
    val.map(|v| parse_js_int(v, field, non_negative))
        .transpose()
}

fn parse_window_size(val: Option<&Value>, field: &str) -> Result<Option<u32>, BidiError> {
    let Some(n) = parse_optional_int(val, field, true)? else {
        return Ok(None);
    };
    let size = u32::try_from(n)
        .map_err(|_| BidiError::invalid_argument(format!("{field} out of range")))?;
    Ok((size > 0).then_some(size))
}

// https://w3c.github.io/webdriver-bidi/#command-browser-setClientWindowState — WPT set_client_window_state/invalid.py expects "unknown error", not "no such client window", for an unknown clientWindow.
pub(crate) async fn set_client_window_state(state: &Arc<BidiState>, params: &Value) -> BidiResult {
    let map = require_object(params, "params")?;
    let window_id = require_str(map, "clientWindow")?;
    let raw_state = require_str(map, "state")?;
    let Some(target) = RequestedState::parse(raw_state) else {
        return Err(BidiError::invalid_argument(format!(
            "invalid client window state: {raw_state}"
        )));
    };
    let rect = if target == RequestedState::Normal {
        ClientWindowRect {
            width: parse_window_size(map.get("width"), "width")?,
            height: parse_window_size(map.get("height"), "height")?,
            x: parse_optional_int(map.get("x"), "x", false)?,
            y: parse_optional_int(map.get("y"), "y", false)?,
        }
    } else {
        ClientWindowRect::default()
    };
    let Some((tab_id, FrameId::MAIN)) = parse_context_id(window_id) else {
        return Err(BidiError::unknown_error(format!(
            "unknown clientWindow: {window_id}"
        )));
    };
    let tab = state
        .browser
        .tab(tab_id)
        .map_err(|_| BidiError::unknown_error(format!("unknown clientWindow: {window_id}")))?;
    let _transition = state.client_window_transition.lock().await;
    let current = tab
        .viewport()
        .await
        .map_err(|err| BidiError::unknown_error(err.to_string()))?;
    let (window, target_size) = {
        let windows = lock(&state.client_windows);
        windows
            .get(tab_id)
            .transition(target, rect, (current.width, current.height))
    };
    let ids = state
        .browser
        .all_tabs()
        .map_err(|err| BidiError::unknown_error(err.to_string()))?;
    if target_size != (current.width, current.height) {
        tab.set_viewport(current.with_size(target_size.0, target_size.1))
            .await
            .map_err(|err| BidiError::unknown_error(err.to_string()))?;
    }
    let active = {
        let mut windows = lock(&state.client_windows);
        windows.set(tab_id, window);
        windows.active(&ids) == Some(tab_id)
    };
    let viewport = tab
        .viewport()
        .await
        .map_err(|err| BidiError::unknown_error(err.to_string()))?;
    Ok(client_window_info(tab_id, window, viewport, active))
}

// https://w3c.github.io/webdriver-bidi/#command-browser-setDownloadBehavior
pub(crate) fn set_download_behavior(state: &Arc<BidiState>, params: &Value) -> BidiResult {
    let map = require_object(params, "params")?;
    let Some(behavior) = map.get("downloadBehavior") else {
        return Err(BidiError::invalid_argument("downloadBehavior is required"));
    };
    match behavior {
        Value::Null => {}
        Value::Object(obj) => {
            let kind = require_str(obj, "type")?;
            match kind {
                "allowed" => {
                    let _folder = require_str(obj, "destinationFolder")?;
                }
                "denied" => {}
                other => {
                    return Err(BidiError::invalid_argument(format!(
                        "invalid downloadBehavior type: {other}"
                    )));
                }
            }
        }
        _ => {
            return Err(BidiError::invalid_argument(
                "downloadBehavior must be an object or null",
            ));
        }
    }
    if let Some(ucs) = map.get("userContexts") {
        let Some(arr) = ucs.as_array() else {
            return Err(BidiError::invalid_argument("userContexts must be an array"));
        };
        if arr.is_empty() {
            return Err(BidiError::invalid_argument(
                "userContexts must not be empty",
            ));
        }
        let known = state.browser.user_contexts().unwrap_or_default();
        for item in arr {
            let Some(raw) = item.as_str() else {
                return Err(BidiError::invalid_argument("userContext must be a string"));
            };
            let Some(uc) = UserContextId::parse(raw) else {
                return Err(BidiError::no_such_user_context(format!(
                    "unknown user context: {raw}"
                )));
            };
            if !known.contains(&uc) {
                return Err(BidiError::no_such_user_context(format!(
                    "unknown user context: {raw}"
                )));
            }
        }
    }
    Ok(json!({}))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NORMAL_SIZE: (u32, u32) = (800, 600);

    // https://w3c.github.io/webdriver-bidi/#command-browser-getClientWindows
    #[test]
    fn active_window_follows_activation_and_close() {
        let (a, b) = (TabId::new(1), TabId::new(2));
        let mut windows = ClientWindows::default();
        assert_eq!(windows.active(&[a]), Some(a));
        windows.activate(b);
        assert_eq!(windows.active(&[a, b]), Some(b));
        windows.activate(a);
        assert_eq!(windows.active(&[a, b]), Some(a));
        windows.activate(b);
        windows.remove(b);
        assert_eq!(windows.active(&[a]), Some(a));
        assert_eq!(windows.active(&[]), None);
    }

    // https://w3c.github.io/webdriver-bidi/#type-browser-ClientWindowInfo
    #[test]
    fn window_info_pins_position_in_screen_filling_states() {
        let tab = TabId::new(3);
        let viewport = browser::DEFAULT_VIEWPORT;
        let mut window = ClientWindow {
            x: 150,
            y: 250,
            ..ClientWindow::default()
        };
        let info = client_window_info(tab, window, viewport, true);
        assert_eq!(
            (info["x"].as_i64(), info["y"].as_i64()),
            (Some(150), Some(250))
        );
        assert_eq!(info["state"], "normal");
        for (state, pinned) in [
            (
                WindowState::Maximized {
                    restore_size: NORMAL_SIZE,
                },
                true,
            ),
            (
                WindowState::Fullscreen {
                    restore_size: NORMAL_SIZE,
                },
                true,
            ),
            (WindowState::Minimized, false),
        ] {
            window.state = state;
            let info = client_window_info(tab, window, viewport, false);
            assert_eq!(info["state"], state.as_str());
            assert_eq!(info["x"].as_i64() == Some(0), pinned);
            assert_eq!(info["active"], false);
        }
    }

    // https://w3c.github.io/webdriver-bidi/#command-browser-setClientWindowState
    #[test]
    fn maximize_then_normal_restores_the_saved_size() {
        let (maximized, size) = ClientWindow::default().transition(
            RequestedState::Maximized,
            ClientWindowRect::default(),
            NORMAL_SIZE,
        );
        assert_eq!(
            maximized.state,
            WindowState::Maximized {
                restore_size: NORMAL_SIZE,
            }
        );
        assert_eq!(size, SCREEN_SIZE);
        let (normal, size) = maximized.transition(
            RequestedState::Normal,
            ClientWindowRect::default(),
            SCREEN_SIZE,
        );
        assert_eq!(normal.state, WindowState::Normal);
        assert_eq!(size, NORMAL_SIZE);
    }

    // https://w3c.github.io/webdriver-bidi/#command-browser-setClientWindowState
    #[test]
    fn fullscreen_to_maximized_keeps_the_saved_size() {
        let (fullscreen, _) = ClientWindow::default().transition(
            RequestedState::Fullscreen,
            ClientWindowRect::default(),
            NORMAL_SIZE,
        );
        let (maximized, size) = fullscreen.transition(
            RequestedState::Maximized,
            ClientWindowRect::default(),
            SCREEN_SIZE,
        );
        assert_eq!(
            maximized.state,
            WindowState::Maximized {
                restore_size: NORMAL_SIZE,
            }
        );
        assert_eq!(size, SCREEN_SIZE);
    }

    // https://w3c.github.io/webdriver-bidi/#command-browser-setClientWindowState
    #[test]
    fn maximized_to_maximized_keeps_the_first_saved_size() {
        let (maximized, _) = ClientWindow::default().transition(
            RequestedState::Maximized,
            ClientWindowRect::default(),
            NORMAL_SIZE,
        );
        let (again, _) = maximized.transition(
            RequestedState::Maximized,
            ClientWindowRect::default(),
            SCREEN_SIZE,
        );
        assert_eq!(again.state, maximized.state);
    }

    // https://w3c.github.io/webdriver-bidi/#command-browser-setClientWindowState
    #[test]
    fn named_states_ignore_the_rect_and_keep_the_position() {
        let rect = ClientWindowRect {
            width: Some(1),
            height: Some(2),
            x: Some(3),
            y: Some(4),
        };
        let positioned = ClientWindow {
            x: 150,
            y: 250,
            ..ClientWindow::default()
        };
        for (target, expected_size) in [
            (RequestedState::Fullscreen, SCREEN_SIZE),
            (RequestedState::Maximized, SCREEN_SIZE),
            (RequestedState::Minimized, NORMAL_SIZE),
        ] {
            let (window, size) = positioned.transition(target, rect, NORMAL_SIZE);
            assert_eq!((window.x, window.y), (150, 250));
            assert_eq!(size, expected_size);
        }
    }

    // https://w3c.github.io/webdriver-bidi/#command-browser-setClientWindowState
    #[test]
    fn normal_state_applies_the_rect_and_keeps_omitted_fields() {
        let (window, size) = ClientWindow {
            x: 150,
            y: 250,
            ..ClientWindow::default()
        }
        .transition(
            RequestedState::Normal,
            ClientWindowRect {
                width: Some(650),
                height: None,
                x: Some(30),
                y: None,
            },
            NORMAL_SIZE,
        );
        assert_eq!(window.state, WindowState::Normal);
        assert_eq!((window.x, window.y), (30, 250));
        assert_eq!(size, (650, NORMAL_SIZE.1));
    }

    // https://w3c.github.io/webdriver-bidi/#command-browser-setClientWindowState
    #[test]
    fn minimized_keeps_the_current_size_and_position() {
        let (window, size) = ClientWindow {
            x: 150,
            y: 250,
            ..ClientWindow::default()
        }
        .transition(
            RequestedState::Minimized,
            ClientWindowRect::default(),
            NORMAL_SIZE,
        );
        assert_eq!(window.state, WindowState::Minimized);
        assert_eq!((window.x, window.y), (150, 250));
        assert_eq!(size, NORMAL_SIZE);
        let (restored, size) = window.transition(
            RequestedState::Normal,
            ClientWindowRect::default(),
            NORMAL_SIZE,
        );
        assert_eq!(restored.state, WindowState::Normal);
        assert_eq!(size, NORMAL_SIZE);
    }

    // https://w3c.github.io/webdriver-bidi/#command-browser-getClientWindows
    #[test]
    fn minimized_windows_are_never_active() {
        let (a, b) = (TabId::new(1), TabId::new(2));
        let mut windows = ClientWindows::default();
        windows.activate(a);
        let (minimized, _) = ClientWindow::default().transition(
            RequestedState::Minimized,
            ClientWindowRect::default(),
            NORMAL_SIZE,
        );
        windows.set(a, minimized);
        assert_eq!(windows.active(&[a]), None);
        assert_eq!(windows.active(&[a, b]), Some(b));
    }

    // https://w3c.github.io/webdriver-bidi/#command-browsingContext-activate
    #[test]
    fn activation_restores_a_minimized_window_to_normal() {
        let tab = TabId::new(1);
        let mut windows = ClientWindows::default();
        let (minimized, _) = ClientWindow {
            x: 150,
            y: 250,
            ..ClientWindow::default()
        }
        .transition(
            RequestedState::Minimized,
            ClientWindowRect::default(),
            NORMAL_SIZE,
        );
        windows.set(tab, minimized);
        assert_eq!(windows.get(tab).state, WindowState::Minimized);
        windows.activate(tab);
        assert_eq!(windows.get(tab).state, WindowState::Normal);
        assert_eq!((windows.get(tab).x, windows.get(tab).y), (150, 250));
        assert_eq!(windows.active(&[tab]), Some(tab));
    }
}
