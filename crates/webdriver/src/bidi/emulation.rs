// https://w3c.github.io/webdriver-bidi/#module-emulation

use std::sync::Arc;

use browser::{
    FrameId, Identity, MediaFeatureValue, TabHandle, UserAgent, UserContextId, ValidIdentity,
};
use serde_json::{Value, json};

use crate::bidi::BidiState;
use crate::bidi::browsing_context::resolve_context;
use crate::bidi::page_emulation::{self, MediaFeatures, Scope};
use crate::bidi::protocol::{BidiError, BidiResult, require_object};

enum Targets {
    Contexts(Vec<TabHandle>),
    UserContexts(Vec<UserContextId>),
}

async fn resolve_targets(
    state: &Arc<BidiState>,
    map: &serde_json::Map<String, Value>,
) -> Result<Targets, BidiError> {
    let has_ctx = map.contains_key("contexts");
    let has_uc = map.contains_key("userContexts");
    if has_ctx && has_uc {
        return Err(BidiError::invalid_argument(
            "cannot specify both contexts and userContexts",
        ));
    }
    if let Some(val) = map.get("contexts") {
        let Some(arr) = val.as_array() else {
            return Err(BidiError::invalid_argument("contexts must be an array"));
        };
        if arr.is_empty() {
            return Err(BidiError::invalid_argument("contexts must not be empty"));
        }
        let mut tabs = Vec::with_capacity(arr.len());
        for item in arr {
            let Some(raw) = item.as_str() else {
                return Err(BidiError::invalid_argument("context must be a string"));
            };
            let (tab, frame) = resolve_context(state, raw).await?;
            if frame != FrameId::MAIN {
                return Err(BidiError::invalid_argument(
                    "emulation context must be top-level",
                ));
            }
            tabs.push(tab);
        }
        return Ok(Targets::Contexts(tabs));
    }
    let Some(val) = map.get("userContexts") else {
        return Err(BidiError::invalid_argument(
            "contexts or userContexts is required",
        ));
    };
    let Some(arr) = val.as_array() else {
        return Err(BidiError::invalid_argument("userContexts must be an array"));
    };
    if arr.is_empty() {
        return Err(BidiError::invalid_argument(
            "userContexts must not be empty",
        ));
    }
    let known = state.browser.user_contexts().unwrap_or_default();
    let mut user_contexts = Vec::with_capacity(arr.len());
    for item in arr {
        let Some(raw) = item.as_str() else {
            return Err(BidiError::invalid_argument("userContext must be a string"));
        };
        let Some(uc) = UserContextId::parse(raw) else {
            return Err(BidiError::no_such_user_context(raw));
        };
        if !known.contains(&uc) {
            return Err(BidiError::no_such_user_context(raw));
        }
        user_contexts.push(uc);
    }
    Ok(Targets::UserContexts(user_contexts))
}

fn tabs_in(state: &Arc<BidiState>, user_context: &UserContextId) -> Vec<TabHandle> {
    state
        .browser
        .tabs_in(user_context)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|id| state.browser.tab(id).ok())
        .collect()
}

fn user_context_error(error: browser::BrowserError, user_context: &UserContextId) -> BidiError {
    match error {
        browser::BrowserError::UnknownUserContext => {
            BidiError::no_such_user_context(user_context.as_str())
        }
        browser::BrowserError::UnknownTab
        | browser::BrowserError::InvalidOrigin
        | browser::BrowserError::InvalidStorageState
        | browser::BrowserError::PersistFailed
        | browser::BrowserError::TabIdExhausted
        | browser::BrowserError::TooManyTabs
        | browser::BrowserError::InvalidTimeZone
        | browser::BrowserError::Stopped => BidiError::unknown_error(error.to_string()),
    }
}

