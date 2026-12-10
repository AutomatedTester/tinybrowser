// https://w3c.github.io/webdriver-bidi/#module-log

use std::sync::Arc;
use std::time::Duration;

use browser::{ConsoleLevel, FrameId, RemoteValue, StackFrame, TabEvent, TabHandle, TabId};
use serde_json::{Value, json};
use tokio::sync::mpsc;

use crate::bidi::BidiState;
use crate::bidi::protocol::runtime_js;
use crate::session::format_context_id;

// https://w3c.github.io/webdriver-bidi/#module-log
pub(crate) enum LogJob {
    Console { event: TabEvent, timestamp: u64 },
    Exception { event: TabEvent, timestamp: u64 },
}

impl LogJob {
    pub(crate) fn console(event: TabEvent, timestamp: u64) -> Self {
        Self::Console { event, timestamp }
    }

    pub(crate) fn exception(event: TabEvent, timestamp: u64) -> Self {
        Self::Exception { event, timestamp }
    }
}

// https://w3c.github.io/webdriver-bidi/#module-log — entries share one per-tab queue so serialization cannot fill the 256-entry tab subscriber channel and log order stays stable.
pub(crate) async fn forward_log_entries(
    state: Arc<BidiState>,
    tab: TabHandle,
    mut jobs: mpsc::UnboundedReceiver<LogJob>,
) {
    while let Some(job) = jobs.recv().await {
        match job {
            LogJob::Console { event, timestamp } => {
                forward_console_call(&state, tab.id(), &tab, event, timestamp).await;
            }
            LogJob::Exception { event, timestamp } => {
                forward_reported_error(&state, tab.id(), &tab, event, timestamp).await;
            }
        }
    }
}

// https://w3c.github.io/webdriver-bidi/#console-steps
pub(crate) async fn forward_console_call(
    state: &Arc<BidiState>,
    tab_id: TabId,
    tab: &TabHandle,
    event: TabEvent,
    timestamp: u64,
) {
    let TabEvent::Console {
        frame,
        level,
        args,
        stack,
        world,
    } = event
    else {
        return;
    };
    let Some((level, method)) = level_and_method(level) else {
        return;
    };
    let context = format_context_id(tab_id, frame);
    let raw_args: Vec<Value> = serde_json::from_str(&args).unwrap_or_default();
    let args = serialize_args(tab, frame, world.as_deref(), &context, &raw_args).await;
    let realm = source_realm(state, tab_id, frame, world.as_deref()).await;
    let user_context = tab.user_context().clone();
    state
        .emit_or_buffer_log(
            tab_id,
            user_context.clone(),
            json!({
                "type": "console",
                "level": level,
                "source": {
                    "realm": realm,
                    "context": context,
                    "userContext": user_context.as_str(),
                },
                "text": console_text(&args),
                "timestamp": timestamp,
                "stackTrace": { "callFrames": stack },
                "method": method,
                "args": args,
            }),
        )
        .await;
}

// https://w3c.github.io/webdriver-bidi/#error-reporting-steps
pub(crate) async fn forward_reported_error(
    state: &Arc<BidiState>,
    tab_id: TabId,
    tab: &TabHandle,
    event: TabEvent,
    timestamp: u64,
) {
    let TabEvent::ExceptionThrown {
        frame,
        text,
        filename,
        line,
        column,
        stack,
    } = event
    else {
        return;
    };
    let context = format_context_id(tab_id, frame);
    let text = text.strip_prefix("Uncaught ").unwrap_or(&text);
    let mut frames = stack;
    if frames.is_empty() && !filename.is_empty() {
        frames.push(StackFrame {
            function_name: String::new(),
            url: filename,
            line_number: line.saturating_sub(1),
            column_number: column.saturating_sub(1),
        });
    }
    let realm = source_realm(state, tab_id, frame, None).await;
    let user_context = tab.user_context().clone();
    state
        .emit_or_buffer_log(
            tab_id,
            user_context.clone(),
            json!({
                "type": "javascript",
                "level": "error",
                "source": {
                    "realm": realm,
                    "context": context,
                    "userContext": user_context.as_str(),
                },
                "text": text,
                "timestamp": timestamp,
                "stackTrace": { "callFrames": frames },
            }),
        )
        .await;
}

