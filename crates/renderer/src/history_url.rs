use url::Url;

// https://html.spec.whatwg.org/multipage/nav-history-apis.html#can-have-its-url-rewritten — Chromium registers chrome-extension as a standard scheme, so CanChangeToUrlForHistoryApi lets an extension page rewrite its path and query.
#[must_use]
pub fn can_have_url_rewritten(document_url: &Url, target: &Url) -> bool {
    if document_url.scheme() != target.scheme()
        || document_url.username() != target.username()
        || document_url.password() != target.password()
        || document_url.host() != target.host()
        || document_url.port() != target.port()
    {
        return false;
    }
    if matches!(target.scheme(), "http" | "https") {
        return true;
    }
    if target.scheme() == web_origin::EXTENSION_SCHEME {
        return true;
    }
    if target.scheme() == "file" {
        return document_url.path() == target.path();
    }
    document_url.path() == target.path() && document_url.query() == target.query()
}

#[cfg(test)]
mod tests {
    use super::can_have_url_rewritten;
    use url::Url;

    fn url(spec: &str) -> Url {
        Url::parse(spec).expect("url")
    }

    #[test]
    fn rewrite_table_matches_the_spec_examples() {
        let cases = [
            (
                "https://example.com/home",
                "https://example.com/home#about",
                true,
            ),
            (
                "https://example.com/home",
                "https://example.com/home?page=shop",
                true,
            ),
            ("https://example.com/home", "https://example.com/shop", true),
            (
                "https://example.com/home",
                "https://user:pass@example.com/home",
                false,
            ),
            ("https://example.com/home", "http://example.com/home", false),
            (
                "https://example.com/home",
                "https://example.com:8443/home",
                false,
            ),
            (
                "https://example.com:8443/a",
                "https://example.com:8443/b",
                true,
            ),
            (
                "https://user:a@example.com/",
                "https://user:b@example.com/",
                false,
            ),
            (
                "https://user@example.com/",
                "https://user@example.com/x",
                true,
            ),
            ("file:///path/to/x", "file:///path/to/x#hash", true),
            ("file:///path/to/x", "file:///path/to/x?search", true),
            ("file:///path/to/x", "file:///path/to/y", false),
            ("about:blank", "about:blank#hash", true),
            ("about:blank", "about:blank?search", false),
            ("about:blank", "about:srcdoc", false),
            ("data:text/html,foo", "data:text/html,foo#hash", true),
            ("data:text/html,foo", "data:text/html,foo?search", false),
            ("data:text/html,foo", "data:text/html,bar", false),
            ("data:text/html,foo", "data:bar", false),
        ];
        for (document, target, expected) in cases {
            assert_eq!(
                can_have_url_rewritten(&url(document), &url(target)),
                expected,
                "{document} -> {target}"
            );
        }
    }

    #[test]
    fn a_blank_document_with_an_inherited_origin_takes_a_fragment() {
        let blank = url("about:blank");
        assert!(can_have_url_rewritten(&blank, &url("about:blank#a")));
        assert!(!can_have_url_rewritten(
            &blank,
            &url("https://example.com/")
        ));
        let srcdoc = url("about:srcdoc");
        assert!(can_have_url_rewritten(&srcdoc, &url("about:srcdoc#a")));
    }

    #[test]
    fn blob_urls_take_only_a_fragment() {
        let blob = url("blob:https://example.com/1d0e");
        assert!(can_have_url_rewritten(
            &blob,
            &url("blob:https://example.com/1d0e#a")
        ));
        assert!(!can_have_url_rewritten(
            &blob,
            &url("blob:https://example.com/2f1a")
        ));
        assert!(!can_have_url_rewritten(&url("https://example.com/"), &blob));
    }

    // https://html.spec.whatwg.org/multipage/nav-history-apis.html#can-have-its-url-rewritten — an extension page is a standard-scheme document in Chromium, so its path and query are rewritable.
    #[test]
    fn an_extension_document_rewrites_its_path_and_query() {
        let page = url("chrome-extension://abcdefghijklmnopabcdefghijklmnop/page.html");
        assert!(can_have_url_rewritten(
            &page,
            &url("chrome-extension://abcdefghijklmnopabcdefghijklmnop/dashboard.html")
        ));
        assert!(can_have_url_rewritten(
            &page,
            &url("chrome-extension://abcdefghijklmnopabcdefghijklmnop/dashboard.html?tab=one")
        ));
        assert!(can_have_url_rewritten(
            &page,
            &url("chrome-extension://abcdefghijklmnopabcdefghijklmnop/page.html#section")
        ));
        assert!(!can_have_url_rewritten(
            &page,
            &url("chrome-extension://ponmlkjihgfedcbaponmlkjihgfedcba/dashboard.html")
        ));
        assert!(!can_have_url_rewritten(
            &page,
            &url("https://example.com/dashboard.html")
        ));
    }
}