async fn record_emulated_user_contexts(state: &Arc<BidiState>, user_contexts: &[UserContextId]) {
    let Some(sid) = state.session_id.lock().await.clone() else {
        return;
    };
    let mut guard = state.sessions.lock().await;
    if let Some(session) = guard.open.get_mut(&sid) {
        session
            .emulated_user_contexts
            .extend(user_contexts.iter().cloned());
    }
}

fn emulated_identity(
    base: &ValidIdentity,
    user_agent: &UserAgent,
) -> Result<ValidIdentity, BidiError> {
    let mut identity = Identity::clone(base);
    identity.user_agent = user_agent.clone();
    ValidIdentity::try_from(identity).map_err(|err| BidiError::invalid_argument(err.to_string()))
}

// https://w3c.github.io/webdriver-bidi/#command-emulation-setUserAgentOverride
pub(crate) async fn set_user_agent_override(state: &Arc<BidiState>, params: &Value) -> BidiResult {
    let map = require_object(params, "params")?;
    let user_agent = match map.get("userAgent") {
        Some(Value::Null) => None,
        Some(Value::String(s)) => {
            Some(UserAgent::parse(s).map_err(|err| BidiError::invalid_argument(err.to_string()))?)
        }
        _ => {
            return Err(BidiError::invalid_argument(
                "userAgent must be a string or null",
            ));
        }
    };
    match resolve_targets(state, map).await? {
        Targets::Contexts(tabs) => {
            let identity = user_agent
                .as_ref()
                .map(|user_agent| emulated_identity(state.browser.identity(), user_agent))
                .transpose()?;
            for tab in tabs {
                let _ = tab.set_identity(identity.clone()).await;
            }
        }
        Targets::UserContexts(user_contexts) => {
            record_emulated_user_contexts(state, &user_contexts).await;
            let mut overrides = Vec::with_capacity(user_contexts.len());
            for user_context in user_contexts {
                let identity = match &user_agent {
                    Some(user_agent) => {
                        let base = state
                            .browser
                            .user_context_identity(&user_context)
                            .map_err(|error| user_context_error(error, &user_context))?;
                        Some(emulated_identity(&base, user_agent)?)
                    }
                    None => None,
                };
                overrides.push((user_context, identity));
            }
            for (user_context, identity) in overrides {
                state
                    .browser
                    .set_user_context_identity_override(&user_context, identity)
                    .map_err(|error| user_context_error(error, &user_context))?;
                for tab in tabs_in(state, &user_context) {
                    let _ = tab.sync_identity().await;
                }
            }
        }
    }
    Ok(json!({}))
}

// https://w3c.github.io/webdriver-bidi/#command-emulation-setScriptingEnabled
pub(crate) async fn set_scripting_enabled(state: &Arc<BidiState>, params: &Value) -> BidiResult {
    let map = require_object(params, "params")?;
    match map.get("enabled") {
        Some(Value::Bool(false) | Value::Null) => {}
        _ => {
            return Err(BidiError::invalid_argument("enabled must be false or null"));
        }
    }
    let _targets = resolve_targets(state, map).await?;
    Ok(json!({}))
}

// https://w3c.github.io/webdriver-bidi/#command-emulation-setTimezoneOverride
pub(crate) async fn set_timezone_override(state: &Arc<BidiState>, params: &Value) -> BidiResult {
    let map = require_object(params, "params")?;
    let time_zone = match map.get("timezone") {
        Some(Value::Null) => None,
        Some(Value::String(identifier)) if !identifier.is_empty() => Some(
            browser::TimeZone::parse(identifier)
                .map_err(|error| BidiError::invalid_argument(error.to_string()))?,
        ),
        _ => {
            return Err(BidiError::invalid_argument(
                "timezone must be a non-empty string or null",
            ));
        }
    };
    let tabs = match resolve_targets(state, map).await? {
        Targets::Contexts(tabs) => tabs,
        Targets::UserContexts(user_contexts) => {
            record_emulated_user_contexts(state, &user_contexts).await;
            let mut tabs = Vec::new();
            for user_context in user_contexts {
                state
                    .browser
                    .set_user_context_time_zone(&user_context, time_zone.clone())
                    .map_err(|error| user_context_error(error, &user_context))?;
                tabs.extend(tabs_in(state, &user_context));
            }
            tabs
        }
    };
    let mut failure = None;
    for tab in tabs {
        if let Err(error) = tab.set_time_zone(time_zone.clone()).await {
            failure.get_or_insert(error);
        }
    }
    match failure {
        Some(error) => Err(BidiError::unknown_error(error.to_string())),
        None => Ok(json!({})),
    }
}

