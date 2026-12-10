// https://w3c.github.io/webdriver-bidi/#module-input

use std::f64::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

use std::time::Duration;
use tokio::sync::Mutex;

use browser::RemoteValue;
use serde_json::{Map, Value, json};
use unicode_segmentation::UnicodeSegmentation;

use crate::actions::{self, ActionError, InputStates};
use crate::bidi::BidiState;
use crate::bidi::browsing_context::resolve_context;
use crate::bidi::protocol::{BidiError, BidiResult, require_object, require_str, runtime_js};
use crate::session::{MAX_SAFE_INT, format_context_id};

const SCRIPT_TIMEOUT: Duration = Duration::from_secs(30);
const RELEASE_TIMEOUT: Duration = Duration::from_secs(10);

fn validate_non_neg_int(map: &Map<String, Value>, key: &str) -> Result<Option<u64>, BidiError> {
    let Some(val) = map.get(key) else {
        return Ok(None);
    };
    let Some(n) = val.as_u64() else {
        return Err(BidiError::invalid_argument(format!(
            "{key} must be a non-negative integer"
        )));
    };
    if n > MAX_SAFE_INT {
        return Err(BidiError::invalid_argument(format!("{key} out of range")));
    }
    Ok(Some(n))
}

fn require_int_in_safe_range(map: &Map<String, Value>, key: &str) -> Result<i64, BidiError> {
    let Some(val) = map.get(key) else {
        return Err(BidiError::invalid_argument(format!("{key} is required")));
    };
    let Some(n) = val.as_i64() else {
        return Err(BidiError::invalid_argument(format!(
            "{key} must be an integer"
        )));
    };
    let max = i64::try_from(MAX_SAFE_INT).unwrap_or(i64::MAX);
    if !(-max..=max).contains(&n) {
        return Err(BidiError::invalid_argument(format!("{key} out of range")));
    }
    Ok(n)
}

fn require_number(map: &Map<String, Value>, key: &str) -> Result<f64, BidiError> {
    let Some(val) = map.get(key).and_then(Value::as_f64) else {
        return Err(BidiError::invalid_argument(format!(
            "{key} must be a number"
        )));
    };
    if !val.is_finite() {
        return Err(BidiError::invalid_argument(format!("{key} must be finite")));
    }
    Ok(val)
}

fn validate_pointer_common(item: &Map<String, Value>) -> Result<(), BidiError> {
    let _ = validate_non_neg_int(item, "width")?;
    let _ = validate_non_neg_int(item, "height")?;
    if let Some(p) = item.get("pressure")
        && p.as_f64().is_none_or(|v| !v.is_finite())
    {
        return Err(BidiError::invalid_argument("pressure must be a number"));
    }
    if let Some(tp) = item.get("tangentialPressure")
        && tp.as_f64().is_none_or(|v| !v.is_finite())
    {
        return Err(BidiError::invalid_argument(
            "tangentialPressure must be a number",
        ));
    }
    if let Some(twist) = validate_non_neg_int(item, "twist")?
        && twist > 359
    {
        return Err(BidiError::invalid_argument("twist must be in 0..=359"));
    }
    if let Some(alt) = item.get("altitudeAngle")
        && alt
            .as_f64()
            .is_none_or(|v| !v.is_finite() || !(0.0..=FRAC_PI_2).contains(&v))
    {
        return Err(BidiError::invalid_argument(
            "altitudeAngle must be in [0, pi/2]",
        ));
    }
    if let Some(az) = item.get("azimuthAngle")
        && az
            .as_f64()
            .is_none_or(|v| !v.is_finite() || !(0.0..=TAU).contains(&v))
    {
        return Err(BidiError::invalid_argument(
            "azimuthAngle must be in [0, 2*pi]",
        ));
    }
    Ok(())
}

