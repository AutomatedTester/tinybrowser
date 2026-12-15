use browser::{DomReply, DomRequest, TabHandle};
use cdp_protocol::storage as cdp;

use super::network::{cookie_record, set_cookies};
use crate::core::dispatch::{DispatchError, DispatchResult, Target, dom_request, reply};
use crate::core::session::Session;

impl Session {
    pub(super) async fn storage(
        &mut self,
        command: cdp::Command,
        target: &Target,
    ) -> Result<DispatchResult, DispatchError> {
        let fallback = target.user_context();
        match command {
            cdp::Command::GetStorageKey(_) => {
                let tab = target.page()?;
                reply::<cdp::GetStorageKeyParams>(storage_key(tab).await?)
            }
            // https://chromedevtools.github.io/devtools-protocol/tot/Storage/#method-getCookies
            cdp::Command::GetCookies(params) => {
                let user_context = self.resolve_user_context(
                    params.browser_context_id.as_ref().map(|id| id.0.as_str()),
                    &fallback,
                )?;
                let cookies = self
                    .browser
                    .all_cookie_records(&user_context)
                    .map_err(|error| DispatchError::Failed(error.to_string()))?
                    .iter()
                    .map(cookie_record)
                    .collect::<Result<Vec<_>, DispatchError>>()?;
                reply::<cdp::GetCookiesParams>(cdp::GetCookiesResult { cookies })
            }
            // https://chromedevtools.github.io/devtools-protocol/tot/Storage/#method-setCookies
            cdp::Command::SetCookies(params) => {
                let user_context = self.resolve_user_context(
                    params.browser_context_id.as_ref().map(|id| id.0.as_str()),
                    &fallback,
                )?;
                set_cookies(&self.browser, &user_context, &params.cookies, None)?;
                reply::<cdp::SetCookiesParams>(cdp::SetCookiesResult {})
            }
            // https://chromedevtools.github.io/devtools-protocol/tot/Storage/#method-clearCookies
            cdp::Command::ClearCookies(params) => {
                let user_context = self.resolve_user_context(
                    params.browser_context_id.as_ref().map(|id| id.0.as_str()),
                    &fallback,
                )?;
                self.browser
                    .clear_cookies(&user_context)
                    .map_err(|error| DispatchError::Failed(error.to_string()))?;
                reply::<cdp::ClearCookiesParams>(cdp::ClearCookiesResult {})
            }
        }
    }
}

// https://chromedevtools.github.io/devtools-protocol/tot/Storage/#method-getStorageKey
async fn storage_key(tab: &TabHandle) -> Result<cdp::GetStorageKeyResult, DispatchError> {
    let reply = dom_request(tab, DomRequest::GetStorageKey).await?;
    let DomReply::StorageKey { key } = reply else {
        return Err(DispatchError::BadHelperReply("Storage.getStorageKey"));
    };
    Ok(cdp::GetStorageKeyResult {
        storage_key: cdp::SerializedStorageKey(key),
    })
}
