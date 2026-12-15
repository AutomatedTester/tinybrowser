use std::net::TcpListener;
use std::time::Duration;

use serde_json::json;

use crate::fixture::{
    Fixture, TestServer, attach, evaluate, ok, poll_until, wait_for_load, web_store_reachable,
};

const DARK_READER: &str = "eimadpbcbfnmbkopoojfekhnkhdbieeh";

// https://chromewebstore.google.com/detail/dark-reader/eimadpbcbfnmbkopoojfekhnkhdbieeh — installed from the Web Store, so the test records the release it was written against instead of pinning the store.
const DARK_READER_VERSION: &str = "4.9.135";

struct Run {
    client: cdp::Client,
    session: String,
    tab: String,
    _server: TestServer,
}

// https://developer.chrome.com/docs/extensions/develop/concepts/content-scripts — Dark Reader injects its theme from content scripts and its action popup toggles the theme for the current site, so a light page loses its colours while the site is on and keeps them while it is off.
#[test]
fn dark_reader_4_9_135_darkens_a_light_page_and_its_popup_restores_the_site() {
    if !web_store_reachable() {
        eprintln!("skipping the live Dark Reader test: clients2.google.com:443 is unreachable");
        return;
    }
    let mut fixture = Fixture::new("tinybrowser-extension-dark-reader");
    let mut run = dark_reader_start(&mut fixture);
    assert_page_dark(&mut run);
    popup_restores_the_site(&mut run);
}

