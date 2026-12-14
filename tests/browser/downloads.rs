use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::fixture::{Response, TestServer, ok};
use crate::webdriver::{Bidi, start};

const BODY: &[u8] = b"downloaded body";

fn attachment() -> Response {
    ok("text/plain", BODY).header("Content-Disposition", "attachment; filename=\"report.txt\"")
}

fn download_folder(prefix: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("time")
        .as_nanos();
    std::env::temp_dir().join(format!("tinybrowser-{prefix}-{stamp}"))
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
}

async fn save_into(bidi: &mut Bidi, folder: &Path) {
    bidi.ok(
        "browser.setDownloadBehavior",
        json!({
            "downloadBehavior": {
                "type": "allowed",
                "destinationFolder": folder.to_string_lossy().into_owned(),
            },
        }),
    )
    .await;
}

async fn subscribe(bidi: &mut Bidi) {
    bidi.subscribe(&[
        "browsingContext.downloadWillBegin",
        "browsingContext.downloadEnd",
    ])
    .await;
}

async fn download_events(bidi: &mut Bidi) -> Vec<(String, Value)> {
    bidi.events(
        &[
            "browsingContext.downloadWillBegin",
            "browsingContext.downloadEnd",
        ],
        Duration::from_secs(5),
    )
    .await
}

fn split(events: &[(String, Value)]) -> (Vec<&Value>, Vec<&Value>) {
    (
        events
            .iter()
            .filter(|(method, _)| method == "browsingContext.downloadWillBegin")
            .map(|(_, params)| params)
            .collect(),
        events
            .iter()
            .filter(|(method, _)| method == "browsingContext.downloadEnd")
            .map(|(_, params)| params)
            .collect(),
    )
}

// https://w3c.github.io/webdriver-bidi/#command-browser-setDownloadBehavior
// https://w3c.github.io/webdriver-bidi/#event-browsingContext-downloadWillBegin
#[test]
fn a_content_disposition_attachment_downloads_and_reports_both_events() {
    let server = TestServer::start(vec![("/attachment", attachment())], None);
    let (addr, _fixture) = start(Vec::new());
    let folder = download_folder("bidi-download");

    runtime().block_on(async {
        let mut bidi = Bidi::connect(&addr).await;
        save_into(&mut bidi, &folder).await;
        subscribe(&mut bidi).await;
        let context = bidi.context().await;
        bidi.navigate(&context, &format!("http://{}/attachment", server.address()))
            .await;
        let events = download_events(&mut bidi).await;
        let (begin, end) = split(&events);
        assert_eq!(begin.len(), 1, "{events:?}");
        assert_eq!(end.len(), 1, "{events:?}");
        let begin = begin[0];
        let end = end[0];
        assert_eq!(begin["suggestedFilename"], json!("report.txt"));
        assert_eq!(begin["context"], json!(context));
        assert!(begin["navigation"].is_string(), "{begin}");
        assert_eq!(end["download"], begin["download"]);
        assert_eq!(end["status"], json!("complete"), "{end}");
        let filepath = end["filepath"].as_str().expect("filepath");
        assert!(filepath.ends_with("report.txt"), "{filepath}");
        assert_eq!(std::fs::read(filepath).expect("saved file"), BODY);
        assert_eq!(std::fs::read_dir(&folder).expect("folder").count(), 1);
    });

    let _ = std::fs::remove_dir_all(&folder);
}

// https://html.spec.whatwg.org/multipage/browsers.html#sandboxed-downloads-browsing-context-flag
#[test]
fn a_sandboxed_frame_without_allow_downloads_cannot_download() {
    let page = b"<!doctype html><iframe sandbox src=\"/attachment\"></iframe>\
        <iframe sandbox=\"allow-downloads\" src=\"/attachment\"></iframe>";
    let server = TestServer::start(
        vec![
            ("/page", ok("text/html", page)),
            ("/attachment", attachment()),
        ],
        None,
    );
    let (addr, _fixture) = start(Vec::new());
    let folder = download_folder("bidi-download-sandboxed");

    runtime().block_on(async {
        let mut bidi = Bidi::connect(&addr).await;
        save_into(&mut bidi, &folder).await;
        subscribe(&mut bidi).await;
        let context = bidi.context().await;
        bidi.ok(
            "browsingContext.navigate",
            json!({
                "context": context,
                "url": format!("http://{}/page", server.address()),
                "wait": "none",
            }),
        )
        .await;
        let events = download_events(&mut bidi).await;
        let (begin, end) = split(&events);
        assert_eq!(
            begin.len(),
            1,
            "only the allow-downloads frame downloads: {events:?}"
        );
        assert_eq!(end.len(), 1, "{events:?}");
        assert_eq!(end[0]["status"], json!("complete"), "{end:?}");
        assert_eq!(std::fs::read_dir(&folder).expect("folder").count(), 1);
    });

    let _ = std::fs::remove_dir_all(&folder);
}