// https://w3c.github.io/webdriver-bidi/#get-the-source
async fn source_realm(
    state: &Arc<BidiState>,
    tab_id: TabId,
    frame: FrameId,
    world: Option<&str>,
) -> String {
    let mut realms = state.realms.lock().await;
    match world {
        Some(name) => realms.sandbox(tab_id, frame, name).0,
        None => realms.window(tab_id, frame).0,
    }
}

// https://w3c.github.io/webdriver-bidi/#console-steps
pub(crate) fn level_and_method(level: ConsoleLevel) -> Option<(&'static str, &'static str)> {
    Some(match level {
        ConsoleLevel::Log => ("info", "log"),
        ConsoleLevel::Debug => ("debug", "debug"),
        ConsoleLevel::Info => ("info", "info"),
        ConsoleLevel::Warning => ("warn", "warn"),
        ConsoleLevel::Error => ("error", "error"),
        ConsoleLevel::Assert => ("error", "assert"),
        ConsoleLevel::Trace => ("debug", "trace"),
        ConsoleLevel::Dir => ("info", "dir"),
        ConsoleLevel::DirXml => ("info", "dirxml"),
        ConsoleLevel::Table => ("info", "table"),
        ConsoleLevel::StartGroup => ("info", "group"),
        ConsoleLevel::StartGroupCollapsed => ("info", "groupCollapsed"),
        ConsoleLevel::EndGroup => ("info", "groupEnd"),
        ConsoleLevel::Count => ("info", "count"),
        ConsoleLevel::TimeLog => ("info", "timeLog"),
        ConsoleLevel::TimeEnd => ("info", "timeEnd"),
        ConsoleLevel::Clear => return None,
    })
}

// https://w3c.github.io/webdriver-bidi/#serialize-as-a-remote-value
async fn serialize_args(
    tab: &TabHandle,
    frame: FrameId,
    world: Option<&str>,
    context: &str,
    raw_args: &[Value],
) -> Vec<Value> {
    let mut args: Vec<Value> = raw_args.iter().map(primitive_remote_value).collect();
    let handles: Vec<(usize, &str)> = raw_args
        .iter()
        .enumerate()
        .filter_map(|(index, arg)| Some((index, arg.get("objectId")?.as_str()?)))
        .collect();
    if handles.is_empty() {
        return args;
    }
    let ids: Vec<&str> = handles.iter().map(|(_, id)| *id).collect();
    let runtime = runtime_js();
    let script = format!(
        "(() => {{ {runtime}\n\
         const ids = {ids};\n\
         const contextId = {context};\n\
         return JSON.stringify(ids.map(id => {{\n\
           if (!host.__tb_handles || !(id in host.__tb_handles)) return null;\n\
           try {{ return __tbBidi.serialize(host.__tb_handles[id], null, 0, contextId, 'none'); }}\n\
           catch (_) {{ return null; }}\n\
         }}));\n\
         }})()",
        ids = json!(ids),
        context = json!(context),
    );
    let source = match world {
        Some(world) => browser::ScriptSource::Isolated {
            world,
            source: script.as_str(),
        },
        None => browser::ScriptSource::BrowserStrict(script.as_str()),
    };
    let serialized = tab
        .execute_script(browser::ExecuteScriptOptions {
            frame,
            source,
            timeout: Some(Duration::from_secs(5)),
        })
        .await;
    let Ok(RemoteValue::String(json_text)) = serialized else {
        return args;
    };
    let Ok(values) = serde_json::from_str::<Vec<Value>>(&json_text) else {
        return args;
    };
    for ((index, _), value) in handles.iter().zip(values) {
        if !value.is_null() {
            args[*index] = value;
        }
    }
    args
}

