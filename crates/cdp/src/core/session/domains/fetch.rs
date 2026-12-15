use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use browser::{
    InterceptDecision, InterceptPhase, InterceptScope, NetworkRequestId, TabHandle, UrlPattern,
};
use cdp_protocol::fetch as cdp;

use crate::core::dispatch::{DispatchError, DispatchResult, Target, reply};
use crate::core::session::Session;

impl Session {
    pub(super) fn fetch(
        &mut self,
        command: cdp::Command,
        target: &Target,
    ) -> Result<DispatchResult, DispatchError> {
        let tab = target.page()?;
        match command {
            cdp::Command::Enable(params) => {
                self.fetch_enable(tab, params);
                reply::<cdp::EnableParams>(cdp::EnableResult {})
            }
            // https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-disable
            cdp::Command::Disable(_) => {
                self.clear_fetch_intercepts(tab.id());
                reply::<cdp::DisableParams>(cdp::DisableResult {})
            }
            cdp::Command::ContinueRequest(params) => {
                self.continue_request(params)?;
                reply::<cdp::ContinueRequestParams>(cdp::ContinueRequestResult {})
            }
            cdp::Command::ContinueResponse(params) => {
                self.continue_response(params)?;
                reply::<cdp::ContinueResponseParams>(cdp::ContinueResponseResult {})
            }
            cdp::Command::FulfillRequest(params) => {
                self.fulfill_request(params)?;
                reply::<cdp::FulfillRequestParams>(cdp::FulfillRequestResult {})
            }
            // https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-failRequest
            cdp::Command::FailRequest(params) => {
                self.resolve(&params.request_id, InterceptDecision::FailRequest)?;
                reply::<cdp::FailRequestParams>(cdp::FailRequestResult {})
            }
        }
    }

    // https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-enable
    fn fetch_enable(&mut self, tab: &TabHandle, params: cdp::EnableParams) {
        self.clear_fetch_intercepts(tab.id());
        if self.network_rx.is_none() {
            self.network_rx = Some(self.automation.subscribe_network());
        }
        let patterns = params.patterns.unwrap_or_default();
        let ids = if patterns.is_empty() {
            vec![self.automation.add_intercept(
                vec![InterceptPhase::BeforeRequestSent],
                InterceptScope::Tabs(vec![tab.id()]),
                vec![UrlPattern::Wildcard("*".to_owned())],
            )]
        } else {
            patterns
                .into_iter()
                .map(|pattern| {
                    let phase = match pattern.request_stage {
                        None | Some(cdp::RequestStage::Request) => {
                            InterceptPhase::BeforeRequestSent
                        }
                        Some(cdp::RequestStage::Response) => InterceptPhase::ResponseStarted,
                    };
                    self.automation.add_intercept(
                        vec![phase],
                        InterceptScope::Tabs(vec![tab.id()]),
                        vec![UrlPattern::Wildcard(
                            pattern.url_pattern.unwrap_or_else(|| "*".to_owned()),
                        )],
                    )
                })
                .collect()
        };
        self.fetch_intercepts.insert(tab.id(), ids);
    }

    // https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-continueRequest
    fn continue_request(&self, params: cdp::ContinueRequestParams) -> Result<(), DispatchError> {
        let body = params
            .post_data
            .map(|encoded| {
                BASE64_STANDARD
                    .decode(encoded)
                    .map_err(|_| DispatchError::InvalidParams("postData".to_owned()))
            })
            .transpose()?;
        self.resolve(
            &params.request_id,
            InterceptDecision::ContinueRequest {
                url: params.url,
                method: params.method,
                headers: params.headers.map(header_pairs),
                body,
                cookie_header: None,
            },
        )
    }

    // https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-continueResponse
    fn continue_response(&self, params: cdp::ContinueResponseParams) -> Result<(), DispatchError> {
        self.resolve(
            &params.request_id,
            InterceptDecision::ContinueResponse {
                status: params.response_code.map(status_code).transpose()?,
                reason_phrase: params.response_phrase,
                headers: params.response_headers.map(header_pairs),
                cookies: None,
                credentials: None,
            },
        )
    }

    // https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-fulfillRequest
    fn fulfill_request(&self, params: cdp::FulfillRequestParams) -> Result<(), DispatchError> {
        let body = match params.body {
            Some(encoded) => BASE64_STANDARD
                .decode(encoded)
                .map_err(|_| DispatchError::InvalidParams("body".to_owned()))?,
            None => Vec::new(),
        };
        self.resolve(
            &params.request_id,
            InterceptDecision::ProvideResponse {
                status: status_code(params.response_code)?,
                reason_phrase: params.response_phrase.unwrap_or_else(|| "OK".to_owned()),
                headers: header_pairs(params.response_headers.unwrap_or_default()),
                body,
            },
        )
    }

    fn resolve(
        &self,
        request_id: &cdp::RequestId,
        decision: InterceptDecision,
    ) -> Result<(), DispatchError> {
        let raw = request_id.0.as_str();
        let number = raw
            .strip_prefix("net-")
            .unwrap_or(raw)
            .parse::<u64>()
            .map_err(|_| DispatchError::InvalidParams("requestId".to_owned()))?;
        self.automation
            .resolve_intercept(NetworkRequestId::new(number), decision)
            .map_err(|_| DispatchError::Failed("Invalid InterceptionId.".to_owned()))
    }
}

fn header_pairs(headers: Vec<cdp::HeaderEntry>) -> Vec<(String, String)> {
    headers
        .into_iter()
        .map(|header| (header.name, header.value))
        .collect()
}

fn status_code(code: i64) -> Result<u16, DispatchError> {
    u16::try_from(code).map_err(|_| DispatchError::InvalidParams("responseCode".to_owned()))
}
