// https://w3c.github.io/webdriver-bidi/#type-script-StackTrace

use serde_json::{Value, json};

use crate::js::world::World;

// https://w3c.github.io/webdriver-bidi/#type-script-StackFrame
#[derive(Debug, PartialEq, Eq)]
pub(super) struct RawFrame<'a> {
    pub(super) function: &'a str,
    pub(super) file: &'a str,
    pub(super) line: u32,
    pub(super) column: u32,
}

// https://w3c.github.io/webdriver-bidi/#type-script-StackFrame
pub(super) fn parse_frame(line: &str) -> Option<RawFrame<'_>> {
    let rest = line.trim().strip_prefix("at ")?;
    let (function, location) = match rest.strip_suffix(')') {
        Some(inner) => {
            let open = inner.find(" (")?;
            (&inner[..open], &inner[open + 2..])
        }
        None => ("", rest),
    };
    let mut parts = location.rsplitn(3, ':');
    let column = parts.next()?.parse().ok()?;
    let line = parts.next()?.parse().ok()?;
    let file = parts.next()?;
    let function = match function {
        "<anonymous>" | "<eval>" => "",
        other => other,
    };
    Some(RawFrame {
        function,
        file,
        line,
        column,
    })
}

// https://w3c.github.io/webdriver-bidi/#type-script-StackFrame
pub(super) fn call_frames(stack: &str, base_line_of: impl Fn(&str) -> Option<u32>) -> Vec<Value> {
    let mut frames = Vec::new();
    for line in stack.lines() {
        let Some(frame) = parse_frame(line) else {
            continue;
        };
        if frame.file == crate::js::bridge::ENGINE_FILENAME {
            continue;
        }
        let (url, base_line) = match frame.file.rfind("#inline-script-") {
            Some(index) => (&frame.file[..index], base_line_of(frame.file).unwrap_or(0)),
            None => (frame.file, base_line_of(frame.file).unwrap_or(0)),
        };
        if url::Url::parse(url).is_err() {
            continue;
        }
        let line_number = if base_line == 0 {
            frame.line.saturating_sub(1)
        } else {
            (base_line + frame.line).saturating_sub(2)
        };
        frames.push(json!({
            "functionName": frame.function,
            "url": url,
            "lineNumber": line_number,
            "columnNumber": frame.column.saturating_sub(1),
        }));
    }
    frames
}

// https://html.spec.whatwg.org/multipage/webappapis.html#script-fetch-options
pub(crate) fn inline_script_name(
    world: &World,
    document_url: &str,
    element: crate::dom::tree::NodeId,
    base_line: u32,
) -> String {
    let name = format!("{document_url}#inline-script-{element:?}");
    world
        .doc_mut()
        .state
        .inline_script_lines
        .insert(name.clone(), base_line);
    name
}

pub(super) fn call_frames_json(world: &World, stack: &str) -> String {
    let frames = {
        let doc = world.doc();
        call_frames(stack, |file| {
            if let Some(line) = doc.state.inline_script_lines.get(file) {
                return Some(*line);
            }
            let module = url::Url::parse(file)
                .ok()
                .and_then(|url| doc.state.module_map.get(&url))?;
            module.inline.then_some(module.base_line)
        })
    };
    Value::Array(frames).to_string()
}

#[cfg(test)]
mod tests {
    use super::{RawFrame, call_frames, parse_frame};
    use serde_json::json;

    #[test]
    fn parses_named_and_anonymous_frames() {
        assert_eq!(
            parse_frame("    at foo (https://a.test/x.js#inline-script-NodeId(1.2):2:51)"),
            Some(RawFrame {
                function: "foo",
                file: "https://a.test/x.js#inline-script-NodeId(1.2)",
                line: 2,
                column: 51,
            })
        );
        assert_eq!(
            parse_frame("    at <eval> (https://a.test/x.js:4:17)").map(|f| f.function),
            Some("")
        );
        assert_eq!(
            parse_frame("    at https://a.test/x.js:4:17").map(|f| f.line),
            Some(4)
        );
        assert_eq!(parse_frame("    at <anonymous> (native)"), None);
    }

    #[test]
    fn maps_inline_positions_to_the_document() {
        let stack = "    at log (tinybrowser-shim:10:3)\n\
                     \x20   at foo (https://a.test/#inline-script-NodeId(1.2):2:51)\n\
                     \x20   at <eval> (https://a.test/#inline-script-NodeId(1.2):4:17)\n\
                     \x20   at q (eval_script:1:26)\n\
                     \x20   at <anonymous> (native)\n\
                     \x20   at ext (https://a.test/ext.js:7:2)\n";
        let frames = call_frames(stack, |file| file.contains("inline").then_some(3));
        assert_eq!(
            frames,
            vec![
                json!({"functionName": "foo", "url": "https://a.test/", "lineNumber": 3, "columnNumber": 50}),
                json!({"functionName": "", "url": "https://a.test/", "lineNumber": 5, "columnNumber": 16}),
                json!({"functionName": "ext", "url": "https://a.test/ext.js", "lineNumber": 6, "columnNumber": 1}),
            ]
        );
    }
}
