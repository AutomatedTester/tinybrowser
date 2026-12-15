// https://w3c.github.io/webdriver-bidi/#protocol-modules
// https://developer.chrome.com/docs/extensions/reference/api/test

use crate::bidi::protocol::encode;
use serde_json::Value;
use std::sync::Arc;

use bidi_protocol::EventMethod as _;
use bidi_protocol::tinybrowser_extension_test as protocol;
use bidi_protocol::{EmptyResult, JsUint, Nullable};
use browser::{ExtensionTestConfig, ExtensionTestEvent};
use tokio::sync::broadcast;

use crate::bidi::BidiState;
use crate::bidi::protocol::{BidiError, BidiResult};

// https://w3c.github.io/webdriver-bidi/#protocol-modules
pub(crate) fn dispatch(
    state: &Arc<BidiState>,
    command: bidi_protocol::tinybrowser_extension_test::Command,
) -> BidiResult<Value> {
    match command {
        bidi_protocol::tinybrowser_extension_test::Command::Configure(params) => {
            encode(configure(state, params))
        }
        bidi_protocol::tinybrowser_extension_test::Command::ReplyMessage(params) => {
            encode(reply_message(state, params))
        }
        bidi_protocol::tinybrowser_extension_test::Command::SendMessage(params) => {
            encode(send_message(state, params))
        }
    }
}

pub(crate) const MODULE: &str = "tinybrowser:extensionTest";

pub(crate) const EVENTS: [&str; 6] = [
    protocol::Result::METHOD,
    protocol::Message::METHOD,
    protocol::ScriptResult::METHOD,
    protocol::Log::METHOD,
    protocol::Started::METHOD,
    protocol::Finished::METHOD,
];

pub(crate) fn configure(
    state: &Arc<BidiState>,
    params: protocol::ConfigureParameters,
) -> BidiResult<EmptyResult> {
    require_enabled(state)?;
    let test_server_port = match params.test_server_port {
        Some(port) => Some(u16::try_from(port.get()).map_err(|_| {
            BidiError::invalid_argument(format!("testServerPort {} is out of range", port.get()))
        })?),
        None => None,
    };
    state.browser.configure_extension_test(ExtensionTestConfig {
        custom_arg: params.custom_arg,
        test_server_port,
        test_data_directory: params.test_data_directory,
    });
    Ok(EmptyResult::default())
}

pub(crate) fn reply_message(
    state: &Arc<BidiState>,
    params: protocol::ReplyMessageParameters,
) -> BidiResult<EmptyResult> {
    require_enabled(state)?;
    if params.response.is_some() && params.error.is_some() {
        return Err(BidiError::invalid_argument(
            "a reply carries a response or an error, not both",
        ));
    }
    if state
        .browser
        .reply_extension_test_message(params.id.get(), params.response, params.error)
    {
        Ok(EmptyResult::default())
    } else {
        Err(BidiError::invalid_argument(format!(
            "no pending extension test message {}",
            params.id.get()
        )))
    }
}

pub(crate) fn send_message(
    state: &Arc<BidiState>,
    params: protocol::SendMessageParameters,
) -> BidiResult<EmptyResult> {
    require_enabled(state)?;
    let id = browser::ExtensionId::parse(&params.extension)
        .map_err(|error| BidiError::invalid_argument(format!("extension: {error}")))?;
    if !state.browser.has_extension(id) {
        return Err(BidiError::no_such_web_extension(format!(
            "no extension {} is installed",
            params.extension
        )));
    }
    if state
        .browser
        .send_extension_test_message(id, params.message, params.last_message)
    {
        Ok(EmptyResult::default())
    } else {
        Err(BidiError::invalid_argument(
            "the extension has no context listening for test messages",
        ))
    }
}

pub(crate) async fn forward(
    state: Arc<BidiState>,
    mut events: broadcast::Receiver<ExtensionTestEvent>,
) {
    loop {
        match events.recv().await {
            Ok(event) => match event {
                ExtensionTestEvent::Result { passed, message } => {
                    let params = protocol::ResultParameters {
                        passed,
                        message: nullable(message),
                    };
                    state.emit::<protocol::Result>(None, &params).await;
                }
                ExtensionTestEvent::Message { id, message } => {
                    let params = protocol::MessageParameters {
                        id: JsUint::saturating(id),
                        message,
                    };
                    state.emit::<protocol::Message>(None, &params).await;
                }
                ExtensionTestEvent::ScriptResult { result } => {
                    let params = protocol::ScriptResultParameters {
                        result: result.to_json(),
                    };
                    state.emit::<protocol::ScriptResult>(None, &params).await;
                }
                ExtensionTestEvent::Log { message } => {
                    let params = protocol::LogParameters { message };
                    state.emit::<protocol::Log>(None, &params).await;
                }
                ExtensionTestEvent::TestStarted { test_name } => {
                    let params = protocol::StartedParameters { test_name };
                    state.emit::<protocol::Started>(None, &params).await;
                }
                ExtensionTestEvent::TestFinished {
                    test_name,
                    passed,
                    remaining_tests,
                    assertion_description,
                    message,
                } => {
                    let params = protocol::FinishedParameters {
                        test_name,
                        passed,
                        remaining_tests: JsUint::saturating(remaining_tests),
                        assertion_description,
                        message: nullable(message),
                    };
                    state.emit::<protocol::Finished>(None, &params).await;
                }
            },
            Err(broadcast::error::RecvError::Lagged(skipped)) => {
                logging::warn!(
                    target: "bidi",
                    "extension test broadcast lagged by {skipped} events"
                );
            }
            Err(broadcast::error::RecvError::Closed) => break,
        }
    }
}

fn require_enabled(state: &Arc<BidiState>) -> Result<(), BidiError> {
    if state.browser.extension_test_enabled() {
        Ok(())
    } else {
        Err(BidiError::unsupported_operation(
            "the extension test API is not enabled; start the daemon with --extension-test-api",
        ))
    }
}

fn nullable<T>(value: Option<T>) -> Nullable<T> {
    value.map_or(Nullable::Null, Nullable::Value)
}