fn dark_reader_start(fixture: &mut Fixture) -> Run {
    let install = fixture.run_cli(&[
        "extension",
        "install",
        "--web-store",
        DARK_READER,
        "--grant-declared",
    ]);
    assert!(
        install.status.success(),
        "the Web Store install failed: {}",
        String::from_utf8_lossy(&install.stderr)
    );
    let listed = fixture.run_cli(&["extension", "list", "--json"]);
    assert!(
        listed.status.success(),
        "{}",
        String::from_utf8_lossy(&listed.stderr)
    );
    let packages: serde_json::Value =
        serde_json::from_slice(&listed.stdout).expect("the extension list is json");
    assert_eq!(packages[0]["id"], json!(DARK_READER));
    eprintln!(
        "Dark Reader {DARK_READER_VERSION} written against; the store shipped {}",
        packages[0]["version"]
    );

    let listener = TcpListener::bind("127.0.0.1:0").expect("the Dark Reader test listener");
    let port = listener
        .local_addr()
        .expect("the Dark Reader test listener address")
        .port();
    let page = br#"<!doctype html><title>Dark Reader page</title>
<style>html, body { background-color: #ffffff; color: #000000; }</style>
<h1 id="heading">Light page</h1>
<p id="paragraph">Dark text on a white background.</p>"#;
    let server = TestServer::serve_on(listener, vec![("/", ok("text/html", page))]);
    let page_url = format!("http://127.0.0.1:{port}/");

    fixture.spawn_daemon();
    fixture.wait_json();
    let mut client = fixture.connect();
    // https://developer.chrome.com/docs/extensions/reference/api/action — the popup shows the site of the active tab, and Dark Reader opens its help page on install, so wait for that page to open before creating the tab under test as the last active tab.
    poll_until("Dark Reader to open its install page", || {
        let targets = client
            .call("Target.getTargets", &json!({}), None)
            .expect("targets");
        targets["targetInfos"].as_array().and_then(|targets| {
            targets
                .iter()
                .find(|target| {
                    target["type"] == json!("page")
                        && target["url"]
                            .as_str()
                            .is_some_and(|url| url.starts_with("https://darkreader.org/"))
                })
                .map(|_| ())
        })
    });
    let created = client
        .call("Target.createTarget", &json!({"url": &page_url}), None)
        .expect("create");
    let tab = created["targetId"].as_str().expect("target id").to_owned();
    let session = attach(&mut client, &tab);
    wait_for_load(&mut client, &session, Duration::from_secs(15));

    Run {
        client,
        session,
        tab,
        _server: server,
    }
}

fn assert_page_dark(run: &mut Run) {
    let background = poll_until("Dark Reader to darken the page background", || {
        let value = evaluate(
            &mut run.client,
            &run.session,
            "getComputedStyle(document.body).backgroundColor",
        );
        (value != json!("rgb(255, 255, 255)")).then_some(value)
    });
    assert_ne!(
        background,
        json!("rgb(255, 255, 255)"),
        "the page background stayed white"
    );
    assert_ne!(
        evaluate(
            &mut run.client,
            &run.session,
            "getComputedStyle(document.getElementById('paragraph')).color"
        ),
        json!("rgb(0, 0, 0)"),
        "the page text stayed black"
    );
    let mode = evaluate(
        &mut run.client,
        &run.session,
        "document.documentElement.dataset.darkreaderMode || ''",
    );
    assert!(
        !mode.as_str().unwrap_or_default().is_empty(),
        "Dark Reader did not mark the page with its theme mode: {mode}"
    );
}

fn popup_restores_the_site(run: &mut Run) {
    let triggered = run
        .client
        .call(
            "Extensions.triggerAction",
            &json!({"id": DARK_READER, "targetId": &run.tab}),
            None,
        )
        .expect("triggerAction");
    assert_eq!(triggered, json!({}));
    // https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-triggerAction — the reply names no target, so the popup is found among the page targets by its extension origin
    let prefix = format!("chrome-extension://{DARK_READER}/");
    let popup = poll_until("the Dark Reader popup target", || {
        let targets = run
            .client
            .call("Target.getTargets", &json!({}), None)
            .expect("targets");
        targets["targetInfos"].as_array().and_then(|targets| {
            targets
                .iter()
                .find(|target| {
                    target["type"] == json!("page")
                        && target["url"]
                            .as_str()
                            .is_some_and(|url| url.starts_with(&prefix))
                })
                .and_then(|target| target["targetId"].as_str().map(str::to_owned))
        })
    });
    let popup_session = attach(&mut run.client, &popup);
    poll_until("Dark Reader's popup to show the site", || {
        let value = evaluate(
            &mut run.client,
            &popup_session,
            "(() => { const el = document.querySelector('.site-toggle__url'); return el ? el.textContent : ''; })()",
        );
        value
            .as_str()
            .is_some_and(|url| url.starts_with("127.0.0.1"))
            .then_some(value)
    });
    assert_eq!(
        evaluate(
            &mut run.client,
            &popup_session,
            "document.querySelector('.site-toggle').classList.contains('site-toggle--active')"
        ),
        json!(true),
        "the popup did not show the site as enabled"
    );
    click_site_toggle(run, &popup_session);
    poll_until("Dark Reader's popup to show the site disabled", || {
        let value = evaluate(
            &mut run.client,
            &popup_session,
            "document.querySelector('.site-toggle').classList.contains('site-toggle--active')",
        );
        (value == json!(false)).then_some(())
    });
    poll_until("Dark Reader to restore the site", || {
        let value = evaluate(
            &mut run.client,
            &run.session,
            "getComputedStyle(document.body).backgroundColor",
        );
        (value == json!("rgb(255, 255, 255)")).then_some(value)
    });
    assert_eq!(
        evaluate(
            &mut run.client,
            &run.session,
            "getComputedStyle(document.getElementById('paragraph')).color"
        ),
        json!("rgb(0, 0, 0)"),
        "the page text stayed light"
    );
    assert_eq!(
        evaluate(
            &mut run.client,
            &run.session,
            "document.documentElement.dataset.darkreaderMode || ''"
        ),
        json!(""),
        "Dark Reader kept its theme mode on the page"
    );
}

fn click_site_toggle(run: &mut Run, popup_session: &str) {
    let rect = evaluate(
        &mut run.client,
        popup_session,
        "(() => { const el = document.querySelector('.site-toggle'); const r = el.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()",
    );
    let x = rect["x"].as_f64().expect("the site toggle x coordinate");
    let y = rect["y"].as_f64().expect("the site toggle y coordinate");
    for kind in ["mousePressed", "mouseReleased"] {
        run.client
            .call(
                "Input.dispatchMouseEvent",
                &json!({"type": kind, "x": x, "y": y, "button": "left", "clickCount": 1}),
                Some(popup_session),
            )
            .expect("dispatch the popup click");
    }
}
