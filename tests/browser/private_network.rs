use serde_json::json;

use crate::fixture::{
    Fixture, PIXEL, TestServer, attach, evaluate, ok, open_page, poll_until, server,
};

// https://wicg.github.io/private-network-access/#integration-with-fetch
#[test]
fn a_local_document_loads_its_subresources_during_the_initial_mount() {
    let page = r#"<!doctype html><body>
<img id="img" src="/pixel.png">
<script src="/probe.js"></script>
"#;
    let (listener, origin) = server();
    TestServer::serve_on(
        listener,
        vec![
            ("/", ok("text/html", page.as_bytes())),
            ("/pixel.png", ok("image/png", PIXEL)),
            (
                "/probe.js",
                ok("text/javascript", b"window.__script = true;"),
            ),
        ],
    );
    let (_fixture, mut client, session) = open_page(
        "tinybrowser-pna-initial-mount",
        &format!("http://{origin}/"),
    );
    let loaded = poll_until("the script and image", || {
        let state = evaluate(
            &mut client,
            &session,
            "String(window.__script) + ':' + document.getElementById('img').naturalWidth",
        );
        (state == json!("true:1")).then_some(state)
    });
    assert_eq!(loaded, json!("true:1"));
}

// https://wicg.github.io/private-network-access/#integration-with-fetch
#[test]
fn a_renderer_committed_navigation_commits_the_new_documents_space() {
    let second = TestServer::start(
        vec![
            (
                "/second",
                ok(
                    "text/html",
                    b"<!doctype html><script>fetch('/report?ok=1');</script>",
                ),
            ),
            ("/report", ok("text/plain", b"ok")),
        ],
        None,
    );
    let second_url = format!("http://localhost:{}/second", second.address().port());
    let page = format!("<!doctype html><script>location.href = {second_url:?};</script>");
    let (listener, origin) = server();
    TestServer::serve_on(listener, vec![("/", ok("text/html", page.as_bytes()))]);
    let (_fixture, _client, _session) = open_page(
        "tinybrowser-pna-renderer-navigation",
        &format!("http://localhost:{}/", origin.port()),
    );
    second.wait("/second");
    second.wait("/report?ok=1");
}

// https://wicg.github.io/private-network-access/#integration-with-html
#[test]
fn an_embedder_document_in_a_fresh_tab_reaches_the_local_network() {
    let frame = TestServer::start(
        vec![("/", ok("text/html", b"<!doctype html><title>frame</title>"))],
        None,
    );
    let html = format!(
        r#"<!doctype html><body><iframe src="http://{}/"></iframe>"#,
        frame.address()
    );
    let mut fixture = Fixture::new("tinybrowser-pna-embedder-document");
    fixture.spawn_daemon();
    fixture.wait_json();
    let mut client = fixture.connect();
    let created = client
        .call("Target.createTarget", &json!({"url": "about:blank"}), None)
        .expect("create");
    let target_id = created["targetId"].as_str().expect("id").to_owned();
    let session = attach(&mut client, &target_id);
    client
        .call(
            "Page.setDocumentContent",
            &json!({"frameId": "main", "html": html}),
            Some(&session),
        )
        .expect("set content");
    evaluate(&mut client, &session, "1");
    let request = frame.wait("/");
    assert!(
        request.starts_with("GET / HTTP/1.1"),
        "the iframe reached the local server: {request}"
    );
}
