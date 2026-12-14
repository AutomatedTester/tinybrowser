// https://httpwg.org/specs/rfc6266.html#header.field.definition
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContentDisposition {
    pub attachment: bool,
    pub filename: Option<String>,
}

impl ContentDisposition {
    // https://httpwg.org/specs/rfc6266.html#header.field.definition
    #[must_use]
    pub fn from_headers(headers: &[(String, String)]) -> Option<Self> {
        headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("content-disposition"))
            .map(|(_, value)| Self::parse(value))
    }

    // https://httpwg.org/specs/rfc6266.html#disposition.type
    #[must_use]
    pub fn parse(value: &str) -> Self {
        let mut parts = value.split(';');
        let attachment = parts
            .next()
            .is_some_and(|kind| kind.trim().eq_ignore_ascii_case("attachment"));
        let mut plain = None;
        let mut extended = None;
        for param in parts {
            let Some((name, raw)) = param.split_once('=') else {
                continue;
            };
            let name = name.trim();
            let raw = unquote(raw.trim());
            if name.eq_ignore_ascii_case("filename*") {
                if extended.is_none()
                    && let Some(decoded) = extended_value(&raw)
                {
                    extended = Some(decoded);
                }
            } else if name.eq_ignore_ascii_case("filename") && plain.is_none() && !raw.is_empty() {
                plain = Some(raw);
            }
        }
        Self {
            attachment,
            filename: extended.or(plain),
        }
    }
}

// https://httpwg.org/specs/rfc9110.html#quoted.strings
fn unquote(raw: &str) -> String {
    raw.strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .map_or_else(|| raw.to_owned(), |quoted| quoted.replace("\\\"", "\""))
}

// https://www.rfc-editor.org/rfc/rfc8187.html#section-3.2.1
fn extended_value(raw: &str) -> Option<String> {
    let mut parts = raw.splitn(3, '\'');
    let charset = parts.next()?;
    let _language = parts.next()?;
    let encoded = parts.next()?;
    if charset.is_empty() {
        return None;
    }
    let decoded = percent_encoding::percent_decode_str(encoded)
        .decode_utf8()
        .ok()?;
    (!decoded.is_empty()).then(|| decoded.into_owned())
}

#[cfg(test)]
mod tests {
    use super::ContentDisposition;

    // https://httpwg.org/specs/rfc6266.html#disposition.type
    #[test]
    fn attachment_type_is_case_insensitive() {
        assert!(ContentDisposition::parse("Attachment").attachment);
        assert!(ContentDisposition::parse("attachment; filename=a.txt").attachment);
        assert!(!ContentDisposition::parse("inline; filename=a.txt").attachment);
        assert_eq!(ContentDisposition::from_headers(&[]), None);
    }

    // https://httpwg.org/specs/rfc6266.html#disposition.parameter.filename
    #[test]
    fn extended_filename_wins_over_plain_filename() {
        let parsed = ContentDisposition::parse(
            "attachment; filename=\"plain.txt\"; filename*=UTF-8''%E2%82%AC.txt",
        );
        assert_eq!(parsed.filename.as_deref(), Some("€.txt"));
        let quoted = ContentDisposition::parse("attachment; filename=\"quoted name.txt\"");
        assert_eq!(quoted.filename.as_deref(), Some("quoted name.txt"));
        let token = ContentDisposition::parse("attachment; filename=a.txt");
        assert_eq!(token.filename.as_deref(), Some("a.txt"));
    }

    // https://www.rfc-editor.org/rfc/rfc8187.html#section-3.2.1
    #[test]
    fn a_language_tag_does_not_hide_the_extended_filename() {
        let tagged = ContentDisposition::parse("attachment; filename*=UTF-8'en'name.txt");
        assert_eq!(tagged.filename.as_deref(), Some("name.txt"));
        let untagged = ContentDisposition::parse("attachment; filename*=UTF-8''name.txt");
        assert_eq!(untagged.filename.as_deref(), Some("name.txt"));
        let quoted = ContentDisposition::parse("attachment; filename*=\"UTF-8'en'name.txt\"");
        assert_eq!(quoted.filename.as_deref(), Some("name.txt"));
        let no_charset = ContentDisposition::parse("attachment; filename*='en'name.txt");
        assert_eq!(no_charset.filename, None);
    }
}