// https://w3c.github.io/webdriver-bidi/#command-emulation-setLocaleOverride
pub(crate) async fn set_locale_override(state: &Arc<BidiState>, params: &Value) -> BidiResult {
    let map = require_object(params, "params")?;
    match map.get("locale") {
        Some(Value::Null) => {}
        Some(Value::String(s)) if !s.is_empty() => {}
        _ => {
            return Err(BidiError::invalid_argument(
                "locale must be a non-empty string or null",
            ));
        }
    }
    let _targets = resolve_targets(state, map).await?;
    Ok(json!({}))
}

fn validate_geolocation_coordinates(coords: &Value) -> Result<(), BidiError> {
    let obj = require_object(coords, "coordinates")?;
    let lat = obj
        .get("latitude")
        .and_then(Value::as_f64)
        .ok_or_else(|| BidiError::invalid_argument("latitude must be a number"))?;
    let lon = obj
        .get("longitude")
        .and_then(Value::as_f64)
        .ok_or_else(|| BidiError::invalid_argument("longitude must be a number"))?;
    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
        return Err(BidiError::invalid_argument("coordinates out of range"));
    }
    if let Some(acc) = obj.get("accuracy") {
        let Some(v) = acc.as_f64() else {
            return Err(BidiError::invalid_argument("accuracy must be a number"));
        };
        if !v.is_finite() || v < 0.0 {
            return Err(BidiError::invalid_argument("accuracy must be non-negative"));
        }
    }
    let has_non_null_altitude = match obj.get("altitude") {
        None | Some(Value::Null) => false,
        Some(v) => {
            if v.as_f64().is_none_or(|n| !n.is_finite()) {
                return Err(BidiError::invalid_argument(
                    "altitude must be a number or null",
                ));
            }
            true
        }
    };
    if let Some(alt_acc) = obj.get("altitudeAccuracy")
        && !alt_acc.is_null()
    {
        let Some(v) = alt_acc.as_f64() else {
            return Err(BidiError::invalid_argument(
                "altitudeAccuracy must be a number or null",
            ));
        };
        if !v.is_finite() || v < 0.0 {
            return Err(BidiError::invalid_argument(
                "altitudeAccuracy must be non-negative",
            ));
        }
        if !has_non_null_altitude {
            return Err(BidiError::invalid_argument(
                "altitudeAccuracy requires altitude",
            ));
        }
    }
    if let Some(heading) = obj.get("heading")
        && !heading.is_null()
    {
        let Some(v) = heading.as_f64() else {
            return Err(BidiError::invalid_argument(
                "heading must be a number or null",
            ));
        };
        if !v.is_finite() || !(0.0..360.0).contains(&v) {
            return Err(BidiError::invalid_argument("heading must be in [0, 360)"));
        }
    }
    if let Some(speed) = obj.get("speed")
        && !speed.is_null()
    {
        let Some(v) = speed.as_f64() else {
            return Err(BidiError::invalid_argument(
                "speed must be a number or null",
            ));
        };
        if !v.is_finite() || v < 0.0 {
            return Err(BidiError::invalid_argument("speed must be non-negative"));
        }
    }
    Ok(())
}