// https://w3c.github.io/webdriver-bidi/#serialize-primitive-protocol-value
fn primitive_remote_value(val: &Value) -> Value {
    let typ = val
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("undefined");
    let unserializable = val.get("unserializableValue").and_then(Value::as_str);
    match typ {
        "boolean" => {
            json!({"type": "boolean", "value": val.get("value").cloned().unwrap_or(json!(false))})
        }
        "number" => match unserializable {
            Some(text) => json!({"type": "number", "value": text}),
            None => {
                json!({"type": "number", "value": val.get("value").cloned().unwrap_or(json!(0))})
            }
        },
        "string" => {
            json!({"type": "string", "value": val.get("value").cloned().unwrap_or(json!(""))})
        }
        "bigint" => json!({
            "type": "bigint",
            "value": unserializable.unwrap_or("0").trim_end_matches('n'),
        }),
        "symbol" => json!({"type": "symbol"}),
        "function" => json!({"type": "function"}),
        "object" => match val.get("subtype").and_then(Value::as_str) {
            Some("null") => json!({"type": "null"}),
            Some("array") => json!({"type": "array"}),
            Some("node") => json!({"type": "node"}),
            _ => json!({"type": "object"}),
        },
        _ => json!({"type": "undefined"}),
    }
}

// https://w3c.github.io/webdriver-bidi/#console-steps
pub(crate) fn console_text(args: &[Value]) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut rest = args.iter();
    if let Some(first) = args.first()
        && let Some(format) = string_value(first)
        && has_format_specifier(format)
    {
        let _ = rest.next();
        parts.push(format_with(format, &mut rest));
    }
    parts.extend(rest.map(arg_text));
    parts.join(" ")
}

fn string_value(val: &Value) -> Option<&str> {
    if val.get("type").and_then(Value::as_str) == Some("string") {
        val.get("value").and_then(Value::as_str)
    } else {
        None
    }
}

// https://console.spec.whatwg.org/#formatting-specifiers
fn has_format_specifier(text: &str) -> bool {
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '%' && matches!(chars.peek(), Some('s' | 'd' | 'i' | 'f' | 'o' | 'O' | 'c')) {
            return true;
        }
    }
    false
}

// https://console.spec.whatwg.org/#formatter
fn format_with<'a>(format: &str, args: &mut impl Iterator<Item = &'a Value>) -> String {
    let mut out = String::new();
    let mut chars = format.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let Some(&spec) = chars.peek() else {
            out.push(c);
            continue;
        };
        if !matches!(spec, 's' | 'd' | 'i' | 'f' | 'o' | 'O' | 'c') {
            out.push(c);
            continue;
        }
        let Some(arg) = args.next() else {
            out.push(c);
            continue;
        };
        let _ = chars.next();
        match spec {
            'd' | 'i' => out.push_str(&number_text(arg, true)),
            'f' => out.push_str(&number_text(arg, false)),
            'c' => {}
            _ => out.push_str(&arg_text(arg)),
        }
    }
    out
}

fn number_text(arg: &Value, integer: bool) -> String {
    let typ = arg.get("type").and_then(Value::as_str);
    let value = arg.get("value");
    match (typ, value) {
        (Some("number"), Some(Value::Number(n))) => n.as_f64().map_or_else(
            || "NaN".to_owned(),
            |f| {
                if integer {
                    format!("{}", f.trunc())
                } else {
                    format!("{f}")
                }
            },
        ),
        (Some("number"), Some(Value::String(s))) if s == "-0" => "0".to_owned(),
        (Some("number"), Some(Value::String(s))) => s.clone(),
        (Some("bigint"), Some(Value::String(s))) if integer => s.clone(),
        _ => "NaN".to_owned(),
    }
}

