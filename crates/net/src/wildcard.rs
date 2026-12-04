// https://w3c.github.io/webdriver-bidi/#type-network-UrlPattern

#[must_use]
pub fn wildcard_matches(pattern: &str, text: &str) -> bool {
    if pattern == "*" {
        return true;
    }
    if pattern.is_empty() {
        return text.is_empty();
    }
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star_p, mut star_t) = (None, 0usize);
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star_p = Some(pi);
            star_t = ti;
            pi += 1;
        } else if let Some(sp) = star_p {
            pi = sp + 1;
            star_t += 1;
            ti = star_t;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

#[cfg(test)]
mod tests {
    use super::wildcard_matches;

    #[test]
    fn a_bare_star_matches_every_text() {
        assert!(wildcard_matches("*", ""));
        assert!(wildcard_matches("*", "https://example.test/page"));
    }

    #[test]
    fn an_empty_pattern_matches_only_empty_text() {
        assert!(wildcard_matches("", ""));
        assert!(!wildcard_matches("", "a"));
    }

    #[test]
    fn a_literal_pattern_matches_exactly() {
        assert!(wildcard_matches(
            "https://example.test/a",
            "https://example.test/a"
        ));
        assert!(!wildcard_matches(
            "https://example.test/a",
            "https://example.test/b"
        ));
    }

    #[test]
    fn a_question_mark_matches_one_character() {
        assert!(wildcard_matches("a?c", "abc"));
        assert!(!wildcard_matches("a?c", "ac"));
        assert!(!wildcard_matches("a?c", "abbc"));
    }

    #[test]
    fn a_star_spans_across_later_literals() {
        assert!(wildcard_matches("https://*.test/*", "https://a.test/page"));
        assert!(wildcard_matches("*a*b", "xaybzb"));
        assert!(!wildcard_matches("*a*b", "xaybz"));
    }

    #[test]
    fn a_star_only_matches_a_contiguous_text() {
        assert!(!wildcard_matches("https://*.test/*", "http://a.test/page"));
        assert!(wildcard_matches("*/page", "https://example.test/page"));
        assert!(!wildcard_matches("*/page", "https://example.test/page?x=1"));
    }
}
