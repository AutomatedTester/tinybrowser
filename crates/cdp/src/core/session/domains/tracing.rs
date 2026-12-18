use cdp_protocol::tracing as cdp;
use serde_json::json;

use crate::core::dispatch::{DispatchError, DispatchResult, Request, Target, reply};
use crate::core::session::Session;

impl Session {
    pub(super) fn tracing(
        &mut self,
        command: &cdp::Command,
        target: &Target,
        request: Request<'_>,
    ) -> Result<DispatchResult, DispatchError> {
        target.page()?;
        match command {
            // https://chromedevtools.github.io/devtools-protocol/tot/Tracing/#method-end
            cdp::Command::End(_) => {
                let mut metadata = serde_json::Map::new();
                metadata.insert("name".to_owned(), json!("process_name"));
                metadata.insert("ph".to_owned(), json!("M"));
                metadata.insert("args".to_owned(), json!({"name": "tinybrowser"}));
                self.push_event(
                    request.session,
                    &cdp::DataCollectedEvent {
                        value: vec![metadata],
                    },
                );
                self.push_event(
                    request.session,
                    &cdp::TracingCompleteEvent {
                        data_loss_occurred: false,
                        stream: None,
                        trace_format: None,
                        stream_compression: None,
                    },
                );
                reply::<cdp::EndParams>(cdp::EndResult {})
            }
        }
    }
}