// https://w3c.github.io/webdriver-bidi/#command-emulation-setGeolocationOverride
pub(crate) async fn set_geolocation_override(state: &Arc<BidiState>, params: &Value) -> BidiResult {
    let map = require_object(params, "params")?;
    let has_coords = map.contains_key("coordinates");
    let has_error = map.contains_key("error");
    if has_coords == has_error {
        return Err(BidiError::invalid_argument(
            "exactly one of coordinates or error must be provided",
        ));
    }
    if let Some(coords) = map.get("coordinates")
        && !coords.is_null()
    {
        validate_geolocation_coordinates(coords)?;
    }
    if let Some(err_val) = map.get("error") {
        let obj = require_object(err_val, "error")?;
        let typ = obj
            .get("type")
            .and_then(Value::as_str)
            .ok_or_else(|| BidiError::invalid_argument("error.type must be a string"))?;
        if typ != "positionUnavailable" {
            return Err(BidiError::invalid_argument(format!(
                "invalid geolocation error type: {typ}"
            )));
        }
    }
    let _targets = resolve_targets(state, map).await?;
    Ok(json!({}))
}

// https://w3c.github.io/permissions/#webdriver-bidi
pub(crate) async fn set_permission(state: &Arc<BidiState>, params: &Value) -> BidiResult {
    let map = require_object(params, "params")?;
    let desc = map
        .get("descriptor")
        .ok_or_else(|| BidiError::invalid_argument("descriptor is required"))?;
    let desc_obj = require_object(desc, "descriptor")?;
    let name = desc_obj
        .get("name")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| BidiError::invalid_argument("descriptor.name must be a non-empty string"))?;
    let perm_state = map
        .get("state")
        .and_then(Value::as_str)
        .ok_or_else(|| BidiError::invalid_argument("state must be a string"))?;
    if !matches!(perm_state, "granted" | "denied" | "prompt") {
        return Err(BidiError::invalid_argument(format!(
            "invalid permission state: {perm_state}"
        )));
    }
    let _origin = map
        .get("origin")
        .and_then(Value::as_str)
        .ok_or_else(|| BidiError::invalid_argument("origin must be a string"))?;
    if let Some(uc_val) = map.get("userContext") {
        let Some(raw) = uc_val.as_str() else {
            return Err(BidiError::invalid_argument("userContext must be a string"));
        };
        let Some(uc) = UserContextId::parse(raw) else {
            return Err(BidiError::no_such_user_context(raw));
        };
        let known = state.browser.user_contexts().unwrap_or_default();
        if !known.contains(&uc) {
            return Err(BidiError::no_such_user_context(raw));
        }
    }
    let sid = state.session_id.lock().await.clone();
    if let Some(sid) = sid {
        let mut guard = state.sessions.lock().await;
        if let Some(session) = guard.open.get_mut(&sid) {
            session
                .permissions
                .insert(name.to_owned(), perm_state.to_owned());
        }
    }
    Ok(json!({}))
}

// https://w3c.github.io/webdriver-bidi/#command-emulation-setForcedColorsModeThemeOverride
pub(crate) async fn set_forced_colors_mode_theme_override(
    state: &Arc<BidiState>,
    params: &Value,
) -> BidiResult {
    let map = require_object(params, "params")?;
    match map.get("theme") {
        Some(Value::Null) => {}
        Some(Value::String(s)) if matches!(s.as_str(), "light" | "dark") => {}
        _ => {
            return Err(BidiError::invalid_argument(
                "theme must be 'light', 'dark', or null",
            ));
        }
    }
    let _targets = resolve_targets(state, map).await?;
    Ok(json!({}))
}

