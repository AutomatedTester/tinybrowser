// https://w3c.github.io/webdriver/
// https://w3c.github.io/webdriver-bidi/

mod bidi;
mod classic;
mod core;
mod navigation;
mod session;

#[cfg(feature = "native")]
mod native;

pub use crate::bidi::Connection;
pub use crate::core::{Core, Endpoint, Flow, UploadFuture, Uploads};
#[cfg(feature = "native")]
pub use crate::native::{Router, serve};
