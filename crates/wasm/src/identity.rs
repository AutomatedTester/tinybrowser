use net::{IdentitySpec, UserAgent, ValidIdentity};

use crate::bindings::tinybrowser::browser::types::IdentitySpec as WireIdentitySpec;

pub(crate) fn valid(spec: WireIdentitySpec) -> Result<ValidIdentity, String> {
    let spec = match spec {
        WireIdentitySpec::Tinybrowser => IdentitySpec::Tinybrowser,
        WireIdentitySpec::Chrome => IdentitySpec::Chrome,
        WireIdentitySpec::Custom(value) => {
            IdentitySpec::Custom(UserAgent::parse(&value).map_err(|error| error.to_string())?)
        }
    };
    ValidIdentity::try_from(spec).map_err(|error| error.to_string())
}