// https://w3c.github.io/webdriver-bidi/#command-emulation-setScreenOrientationOverride
pub(crate) async fn set_screen_orientation_override(
    state: &Arc<BidiState>,
    params: &Value,
) -> BidiResult {
    let map = require_object(params, "params")?;
    if let Some(orient) = map.get("screenOrientation")
        && !orient.is_null()
    {
        let obj = require_object(orient, "screenOrientation")?;
        let natural = obj
            .get("natural")
            .and_then(Value::as_str)
            .ok_or_else(|| BidiError::invalid_argument("natural must be a string"))?;
        if !matches!(natural, "portrait" | "landscape") {
            return Err(BidiError::invalid_argument("invalid natural orientation"));
        }
        let typ = obj
            .get("type")
            .and_then(Value::as_str)
            .ok_or_else(|| BidiError::invalid_argument("type must be a string"))?;
        if !matches!(
            typ,
            "portrait-primary" | "portrait-secondary" | "landscape-primary" | "landscape-secondary"
        ) {
            return Err(BidiError::invalid_argument("invalid orientation type"));
        }
    }
    let _targets = resolve_targets(state, map).await?;
    Ok(json!({}))
}

// https://w3c.github.io/webdriver-bidi/#cddl-type-js-uint
fn js_uint(value: &Value) -> Option<u64> {
    value
        .as_u64()
        .filter(|number| *number <= crate::session::MAX_SAFE_INT)
}

enum MediaFeatureKind {
    Keywords(&'static [&'static str]),
    Uint,
    Grid,
}

// https://w3c.github.io/webdriver-bidi/#command-emulation-setMediaFeaturesOverride
const MEDIA_FEATURES: &[(&str, MediaFeatureKind)] = &[
    ("any-hover", MediaFeatureKind::Keywords(&["none", "hover"])),
    (
        "any-pointer",
        MediaFeatureKind::Keywords(&["none", "coarse", "fine"]),
    ),
    ("color", MediaFeatureKind::Uint),
    (
        "color-gamut",
        MediaFeatureKind::Keywords(&["srgb", "p3", "rec2020"]),
    ),
    ("color-index", MediaFeatureKind::Uint),
    (
        "display-mode",
        MediaFeatureKind::Keywords(&[
            "fullscreen",
            "standalone",
            "minimal-ui",
            "browser",
            "picture-in-picture",
        ]),
    ),
    (
        "dynamic-range",
        MediaFeatureKind::Keywords(&["standard", "high"]),
    ),
    (
        "environment-blending",
        MediaFeatureKind::Keywords(&["opaque", "additive", "subtractive"]),
    ),
    (
        "forced-colors",
        MediaFeatureKind::Keywords(&["none", "active"]),
    ),
    ("grid", MediaFeatureKind::Grid),
    ("horizontal-viewport-segments", MediaFeatureKind::Uint),
    ("hover", MediaFeatureKind::Keywords(&["none", "hover"])),
    (
        "inverted-colors",
        MediaFeatureKind::Keywords(&["none", "inverted"]),
    ),
    ("monochrome", MediaFeatureKind::Uint),
    (
        "nav-controls",
        MediaFeatureKind::Keywords(&["none", "back"]),
    ),
    (
        "overflow-block",
        MediaFeatureKind::Keywords(&["none", "scroll", "optional-paged", "paged"]),
    ),
    (
        "overflow-inline",
        MediaFeatureKind::Keywords(&["none", "scroll"]),
    ),
    (
        "pointer",
        MediaFeatureKind::Keywords(&["none", "coarse", "fine"]),
    ),
    (
        "prefers-color-scheme",
        MediaFeatureKind::Keywords(&["light", "dark"]),
    ),
    (
        "prefers-contrast",
        MediaFeatureKind::Keywords(&["no-preference", "more", "less", "custom"]),
    ),
    (
        "prefers-reduced-data",
        MediaFeatureKind::Keywords(&["no-preference", "reduce"]),
    ),
    (
        "prefers-reduced-motion",
        MediaFeatureKind::Keywords(&["no-preference", "reduce"]),
    ),
    (
        "prefers-reduced-transparency",
        MediaFeatureKind::Keywords(&["no-preference", "reduce"]),
    ),
    (
        "scan",
        MediaFeatureKind::Keywords(&["interlace", "progressive"]),
    ),
    (
        "scripting",
        MediaFeatureKind::Keywords(&["none", "initial-only", "enabled"]),
    ),
    (
        "update",
        MediaFeatureKind::Keywords(&["none", "slow", "fast"]),
    ),
    ("vertical-viewport-segments", MediaFeatureKind::Uint),
    (
        "video-color-gamut",
        MediaFeatureKind::Keywords(&["srgb", "p3", "rec2020"]),
    ),
    (
        "video-dynamic-range",
        MediaFeatureKind::Keywords(&["standard", "high"]),
    ),
];

