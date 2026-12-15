// https://html.spec.whatwg.org/multipage/nav-history-apis.html#concept-window-open-features-tokenize

use crate::protocol::OpenerPolicy;

// https://html.spec.whatwg.org/multipage/nav-history-apis.html#dfn-feature-separator
fn is_separator(byte: u8) -> bool {
    byte.is_ascii_whitespace() || byte == b'=' || byte == b','
}

// https://html.spec.whatwg.org/multipage/nav-history-apis.html#parse-a-boolean-feature
fn parse_boolean(value: &str) -> bool {
    if value.is_empty() || value.eq_ignore_ascii_case("yes") || value.eq_ignore_ascii_case("true") {
        return true;
    }
    let digits = value.trim_start_matches(|character: char| character.is_ascii_whitespace());
    let digits = digits.strip_prefix(['+', '-']).unwrap_or(digits);
    digits
        .bytes()
        .take_while(u8::is_ascii_digit)
        .any(|digit| digit != b'0')
}

// https://html.spec.whatwg.org/multipage/nav-history-apis.html#tokenize-the-features-argument
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct WindowFeatures {
    noopener: bool,
    noreferrer: bool,
}

impl WindowFeatures {
    // https://html.spec.whatwg.org/multipage/nav-history-apis.html#tokenize-the-features-argument
    pub(crate) fn parse(features: &str) -> Self {
        let mut parsed = Self::default();
        let bytes = features.as_bytes();
        let mut position = 0;
        while position < bytes.len() {
            while position < bytes.len() && is_separator(bytes[position]) {
                position += 1;
            }
            let name_start = position;
            while position < bytes.len() && !is_separator(bytes[position]) {
                position += 1;
            }
            let name = &features[name_start..position];
            while position < bytes.len() && bytes[position] != b'=' {
                if bytes[position] == b',' || !is_separator(bytes[position]) {
                    break;
                }
                position += 1;
            }
            let mut value = "";
            if position < bytes.len() && is_separator(bytes[position]) {
                while position < bytes.len() && is_separator(bytes[position]) {
                    if bytes[position] == b',' {
                        break;
                    }
                    position += 1;
                }
                let value_start = position;
                while position < bytes.len() && !is_separator(bytes[position]) {
                    position += 1;
                }
                value = &features[value_start..position];
            }
            if name.is_empty() {
                continue;
            }
            if name.eq_ignore_ascii_case("noopener") {
                parsed.noopener = parse_boolean(value);
            } else if name.eq_ignore_ascii_case("noreferrer") {
                parsed.noreferrer = parse_boolean(value);
            }
        }
        parsed
    }

    // https://html.spec.whatwg.org/multipage/nav-history-apis.html#get-noopener-for-window-open
    pub(crate) fn opener_policy(
        self,
        blob_origin: Option<&url::Origin>,
        top_level_origin: &url::Origin,
    ) -> OpenerPolicy {
        let blob_severs =
            blob_origin.is_some_and(|origin| !net::origins_same_site(origin, top_level_origin));
        if self.noreferrer {
            OpenerPolicy::NoReferrer
        } else if blob_severs || self.noopener {
            OpenerPolicy::NoOpener
        } else {
            OpenerPolicy::Keep
        }
    }
}