// https://w3c.github.io/webdriver-bidi/#console-steps
fn arg_text(val: &Value) -> String {
    let typ = val
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("undefined");
    let value = val.get("value");
    match typ {
        "string" | "bigint" => value.and_then(Value::as_str).unwrap_or_default().to_owned(),
        "number" => match value {
            Some(Value::String(s)) if s == "-0" => "0".to_owned(),
            Some(Value::String(s)) => s.clone(),
            Some(Value::Number(n)) => n.to_string(),
            _ => String::new(),
        },
        "boolean" => value.map_or_else(String::new, ToString::to_string),
        "null" | "undefined" => typ.to_owned(),
        "array" => sized("Array", value),
        "object" => sized("Object", value),
        "set" => sized("Set", value),
        "map" => sized("Map", value),
        other => other.to_owned(),
    }
}

fn sized(name: &str, value: Option<&Value>) -> String {
    match value.and_then(Value::as_array) {
        Some(items) => format!("{name}({})", items.len()),
        None => name.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use browser::{ConsoleLevel, StackFrame};
    use serde_json::json;

    use super::{console_text, level_and_method, primitive_remote_value};

    // https://console.spec.whatwg.org/#method-attributes
    #[test]
    fn console_methods_match_the_console_spec() {
        assert_eq!(
            level_and_method(ConsoleLevel::TimeLog),
            Some(("info", "timeLog"))
        );
        assert_eq!(
            level_and_method(ConsoleLevel::DirXml),
            Some(("info", "dirxml"))
        );
        assert_eq!(
            level_and_method(ConsoleLevel::Warning),
            Some(("warn", "warn"))
        );
        assert_eq!(
            level_and_method(ConsoleLevel::TimeEnd),
            Some(("info", "timeEnd"))
        );
        assert_eq!(level_and_method(ConsoleLevel::Clear), None);
    }

    // https://w3c.github.io/webdriver-bidi/#type-script-StackFrame
    #[test]
    fn stack_frames_serialize_with_bidi_field_names() {
        let frames = vec![StackFrame {
            function_name: "foo".into(),
            url: "https://a.test/".into(),
            line_number: 4,
            column_number: 41,
        }];
        assert_eq!(
            json!({ "callFrames": frames }),
            json!({ "callFrames": [{
                "functionName": "foo",
                "url": "https://a.test/",
                "lineNumber": 4,
                "columnNumber": 41,
            }] })
        );
    }

    #[test]
    fn text_joins_primitives_and_summarises_objects() {
        let args = vec![
            json!({"type": "string", "value": "test2: 0.1 ms"}),
            json!({"type": "string", "value": "foo"}),
            json!({"type": "array", "value": [{"type": "number", "value": 1}]}),
            json!({"type": "number", "value": 42}),
            json!({"type": "number", "value": "-0"}),
            json!({"type": "undefined"}),
            json!({"type": "error"}),
        ];
        assert_eq!(
            console_text(&args),
            "test2: 0.1 ms foo Array(1) 42 0 undefined error"
        );
    }

    #[test]
    fn text_applies_format_specifiers() {
        let args = vec![
            json!({"type": "string", "value": "%s is %d years and %f%c!"}),
            json!({"type": "string", "value": "Bob"}),
            json!({"type": "number", "value": 42.7}),
            json!({"type": "number", "value": 1.5}),
            json!({"type": "string", "value": "color: red"}),
            json!({"type": "object", "value": [["a", {"type": "number", "value": 1}]]}),
        ];
        assert_eq!(console_text(&args), "Bob is 42 years and 1.5! Object(1)");
        let unused = vec![json!({"type": "string", "value": "100%s done"})];
        assert_eq!(console_text(&unused), "100%s done");
    }

    #[test]
    fn primitives_keep_unserializable_numbers() {
        assert_eq!(
            primitive_remote_value(&json!({"type": "number", "unserializableValue": "-0"})),
            json!({"type": "number", "value": "-0"})
        );
        assert_eq!(
            primitive_remote_value(&json!({"type": "object", "subtype": "null", "value": null})),
            json!({"type": "null"})
        );
    }
}
