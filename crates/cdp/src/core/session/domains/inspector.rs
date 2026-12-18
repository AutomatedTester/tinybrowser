use browser::TabHandle;
use cdp_protocol::inspector as cdp;

use crate::core::dispatch::{DispatchError, DispatchResult, Request, Target, reply};
use crate::core::session::Session;

impl Session {
    pub(super) async fn inspector(
        &mut self,
        command: cdp::Command,
        target: &Target,
        request: Request<'_>,
    ) -> Result<DispatchResult, DispatchError> {
        let tab = target.page()?;
        match command {
            cdp::Command::Enable(_) => {
                self.inspector_enable(tab, request.session).await?;
                reply::<cdp::EnableParams>(cdp::EnableResult {})
            }
            // https://chromedevtools.github.io/devtools-protocol/tot/Inspector/#method-disable — Chromium keeps reporting crashes after Inspector.disable.
            cdp::Command::Disable(_) => reply::<cdp::DisableParams>(cdp::DisableResult {}),
        }
    }

    // https://chromedevtools.github.io/devtools-protocol/tot/Inspector/#method-enable — a session attached after the crash learns about it here, once.
    async fn inspector_enable(
        &mut self,
        tab: &TabHandle,
        session: Option<&str>,
    ) -> Result<(), DispatchError> {
        let key = (tab.id(), session.map(str::to_owned));
        if !self.crashed_sessions.contains(&key)
            && tab
                .is_crashed()
                .await
                .map_err(|error| DispatchError::Failed(error.to_string()))?
        {
            self.crashed_sessions.insert(key);
            self.push_event(session, &cdp::TargetCrashedEvent {});
        }
        Ok(())
    }
}