fn validate_origin(origin: &Value, allow_pointer: bool) -> Result<Option<String>, BidiError> {
    if let Some(s) = origin.as_str() {
        if s == "viewport" || (allow_pointer && s == "pointer") {
            return Ok(None);
        }
        return Err(BidiError::invalid_argument(format!("invalid origin: {s}")));
    }
    let obj = require_object(origin, "origin")?;
    let typ = require_str(obj, "type")?;
    if typ != "element" {
        return Err(BidiError::invalid_argument(format!(
            "invalid origin type: {typ}"
        )));
    }
    let el = obj
        .get("element")
        .ok_or_else(|| BidiError::invalid_argument("origin.element is required"))?;
    let el_obj = require_object(el, "origin.element")?;
    let shared_id = require_str(el_obj, "sharedId")?;
    Ok(Some(shared_id.to_owned()))
}

fn normalize_action_sources(actions: &[Value]) -> Result<Vec<Value>, BidiError> {
    let mut normalized = Vec::with_capacity(actions.len());
    for source in actions {
        let obj = require_object(source, "action source")?;
        let typ = require_str(obj, "type")?;
        if !matches!(typ, "none" | "key" | "pointer" | "wheel") {
            return Err(BidiError::invalid_argument(format!(
                "invalid action source type: {typ}"
            )));
        }
        let _id = require_str(obj, "id")?;
        if typ == "pointer"
            && let Some(params_val) = obj.get("parameters")
        {
            let p_obj = require_object(params_val, "parameters")?;
            if let Some(pt_val) = p_obj.get("pointerType") {
                let Some(pt) = pt_val.as_str() else {
                    return Err(BidiError::invalid_argument("pointerType must be a string"));
                };
                if !matches!(pt, "mouse" | "pen" | "touch") {
                    return Err(BidiError::invalid_argument(format!(
                        "invalid pointerType: {pt}"
                    )));
                }
            }
        }
        let Some(items) = obj.get("actions").and_then(Value::as_array) else {
            return Err(BidiError::invalid_argument(
                "source.actions must be an array",
            ));
        };
        let mut norm_source = source.clone();
        if let Some(norm_items) = norm_source.get_mut("actions").and_then(Value::as_array_mut) {
            validate_source_items(typ, items, norm_items)?;
        }
        normalized.push(norm_source);
    }
    Ok(normalized)
}

fn validate_source_items(
    typ: &str,
    items: &[Value],
    norm_items: &mut [Value],
) -> Result<(), BidiError> {
    for (idx, item) in items.iter().enumerate() {
        let item_obj = require_object(item, "action item")?;
        let item_type = require_str(item_obj, "type")?;
        match (typ, item_type) {
            (_, "pause") => {
                let _ = validate_non_neg_int(item_obj, "duration")?;
            }
            ("key", "keyDown" | "keyUp") => {
                let val = require_str(item_obj, "value")?;
                if val.graphemes(true).count() != 1 {
                    return Err(BidiError::invalid_argument(
                        "key action value must be a single character",
                    ));
                }
            }
            ("pointer", "pointerCancel") => {}
            ("pointer", "pointerDown" | "pointerUp") => {
                if validate_non_neg_int(item_obj, "button")?.is_none() {
                    return Err(BidiError::invalid_argument("button is required"));
                }
                validate_pointer_common(item_obj)?;
            }
            ("pointer", "pointerMove") => {
                let _ = require_number(item_obj, "x")?;
                let _ = require_number(item_obj, "y")?;
                let _ = validate_non_neg_int(item_obj, "duration")?;
                validate_pointer_common(item_obj)?;
                if let Some(origin) = item_obj.get("origin")
                    && let Some(shared_id) = validate_origin(origin, true)?
                    && let Some(norm_item) = norm_items.get_mut(idx)
                {
                    norm_item["origin"] = json!({ "__tbBidiSharedId": shared_id });
                }
            }
            ("wheel", "scroll") => {
                let _ = require_int_in_safe_range(item_obj, "x")?;
                let _ = require_int_in_safe_range(item_obj, "y")?;
                let _ = require_int_in_safe_range(item_obj, "deltaX")?;
                let _ = require_int_in_safe_range(item_obj, "deltaY")?;
                let _ = validate_non_neg_int(item_obj, "duration")?;
                if let Some(origin) = item_obj.get("origin")
                    && let Some(shared_id) = validate_origin(origin, false)?
                    && let Some(norm_item) = norm_items.get_mut(idx)
                {
                    norm_item["origin"] = json!({ "__tbBidiSharedId": shared_id });
                }
            }
            _ => {
                return Err(BidiError::invalid_argument(format!(
                    "invalid action type '{item_type}' for source '{typ}'"
                )));
            }
        }
    }
    Ok(())
}

