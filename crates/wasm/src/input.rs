// https://w3c.github.io/webdriver/#perform-actions
// https://w3c.github.io/webdriver/#element-send-keys

use base64::Engine as _;
use serde_json::{Value, json};

use crate::bindings::exports::tinybrowser::browser::engine::{
    InputEvent, KeyEvent, PointerEvent, UploadFile, WheelEvent,
};

// https://w3c.github.io/webdriver/#element-send-keys — UA-defined cap on one upload batch.
pub(crate) const MAX_UPLOAD_BYTES: usize = 64 * 1024 * 1024;

const MODIFIERS_KEY: &str = "modifiers";

pub(crate) fn action_script(event: &InputEvent) -> Result<String, String> {
    let source = match event {
        InputEvent::PointerMove(pointer) => {
            pointer_source("mouse", "mouse", &[pointer_move(pointer)?])
        }
        InputEvent::PointerDown(pointer) => pointer_source(
            "mouse",
            "mouse",
            &[
                pointer_move(pointer)?,
                pointer_button(pointer, "pointerDown"),
            ],
        ),
        InputEvent::PointerUp(pointer) => pointer_source(
            "mouse",
            "mouse",
            &[pointer_move(pointer)?, pointer_button(pointer, "pointerUp")],
        ),
        InputEvent::DoubleClick(pointer) => pointer_source(
            "mouse",
            "mouse",
            &[
                pointer_move(pointer)?,
                pointer_button(pointer, "pointerDown"),
                pointer_button(pointer, "pointerUp"),
                pointer_click_count(pointer, "pointerDown", 2),
                pointer_click_count(pointer, "pointerUp", 2),
            ],
        ),
        InputEvent::TouchStart(pointer) => touch_source(&[
            pointer_move(pointer)?,
            pointer_button(pointer, "pointerDown"),
        ]),
        InputEvent::TouchMove(pointer) => touch_source(&[pointer_move(pointer)?]),
        InputEvent::TouchEnd(pointer) => {
            touch_source(&[pointer_move(pointer)?, pointer_button(pointer, "pointerUp")])
        }
        InputEvent::TouchCancel(pointer) => {
            touch_source(&[pointer_move(pointer)?, pointer_cancel(pointer)])
        }
        InputEvent::Wheel(wheel) => wheel_source(wheel)?,
        InputEvent::KeyDown(key) => key_source("keyDown", key),
        InputEvent::KeyUp(key) => key_source("keyUp", key),
        InputEvent::InsertText(text) => json!([{
            "type": "key",
            "id": "keyboard",
            "actions": [{"type": "insertText", "value": text}],
        }]),
    };
    Ok(format!(
        "(function(){{return host.__tbWebDriverActions({source});}})()"
    ))
}

fn pointer_source(pointer_type: &str, id: &str, actions: &[Value]) -> Value {
    json!([{
        "type": "pointer",
        "id": id,
        "parameters": {"pointerType": pointer_type},
        "actions": actions,
    }])
}

fn touch_source(actions: &[Value]) -> Value {
    pointer_source("touch", "touch", actions)
}

fn pointer_move(pointer: &PointerEvent) -> Result<Value, String> {
    let x = finite(pointer.x, "x")?;
    let y = finite(pointer.y, "y")?;
    Ok(json!({
        "type": "pointerMove",
        "origin": "viewport",
        "x": x,
        "y": y,
        MODIFIERS_KEY: pointer.modifiers,
    }))
}

fn pointer_button(pointer: &PointerEvent, action: &str) -> Value {
    json!({
        "type": action,
        "button": pointer.button,
        MODIFIERS_KEY: pointer.modifiers,
    })
}

fn pointer_click_count(pointer: &PointerEvent, action: &str, count: u8) -> Value {
    json!({
        "type": action,
        "button": pointer.button,
        "clickCount": count,
        MODIFIERS_KEY: pointer.modifiers,
    })
}

fn pointer_cancel(pointer: &PointerEvent) -> Value {
    json!({"type": "pointerCancel", MODIFIERS_KEY: pointer.modifiers})
}

fn wheel_source(wheel: &WheelEvent) -> Result<Value, String> {
    let x = finite(wheel.x, "x")?;
    let y = finite(wheel.y, "y")?;
    let delta_x = finite(wheel.delta_x, "delta-x")?;
    let delta_y = finite(wheel.delta_y, "delta-y")?;
    Ok(json!([{
        "type": "wheel",
        "id": "wheel",
        "actions": [{
            "type": "scroll",
            "x": x,
            "y": y,
            "deltaX": delta_x,
            "deltaY": delta_y,
            MODIFIERS_KEY: wheel.modifiers,
        }],
    }]))
}

fn key_source(action: &str, key: &KeyEvent) -> Value {
    json!([{
        "type": "key",
        "id": "keyboard",
        "actions": [{
            "type": action,
            "value": key.key,
            MODIFIERS_KEY: key.modifiers,
        }],
    }])
}

pub(crate) fn upload_script(
    selector: &str,
    files: &[UploadFile],
    append: bool,
) -> Result<String, String> {
    let mut total = 0usize;
    for file in files {
        total = total
            .checked_add(file.data.len())
            .ok_or_else(|| "upload exceeds the byte limit".to_owned())?;
    }
    if total > MAX_UPLOAD_BYTES {
        return Err(format!(
            "upload of {total} bytes exceeds the {MAX_UPLOAD_BYTES} byte limit"
        ));
    }
    let encoded: Vec<Value> = files
        .iter()
        .map(|file| {
            json!({
                "name": file.name,
                "data": base64::engine::general_purpose::STANDARD.encode(&file.data),
                "type": file.mime_type,
                "lastModified": file.last_modified,
            })
        })
        .collect();
    let files = Value::Array(encoded).to_string();
    let selector = Value::String(selector.to_owned()).to_string();
    Ok(format!(
        "(function(){{const element = document.querySelector({selector});if (element === null) return 'missing';return host.__tbWebDriverUpload(element, {files}, {append}, true);}})()"
    ))
}

fn finite(value: f64, name: &str) -> Result<f64, String> {
    value
        .is_finite()
        .then_some(value)
        .ok_or_else(|| format!("non-finite {name}"))
}
