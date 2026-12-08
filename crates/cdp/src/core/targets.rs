use browser::{BrowserHandle, FrameId, TabId};

pub struct TargetEntry {
    pub id: TabId,
    pub target_type: &'static str,
    pub url: String,
    pub title: String,
}

pub async fn page_targets(browser: &BrowserHandle) -> Vec<TargetEntry> {
    let mut targets = Vec::new();
    for id in browser.all_tabs().unwrap_or_default() {
        let (url, title) = match browser.tab(id) {
            Ok(tab) => (
                tab.document_url(FrameId::MAIN)
                    .await
                    .unwrap_or_else(|_| "about:blank".into()),
                tab.document_title(FrameId::MAIN).await.unwrap_or_default(),
            ),
            Err(_) => ("about:blank".into(), String::new()),
        };
        targets.push(TargetEntry {
            id,
            target_type: "page",
            url,
            title,
        });
    }
    targets
}