// https://w3c.github.io/webdriver-bidi/#command-input-performActions
pub(crate) async fn perform_actions(state: &Arc<BidiState>, params: &Value) -> BidiResult {
    let map = require_object(params, "params")?;
    let ctx = require_str(map, "context")?;
    let Some(actions) = map.get("actions").and_then(Value::as_array) else {
        return Err(BidiError::invalid_argument("actions must be an array"));
    };
    let (tab, frame) = resolve_context(state, ctx).await?;
    let normalized = normalize_action_sources(actions)?;
    let (states, queue) = input_runtime(state).await;
    let target = actions::Target {
        tab: &tab,
        frame,
        context: Some(format_context_id(tab.id(), frame)),
        runtime: runtime_js(),
        timeout: Some(SCRIPT_TIMEOUT),
    };
    match actions::perform(&target, &normalized, &states, &queue).await {
        Ok(()) => Ok(json!({})),
        Err(err) => Err(action_error(state, ctx, err).await),
    }
}

// https://w3c.github.io/webdriver/#dfn-input-state
async fn input_runtime(state: &Arc<BidiState>) -> (Arc<InputStates>, Arc<Mutex<()>>) {
    let sessions = state.sessions.lock().await;
    (
        Arc::clone(&sessions.input_states),
        Arc::clone(&sessions.actions_queue),
    )
}

async fn action_error(state: &Arc<BidiState>, ctx: &str, err: ActionError) -> BidiError {
    match err {
        ActionError::NoSuchNode | ActionError::Stale => {
            BidiError::no_such_node("action origin element not found")
        }
        ActionError::NoSuchElement => BidiError::no_such_element("action origin is not an element"),
        ActionError::MoveTargetOutOfBounds => {
            BidiError::move_target_out_of_bounds("move target is outside viewport")
        }
        ActionError::MalformedReply => BidiError::unknown_error("actions returned malformed state"),
        ActionError::Script(err) => match resolve_context(state, ctx).await {
            Ok(_) => BidiError::invalid_argument(err.to_string()),
            Err(err) => err,
        },
    }
}

// https://w3c.github.io/webdriver-bidi/#command-input-releaseActions
pub(crate) async fn release_actions(state: &Arc<BidiState>, params: &Value) -> BidiResult {
    let map = require_object(params, "params")?;
    let ctx = require_str(map, "context")?;
    let (tab, frame) = resolve_context(state, ctx).await?;
    let (states, queue) = input_runtime(state).await;
    let target = actions::Target {
        tab: &tab,
        frame,
        context: None,
        runtime: "",
        timeout: Some(RELEASE_TIMEOUT),
    };
    drop(actions::release(&target, &states, &queue).await);
    Ok(json!({}))
}

