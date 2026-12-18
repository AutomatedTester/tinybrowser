use cdp_protocol::browser as cdp;

use crate::core::dispatch::{DispatchError, DispatchResult, Target, reply};
use crate::core::session::Session;

impl Session {
    pub(super) async fn browser_domain(
        &mut self,
        command: cdp::Command,
        target: &Target,
    ) -> Result<DispatchResult, DispatchError> {
        target.browser()?;
        match command {
            // https://chromedevtools.github.io/devtools-protocol/tot/Browser/#method-getVersion
            cdp::Command::GetVersion(_) => reply::<cdp::GetVersionParams>(cdp::GetVersionResult {
                protocol_version: "1.3".to_owned(),
                product: self.browser.identity().as_identity().product.clone(),
                revision: "0".to_owned(),
                user_agent: self.browser.identity().user_agent().as_str().to_owned(),
                js_version: "QuickJS".to_owned(),
            }),
            // https://chromedevtools.github.io/devtools-protocol/tot/Browser/#method-close
            cdp::Command::Close(_) => {
                let result = self.browser.close().await;
                self.screencast.clear();
                self.sessions.clear();
                self.stop_subscriptions();
                self.tab = None;
                result.map_err(|error| DispatchError::Failed(error.to_string()))?;
                reply::<cdp::CloseParams>(cdp::CloseResult {})
            }
            // https://chromedevtools.github.io/devtools-protocol/tot/Browser/#method-setDownloadBehavior — the engine has no download pipeline to configure
            cdp::Command::SetDownloadBehavior(_) => {
                reply::<cdp::SetDownloadBehaviorParams>(cdp::SetDownloadBehaviorResult {})
            }
        }
    }
}