fn parse_media_feature(name: &str, value: &Value) -> Result<Option<MediaFeatureValue>, BidiError> {
    let Some((_, kind)) = MEDIA_FEATURES.iter().find(|(known, _)| *known == name) else {
        return Err(BidiError::invalid_argument(format!(
            "unknown media feature: {name}"
        )));
    };
    if value.is_null() {
        return Ok(None);
    }
    let parsed = match kind {
        MediaFeatureKind::Keywords(keywords) => value
            .as_str()
            .filter(|keyword| keywords.contains(keyword))
            .map(|keyword| MediaFeatureValue::Keyword(keyword.to_owned())),
        MediaFeatureKind::Uint => js_uint(value).map(MediaFeatureValue::Integer),
        MediaFeatureKind::Grid => js_uint(value)
            .filter(|number| *number <= 1)
            .map(MediaFeatureValue::Integer),
    };
    parsed.map(Some).ok_or_else(|| {
        BidiError::invalid_argument(format!("invalid value for media feature {name}"))
    })
}

async fn resolve_scope(
    state: &Arc<BidiState>,
    map: &serde_json::Map<String, Value>,
) -> Result<Scope, BidiError> {
    if !map.contains_key("contexts") && !map.contains_key("userContexts") {
        return Ok(Scope::Global);
    }
    Ok(match resolve_targets(state, map).await? {
        Targets::Contexts(tabs) => Scope::Contexts(tabs.iter().map(TabHandle::id).collect()),
        Targets::UserContexts(user_contexts) => Scope::UserContexts(user_contexts),
    })
}

// https://w3c.github.io/webdriver-bidi/#command-emulation-setMediaFeaturesOverride
pub(crate) async fn set_media_features_override(
    state: &Arc<BidiState>,
    params: &Value,
) -> BidiResult {
    let map = require_object(params, "params")?;
    let features = match map.get("features") {
        Some(Value::Null) => None,
        Some(Value::Object(entries)) => {
            let mut features = MediaFeatures::new();
            for (name, value) in entries {
                features.insert(name.clone(), parse_media_feature(name, value)?);
            }
            Some(features)
        }
        _ => {
            return Err(BidiError::invalid_argument(
                "features must be an object or null",
            ));
        }
    };
    let scope = resolve_scope(state, map).await?;
    page_emulation::update(state, &scope, |overrides| {
        overrides.store_media_features(&scope, features);
    })
    .await;
    Ok(json!({}))
}

// https://w3c.github.io/webdriver-bidi/#command-emulation-setTouchOverride
pub(crate) async fn set_touch_override(state: &Arc<BidiState>, params: &Value) -> BidiResult {
    let map = require_object(params, "params")?;
    let max_touch_points = match map.get("maxTouchPoints") {
        Some(Value::Null) => None,
        Some(value) => Some(
            js_uint(value)
                .filter(|number| *number >= 1)
                .ok_or_else(|| {
                    BidiError::invalid_argument("maxTouchPoints must be an integer of at least 1")
                })?,
        ),
        None => {
            return Err(BidiError::invalid_argument("maxTouchPoints is required"));
        }
    };
    let scope = resolve_scope(state, map).await?;
    page_emulation::update(state, &scope, |overrides| {
        overrides.store_max_touch_points(&scope, max_touch_points);
    })
    .await;
    Ok(json!({}))
}