// https://w3c.github.io/webdriver-bidi/#command-input-setFiles
pub(crate) async fn set_files(state: &Arc<BidiState>, params: &Value) -> BidiResult {
    let map = require_object(params, "params")?;
    let ctx = require_str(map, "context")?;
    let element = map
        .get("element")
        .ok_or_else(|| BidiError::invalid_argument("element is required"))?;
    let el_obj = require_object(element, "element")?;
    let shared_id = require_str(el_obj, "sharedId")?;
    let Some(files) = map.get("files").and_then(Value::as_array) else {
        return Err(BidiError::invalid_argument("files must be an array"));
    };
    let mut paths = Vec::with_capacity(files.len());
    for f in files {
        let Some(raw) = f.as_str() else {
            return Err(BidiError::invalid_argument(
                "files must be an array of strings",
            ));
        };
        paths.push(raw.to_owned());
    }
    let (tab, frame) = resolve_context(state, ctx).await?;
    let uploads = state.sessions.lock().await.uploads();
    let uploaded = uploads
        .read(paths)
        .await
        .map_err(|msg| BidiError::new("unable to set file input", msg))?;
    let uploaded_json =
        serde_json::to_string(&Value::Array(uploaded)).unwrap_or_else(|_| "[]".to_owned());
    let runtime = runtime_js();
    let script = format!(
        "(() => {{ {runtime}\n\
         const el = __tbBidi.nodeForSharedId({}, {});\n\
         if (!el) return 'no_such_node';\n\
         if (el.nodeType !== 1) return 'no_such_element';\n\
         if (!el.tagName || el.tagName.toUpperCase() !== 'INPUT' || el.type !== 'file') return 'unable';\n\
         if (el.disabled) return 'unable';\n\
         const files = {uploaded_json};\n\
         if (files.length > 1 && !el.multiple) return 'unable';\n\
         return host.__tbWebDriverUpload(el, files, false, false) === 'ok' ? 'ok' : 'unable';\n\
         }})()",
        json!(shared_id),
        json!(format_context_id(tab.id(), frame)),
    );
    match tab
        .execute_script(browser::ExecuteScriptOptions {
            frame,
            source: browser::ScriptSource::BrowserStrict(&script),
            timeout: Some(Duration::from_secs(10)),
        })
        .await
    {
        Ok(RemoteValue::String(s)) if s == "ok" => Ok(json!({})),
        Ok(RemoteValue::String(s)) if s == "no_such_node" => {
            Err(BidiError::no_such_node("element not found"))
        }
        Ok(RemoteValue::String(s)) if s == "no_such_element" => {
            Err(BidiError::no_such_element("node is not an element"))
        }
        Ok(_) => Err(BidiError::new(
            "unable to set file input",
            "element is not a settable file input",
        )),
        Err(err) => Err(BidiError::unknown_error(err.to_string())),
    }
}

pub(crate) struct FileDialog {
    pub(crate) tab_id: browser::TabId,
    pub(crate) frame: browser::FrameId,
    pub(crate) picker: u64,
    pub(crate) multiple: bool,
}

// https://w3c.github.io/webdriver-bidi/#webdriver-bidi-file-dialog-opened
pub(crate) async fn emit_file_dialog_opened(
    state: &Arc<BidiState>,
    tab: &browser::TabHandle,
    dialog: FileDialog,
) {
    const METHOD: &str = "input.fileDialogOpened";
    let user_context = tab.user_context().clone();
    if !state
        .subscriptions
        .lock()
        .await
        .matches(METHOD, Some(dialog.tab_id), Some(&user_context))
    {
        return;
    }
    let context = format_context_id(dialog.tab_id, dialog.frame);
    // https://w3c.github.io/webdriver-bidi/#get-shared-id-for-a-node
    let runtime = runtime_js();
    let script = format!(
        "(() => {{ {runtime}\n\
         const el = host.__tbFilePickerElement({});\n\
         return el ? __tbBidi.sharedIdFor(el, {}) : null;\n\
         }})()",
        dialog.picker,
        json!(context),
    );
    let shared_id = tab
        .execute_script(browser::ExecuteScriptOptions {
            frame: dialog.frame,
            source: browser::ScriptSource::BrowserStrict(&script),
            timeout: Some(Duration::from_secs(10)),
        })
        .await
        .ok()
        .and_then(into_shared_id);
    let mut params = json!({
        "context": context,
        "userContext": user_context.as_str(),
        "multiple": dialog.multiple,
    });
    if let Some(id) = shared_id {
        params["element"] = json!({ "sharedId": id });
    }
    state
        .emit_with_context(METHOD, Some(dialog.tab_id), Some(&user_context), params)
        .await;
}

fn into_shared_id(value: RemoteValue) -> Option<String> {
    match value {
        RemoteValue::String(id) => Some(id),
        RemoteValue::Undefined
        | RemoteValue::Null
        | RemoteValue::Bool(_)
        | RemoteValue::Number(_)
        | RemoteValue::List(_)
        | RemoteValue::Map(_)
        | RemoteValue::Node(_) => None,
    }
}
