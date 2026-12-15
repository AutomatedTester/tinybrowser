// https://w3c.github.io/webdriver-bidi/

#[rustfmt::skip]
/// <https://w3c.github.io/webdriver-bidi/#protocol> — `EmptyParams`
pub type EmptyParams = Extensible;

#[rustfmt::skip]
/// <https://w3c.github.io/webdriver-bidi/#protocol> — `EmptyResult`
pub type EmptyResult = Extensible;

#[rustfmt::skip]
/// <https://w3c.github.io/webdriver-bidi/#protocol> — `ErrorCode`
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
pub enum ErrorCode {
    #[serde(rename = "invalid argument")]
    InvalidArgument,
    #[serde(rename = "invalid selector")]
    InvalidSelector,
    #[serde(rename = "invalid session id")]
    InvalidSessionId,
    #[serde(rename = "invalid web extension")]
    InvalidWebExtension,
    #[serde(rename = "move target out of bounds")]
    MoveTargetOutOfBounds,
    #[serde(rename = "no such alert")]
    NoSuchAlert,
    #[serde(rename = "no such network collector")]
    NoSuchNetworkCollector,
    #[serde(rename = "no such element")]
    NoSuchElement,
    #[serde(rename = "no such frame")]
    NoSuchFrame,
    #[serde(rename = "no such handle")]
    NoSuchHandle,
    #[serde(rename = "no such history entry")]
    NoSuchHistoryEntry,
    #[serde(rename = "no such intercept")]
    NoSuchIntercept,
    #[serde(rename = "no such network data")]
    NoSuchNetworkData,
    #[serde(rename = "no such node")]
    NoSuchNode,
    #[serde(rename = "no such request")]
    NoSuchRequest,
    #[serde(rename = "no such screencast")]
    NoSuchScreencast,
    #[serde(rename = "no such script")]
    NoSuchScript,
    #[serde(rename = "no such storage partition")]
    NoSuchStoragePartition,
    #[serde(rename = "no such user context")]
    NoSuchUserContext,
    #[serde(rename = "no such web extension")]
    NoSuchWebExtension,
    #[serde(rename = "session not created")]
    SessionNotCreated,
    #[serde(rename = "unable to capture screen")]
    UnableToCaptureScreen,
    #[serde(rename = "unable to close browser")]
    UnableToCloseBrowser,
    #[serde(rename = "unable to set cookie")]
    UnableToSetCookie,
    #[serde(rename = "unable to set file input")]
    UnableToSetFileInput,
    #[serde(rename = "unavailable network data")]
    UnavailableNetworkData,
    #[serde(rename = "underspecified storage partition")]
    UnderspecifiedStoragePartition,
    #[serde(rename = "unknown command")]
    UnknownCommand,
    #[serde(rename = "unknown error")]
    UnknownError,
    #[serde(rename = "unsupported operation")]
    UnsupportedOperation,
}

#[rustfmt::skip]
impl ErrorCode {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InvalidArgument => "invalid argument",
            Self::InvalidSelector => "invalid selector",
            Self::InvalidSessionId => "invalid session id",
            Self::InvalidWebExtension => "invalid web extension",
            Self::MoveTargetOutOfBounds => "move target out of bounds",
            Self::NoSuchAlert => "no such alert",
            Self::NoSuchNetworkCollector => "no such network collector",
            Self::NoSuchElement => "no such element",
            Self::NoSuchFrame => "no such frame",
            Self::NoSuchHandle => "no such handle",
            Self::NoSuchHistoryEntry => "no such history entry",
            Self::NoSuchIntercept => "no such intercept",
            Self::NoSuchNetworkData => "no such network data",
            Self::NoSuchNode => "no such node",
            Self::NoSuchRequest => "no such request",
            Self::NoSuchScreencast => "no such screencast",
            Self::NoSuchScript => "no such script",
            Self::NoSuchStoragePartition => "no such storage partition",
            Self::NoSuchUserContext => "no such user context",
            Self::NoSuchWebExtension => "no such web extension",
            Self::SessionNotCreated => "session not created",
            Self::UnableToCaptureScreen => "unable to capture screen",
            Self::UnableToCloseBrowser => "unable to close browser",
            Self::UnableToSetCookie => "unable to set cookie",
            Self::UnableToSetFileInput => "unable to set file input",
            Self::UnavailableNetworkData => "unavailable network data",
            Self::UnderspecifiedStoragePartition => "underspecified storage partition",
            Self::UnknownCommand => "unknown command",
            Self::UnknownError => "unknown error",
            Self::UnsupportedOperation => "unsupported operation",
        }
    }
}

#[rustfmt::skip]
/// <https://w3c.github.io/webdriver-bidi/#protocol> — `Extensible`
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(remote = "Self")]
pub struct Extensible {
    #[serde(flatten)]
    pub extensible: serde_json::Map<String, serde_json::Value>,
}

#[rustfmt::skip]
impl serde::Serialize for Extensible {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
        Extensible::serialize(self, serializer)
    }
}

#[rustfmt::skip]
impl<'de> serde::Deserialize<'de> for Extensible {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
        Extensible::deserialize(crate::MapOnly(deserializer))
    }
}

#[rustfmt::skip]
/// <https://w3c.github.io/webdriver-bidi/#protocol> — `js-int`
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct JsInt(i64);

#[rustfmt::skip]
impl JsInt {
    pub const MIN: i64 = -9_007_199_254_740_991;
    pub const MAX: i64 = 9_007_199_254_740_991;

    #[must_use]
    pub fn new(value: i64) -> Option<Self> {
        if (Self::MIN..=Self::MAX).contains(&value) {
            Some(Self(value))
        } else {
            None
        }
    }

    #[must_use]
    pub fn saturating(value: i64) -> Self {
        Self(value.clamp(Self::MIN, Self::MAX))
    }

    #[must_use]
    pub fn get(self) -> i64 {
        self.0
    }
}

#[rustfmt::skip]
impl From<u32> for JsInt {
    fn from(value: u32) -> Self {
        Self(i64::from(value))
    }
}

#[rustfmt::skip]
impl From<i32> for JsInt {
    fn from(value: i32) -> Self {
        Self(i64::from(value))
    }
}

#[rustfmt::skip]
impl serde::Serialize for JsInt {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
        serde::Serialize::serialize(&self.0, serializer)
    }
}

#[rustfmt::skip]
impl<'de> serde::Deserialize<'de> for JsInt {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
        let value = crate::integer(deserializer)?;
        i64::try_from(value).ok().and_then(Self::new).ok_or_else(|| serde::de::Error::custom(format!("JsInt must be in [-9007199254740991, 9007199254740991]: {value}")))
    }
}

#[rustfmt::skip]
/// <https://w3c.github.io/webdriver-bidi/#protocol> — `js-uint`
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct JsUint(u64);

#[rustfmt::skip]
impl JsUint {
    pub const MIN: u64 = 0;
    pub const MAX: u64 = 9_007_199_254_740_991;

    #[must_use]
    pub fn new(value: u64) -> Option<Self> {
        if value <= Self::MAX {
            Some(Self(value))
        } else {
            None
        }
    }

    #[must_use]
    pub fn saturating(value: u64) -> Self {
        Self(value.min(Self::MAX))
    }

    #[must_use]
    pub fn get(self) -> u64 {
        self.0
    }
}

#[rustfmt::skip]
impl From<u32> for JsUint {
    fn from(value: u32) -> Self {
        Self(u64::from(value))
    }
}

#[rustfmt::skip]
impl serde::Serialize for JsUint {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
        serde::Serialize::serialize(&self.0, serializer)
    }
}

#[rustfmt::skip]
impl<'de> serde::Deserialize<'de> for JsUint {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
        let value = crate::integer(deserializer)?;
        u64::try_from(value).ok().and_then(Self::new).ok_or_else(|| serde::de::Error::custom(format!("JsUint must be in [0, 9007199254740991]: {value}")))
    }
}

#[rustfmt::skip]
pub mod browser {
    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.ClientWindow`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct ClientWindow(pub String);

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.ClientWindowInfo`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ClientWindowInfo {
        pub active: bool,
        #[serde(rename = "clientWindow")]
        pub client_window: ClientWindow,
        pub height: crate::JsUint,
        pub state: ClientWindowInfoState,
        pub width: crate::JsUint,
        pub x: crate::JsInt,
        pub y: crate::JsInt,
    }

    impl serde::Serialize for ClientWindowInfo {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ClientWindowInfo::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ClientWindowInfo {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ClientWindowInfo::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.ClientWindowInfo#State`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ClientWindowInfoState {
        #[serde(rename = "fullscreen")]
        Fullscreen,
        #[serde(rename = "maximized")]
        Maximized,
        #[serde(rename = "minimized")]
        Minimized,
        #[serde(rename = "normal")]
        Normal,
    }

    impl ClientWindowInfoState {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Fullscreen => "fullscreen",
                Self::Maximized => "maximized",
                Self::Minimized => "minimized",
                Self::Normal => "normal",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.CloseResult`
    pub type CloseResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.CreateUserContextParameters`
    #[derive(Clone, Debug, Default, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct CreateUserContextParameters {
        #[serde(rename = "acceptInsecureCerts", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub accept_insecure_certs: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub proxy: Option<crate::session::ProxyConfiguration>,
        #[serde(rename = "unhandledPromptBehavior", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub unhandled_prompt_behavior: Option<crate::session::UserPromptHandler>,
    }

    impl serde::Serialize for CreateUserContextParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            CreateUserContextParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for CreateUserContextParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            CreateUserContextParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.CreateUserContextResult`
    pub type CreateUserContextResult = UserContextInfo;

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.DownloadBehavior`
    #[derive(Clone, Debug, Eq, Hash, PartialEq)]
    pub enum DownloadBehavior {
        DownloadBehaviorAllowed(DownloadBehaviorAllowed),
        DownloadBehaviorDenied(DownloadBehaviorDenied),
    }

    impl serde::Serialize for DownloadBehavior {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::DownloadBehaviorAllowed(value) => value.serialize(serializer),
                Self::DownloadBehaviorDenied(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for DownloadBehavior {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            match value.get("type").and_then(serde_json::Value::as_str) {
                Some("allowed") => serde_json::from_value(value).map(Self::DownloadBehaviorAllowed).map_err(serde::de::Error::custom),
                Some("denied") => serde_json::from_value(value).map(Self::DownloadBehaviorDenied).map_err(serde::de::Error::custom),
                _ => Err(serde::de::Error::custom(format!("DownloadBehavior has no variant for {}: {value}", "type"))),
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.DownloadBehaviorAllowed`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct DownloadBehaviorAllowed {
        pub r#type: DownloadBehaviorAllowedType,
        #[serde(rename = "destinationFolder")]
        pub destination_folder: String,
    }

    impl serde::Serialize for DownloadBehaviorAllowed {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            DownloadBehaviorAllowed::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for DownloadBehaviorAllowed {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            DownloadBehaviorAllowed::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.DownloadBehaviorAllowed#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum DownloadBehaviorAllowedType {
        #[serde(rename = "allowed")]
        Allowed,
    }

    impl DownloadBehaviorAllowedType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Allowed => "allowed",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.DownloadBehaviorDenied`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct DownloadBehaviorDenied {
        pub r#type: DownloadBehaviorDeniedType,
    }

    impl serde::Serialize for DownloadBehaviorDenied {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            DownloadBehaviorDenied::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for DownloadBehaviorDenied {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            DownloadBehaviorDenied::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.DownloadBehaviorDenied#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum DownloadBehaviorDeniedType {
        #[serde(rename = "denied")]
        Denied,
    }

    impl DownloadBehaviorDeniedType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Denied => "denied",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.GetClientWindowsResult`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct GetClientWindowsResult {
        #[serde(rename = "clientWindows")]
        pub client_windows: Vec<ClientWindowInfo>,
    }

    impl serde::Serialize for GetClientWindowsResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            GetClientWindowsResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for GetClientWindowsResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            GetClientWindowsResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.GetUserContextsResult`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct GetUserContextsResult {
        #[serde(rename = "userContexts")]
        pub user_contexts: crate::NonEmpty<UserContextInfo>,
    }

    impl serde::Serialize for GetUserContextsResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            GetUserContextsResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for GetUserContextsResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            GetUserContextsResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.RemoveUserContextParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct RemoveUserContextParameters {
        #[serde(rename = "userContext")]
        pub user_context: UserContext,
    }

    impl serde::Serialize for RemoveUserContextParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            RemoveUserContextParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for RemoveUserContextParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            RemoveUserContextParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.RemoveUserContextResult`
    pub type RemoveUserContextResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.SetClientWindowStateParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq)]
    pub enum SetClientWindowStateParameters {
        Variant1(SetClientWindowStateParametersVariant1),
        Variant2(SetClientWindowStateParametersVariant2),
    }

    impl serde::Serialize for SetClientWindowStateParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::Variant1(value) => value.serialize(serializer),
                Self::Variant2(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for SetClientWindowStateParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            match value.get("state").and_then(serde_json::Value::as_str) {
                Some("fullscreen" | "maximized" | "minimized") => serde_json::from_value(value).map(Self::Variant1).map_err(serde::de::Error::custom),
                Some("normal") => serde_json::from_value(value).map(Self::Variant2).map_err(serde::de::Error::custom),
                _ => Err(serde::de::Error::custom(format!("SetClientWindowStateParameters has no variant for {}: {value}", "state"))),
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.SetClientWindowStateParameters#variant1`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetClientWindowStateParametersVariant1 {
        #[serde(rename = "clientWindow")]
        pub client_window: ClientWindow,
        pub state: SetClientWindowStateParametersVariant1State,
    }

    impl serde::Serialize for SetClientWindowStateParametersVariant1 {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetClientWindowStateParametersVariant1::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetClientWindowStateParametersVariant1 {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetClientWindowStateParametersVariant1::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.SetClientWindowStateParameters#variant1State`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum SetClientWindowStateParametersVariant1State {
        #[serde(rename = "fullscreen")]
        Fullscreen,
        #[serde(rename = "maximized")]
        Maximized,
        #[serde(rename = "minimized")]
        Minimized,
    }

    impl SetClientWindowStateParametersVariant1State {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Fullscreen => "fullscreen",
                Self::Maximized => "maximized",
                Self::Minimized => "minimized",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.SetClientWindowStateParameters#variant2`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetClientWindowStateParametersVariant2 {
        #[serde(rename = "clientWindow")]
        pub client_window: ClientWindow,
        pub state: SetClientWindowStateParametersVariant2State,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub width: Option<crate::JsUint>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub height: Option<crate::JsUint>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub x: Option<crate::JsInt>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub y: Option<crate::JsInt>,
    }

    impl serde::Serialize for SetClientWindowStateParametersVariant2 {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetClientWindowStateParametersVariant2::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetClientWindowStateParametersVariant2 {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetClientWindowStateParametersVariant2::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.SetClientWindowStateParameters#variant2State`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum SetClientWindowStateParametersVariant2State {
        #[serde(rename = "normal")]
        Normal,
    }

    impl SetClientWindowStateParametersVariant2State {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Normal => "normal",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.SetClientWindowStateResult`
    pub type SetClientWindowStateResult = ClientWindowInfo;

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.SetDownloadBehaviorParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetDownloadBehaviorParameters {
        #[serde(rename = "downloadBehavior", deserialize_with = "crate::required")]
        pub download_behavior: crate::Nullable<DownloadBehavior>,
        #[serde(rename = "userContexts", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_contexts: Option<crate::NonEmpty<UserContext>>,
    }

    impl serde::Serialize for SetDownloadBehaviorParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetDownloadBehaviorParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetDownloadBehaviorParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetDownloadBehaviorParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.SetDownloadBehaviorResult`
    pub type SetDownloadBehaviorResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.UserContext`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct UserContext(pub String);

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.UserContextInfo`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct UserContextInfo {
        #[serde(rename = "userContext")]
        pub user_context: UserContext,
    }

    impl serde::Serialize for UserContextInfo {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            UserContextInfo::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for UserContextInfo {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            UserContextInfo::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.close`
    #[derive(Clone, Copy, Debug)]
    pub struct Close;

    impl crate::Method for Close {
        const NAME: &'static str = "browser.close";
        type Params = crate::EmptyParams;
        type Result = CloseResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.createUserContext`
    #[derive(Clone, Copy, Debug)]
    pub struct CreateUserContext;

    impl crate::Method for CreateUserContext {
        const NAME: &'static str = "browser.createUserContext";
        type Params = CreateUserContextParameters;
        type Result = CreateUserContextResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.getClientWindows`
    #[derive(Clone, Copy, Debug)]
    pub struct GetClientWindows;

    impl crate::Method for GetClientWindows {
        const NAME: &'static str = "browser.getClientWindows";
        type Params = crate::EmptyParams;
        type Result = GetClientWindowsResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.getUserContexts`
    #[derive(Clone, Copy, Debug)]
    pub struct GetUserContexts;

    impl crate::Method for GetUserContexts {
        const NAME: &'static str = "browser.getUserContexts";
        type Params = crate::EmptyParams;
        type Result = GetUserContextsResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.removeUserContext`
    #[derive(Clone, Copy, Debug)]
    pub struct RemoveUserContext;

    impl crate::Method for RemoveUserContext {
        const NAME: &'static str = "browser.removeUserContext";
        type Params = RemoveUserContextParameters;
        type Result = RemoveUserContextResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.setClientWindowState`
    #[derive(Clone, Copy, Debug)]
    pub struct SetClientWindowState;

    impl crate::Method for SetClientWindowState {
        const NAME: &'static str = "browser.setClientWindowState";
        type Params = SetClientWindowStateParameters;
        type Result = SetClientWindowStateResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.setDownloadBehavior`
    #[derive(Clone, Copy, Debug)]
    pub struct SetDownloadBehavior;

    impl crate::Method for SetDownloadBehavior {
        const NAME: &'static str = "browser.setDownloadBehavior";
        type Params = SetDownloadBehaviorParameters;
        type Result = SetDownloadBehaviorResult;
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.close`
        Close(crate::EmptyParams),
        /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.createUserContext`
        CreateUserContext(CreateUserContextParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.getClientWindows`
        GetClientWindows(crate::EmptyParams),
        /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.getUserContexts`
        GetUserContexts(crate::EmptyParams),
        /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.removeUserContext`
        RemoveUserContext(RemoveUserContextParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.setClientWindowState`
        SetClientWindowState(SetClientWindowStateParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-browser> — `browser.setDownloadBehavior`
        SetDownloadBehavior(SetDownloadBehaviorParameters),
    }

    impl Command {
        pub(crate) fn parse(method: &str, params: serde_json::Value) -> core::result::Result<Self, crate::CommandError> {
            match method {
                "browser.close" => serde_json::from_value(params).map(Self::Close).map_err(crate::CommandError::InvalidParams),
                "browser.createUserContext" => serde_json::from_value(params).map(Self::CreateUserContext).map_err(crate::CommandError::InvalidParams),
                "browser.getClientWindows" => serde_json::from_value(params).map(Self::GetClientWindows).map_err(crate::CommandError::InvalidParams),
                "browser.getUserContexts" => serde_json::from_value(params).map(Self::GetUserContexts).map_err(crate::CommandError::InvalidParams),
                "browser.removeUserContext" => serde_json::from_value(params).map(Self::RemoveUserContext).map_err(crate::CommandError::InvalidParams),
                "browser.setClientWindowState" => serde_json::from_value(params).map(Self::SetClientWindowState).map_err(crate::CommandError::InvalidParams),
                "browser.setDownloadBehavior" => serde_json::from_value(params).map(Self::SetDownloadBehavior).map_err(crate::CommandError::InvalidParams),
                _ => Err(crate::CommandError::UnknownCommand),
            }
        }
    }
}

#[rustfmt::skip]
pub mod browsing_context {
    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.AccessibilityLocator`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct AccessibilityLocator {
        pub r#type: AccessibilityLocatorType,
        pub value: AccessibilityLocatorValue,
    }

    impl serde::Serialize for AccessibilityLocator {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            AccessibilityLocator::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for AccessibilityLocator {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            AccessibilityLocator::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.AccessibilityLocator#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum AccessibilityLocatorType {
        #[serde(rename = "accessibility")]
        Accessibility,
    }

    impl AccessibilityLocatorType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Accessibility => "accessibility",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.AccessibilityLocator#Value`
    #[derive(Clone, Debug, Default, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct AccessibilityLocatorValue {
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub role: Option<String>,
    }

    impl serde::Serialize for AccessibilityLocatorValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            AccessibilityLocatorValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for AccessibilityLocatorValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            AccessibilityLocatorValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.ActivateParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ActivateParameters {
        pub context: BrowsingContext,
    }

    impl serde::Serialize for ActivateParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ActivateParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ActivateParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ActivateParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.ActivateResult`
    pub type ActivateResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.BaseInfo`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct BaseInfo {
        #[serde(deserialize_with = "crate::required")]
        pub children: crate::Nullable<InfoList>,
        #[serde(rename = "clientWindow")]
        pub client_window: crate::browser::ClientWindow,
        pub context: BrowsingContext,
        #[serde(rename = "originalOpener", deserialize_with = "crate::required")]
        pub original_opener: crate::Nullable<BrowsingContext>,
        pub url: String,
        #[serde(rename = "userContext")]
        pub user_context: crate::browser::UserContext,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub parent: Option<crate::Nullable<BrowsingContext>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub title: Option<String>,
    }

    impl serde::Serialize for BaseInfo {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            BaseInfo::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for BaseInfo {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            BaseInfo::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.BaseNavigationInfo`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct BaseNavigationInfo {
        pub context: BrowsingContext,
        #[serde(deserialize_with = "crate::required")]
        pub navigation: crate::Nullable<Navigation>,
        pub timestamp: crate::JsUint,
        pub url: String,
        #[serde(rename = "userContext", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_context: Option<crate::browser::UserContext>,
    }

    impl serde::Serialize for BaseNavigationInfo {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            BaseNavigationInfo::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for BaseNavigationInfo {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            BaseNavigationInfo::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.BoxClipRectangle`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct BoxClipRectangle {
        pub r#type: BoxClipRectangleType,
        pub x: f64,
        pub y: f64,
        pub width: f64,
        pub height: f64,
    }

    impl serde::Serialize for BoxClipRectangle {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            BoxClipRectangle::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for BoxClipRectangle {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            BoxClipRectangle::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.BoxClipRectangle#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum BoxClipRectangleType {
        #[serde(rename = "box")]
        Box,
    }

    impl BoxClipRectangleType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Box => "box",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.BrowsingContext`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct BrowsingContext(pub String);

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.CaptureScreenshotParameters`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct CaptureScreenshotParameters {
        pub context: BrowsingContext,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub origin: Option<CaptureScreenshotParametersOrigin>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub format: Option<ImageFormat>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub clip: Option<ClipRectangle>,
        #[serde(rename = "imageSize", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub image_size: Option<ImageSize>,
    }

    impl serde::Serialize for CaptureScreenshotParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            CaptureScreenshotParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for CaptureScreenshotParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            CaptureScreenshotParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.CaptureScreenshotParameters#Origin`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum CaptureScreenshotParametersOrigin {
        #[serde(rename = "viewport")]
        Viewport,
        #[serde(rename = "document")]
        Document,
    }

    impl CaptureScreenshotParametersOrigin {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Viewport => "viewport",
                Self::Document => "document",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.CaptureScreenshotResult`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct CaptureScreenshotResult {
        pub data: String,
    }

    impl serde::Serialize for CaptureScreenshotResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            CaptureScreenshotResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for CaptureScreenshotResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            CaptureScreenshotResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.ClipRectangle`
    #[derive(Clone, Debug, PartialEq)]
    pub enum ClipRectangle {
        BoxClipRectangle(BoxClipRectangle),
        ElementClipRectangle(ElementClipRectangle),
    }

    impl serde::Serialize for ClipRectangle {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::BoxClipRectangle(value) => value.serialize(serializer),
                Self::ElementClipRectangle(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for ClipRectangle {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            match value.get("type").and_then(serde_json::Value::as_str) {
                Some("box") => serde_json::from_value(value).map(Self::BoxClipRectangle).map_err(serde::de::Error::custom),
                Some("element") => serde_json::from_value(value).map(Self::ElementClipRectangle).map_err(serde::de::Error::custom),
                _ => Err(serde::de::Error::custom(format!("ClipRectangle has no variant for {}: {value}", "type"))),
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.CloseParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct CloseParameters {
        pub context: BrowsingContext,
        #[serde(rename = "promptUnload", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub prompt_unload: Option<bool>,
    }

    impl serde::Serialize for CloseParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            CloseParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for CloseParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            CloseParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.CloseResult`
    pub type CloseResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.ContextCreatedParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ContextCreatedParameters {
        #[serde(deserialize_with = "crate::required")]
        pub children: crate::Nullable<InfoList>,
        #[serde(rename = "clientWindow")]
        pub client_window: crate::browser::ClientWindow,
        pub context: BrowsingContext,
        #[serde(rename = "originalOpener", deserialize_with = "crate::required")]
        pub original_opener: crate::Nullable<BrowsingContext>,
        pub url: String,
        #[serde(rename = "userContext")]
        pub user_context: crate::browser::UserContext,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub parent: Option<crate::Nullable<BrowsingContext>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub title: Option<String>,
        #[serde(rename = "hasPlannedNavigation")]
        pub has_planned_navigation: bool,
    }

    impl serde::Serialize for ContextCreatedParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ContextCreatedParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ContextCreatedParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ContextCreatedParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.ContextLocator`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ContextLocator {
        pub r#type: ContextLocatorType,
        pub value: ContextLocatorValue,
    }

    impl serde::Serialize for ContextLocator {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ContextLocator::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ContextLocator {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ContextLocator::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.ContextLocator#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ContextLocatorType {
        #[serde(rename = "context")]
        Context,
    }

    impl ContextLocatorType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Context => "context",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.ContextLocator#Value`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ContextLocatorValue {
        pub context: BrowsingContext,
    }

    impl serde::Serialize for ContextLocatorValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ContextLocatorValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ContextLocatorValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ContextLocatorValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.CreateParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct CreateParameters {
        pub r#type: CreateType,
        #[serde(rename = "referenceContext", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub reference_context: Option<BrowsingContext>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub background: Option<bool>,
        #[serde(rename = "userContext", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_context: Option<crate::browser::UserContext>,
    }

    impl serde::Serialize for CreateParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            CreateParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for CreateParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            CreateParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.CreateResult`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct CreateResult {
        pub context: BrowsingContext,
        #[serde(rename = "userContext", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_context: Option<crate::browser::UserContext>,
    }

    impl serde::Serialize for CreateResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            CreateResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for CreateResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            CreateResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.CreateType`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum CreateType {
        #[serde(rename = "tab")]
        Tab,
        #[serde(rename = "window")]
        Window,
    }

    impl CreateType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Tab => "tab",
                Self::Window => "window",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.CssLocator`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct CssLocator {
        pub r#type: CssLocatorType,
        pub value: String,
    }

    impl serde::Serialize for CssLocator {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            CssLocator::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for CssLocator {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            CssLocator::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.CssLocator#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum CssLocatorType {
        #[serde(rename = "css")]
        Css,
    }

    impl CssLocatorType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Css => "css",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.Download`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct Download(pub String);

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.DownloadCanceledParams`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct DownloadCanceledParams {
        pub status: DownloadCanceledParamsStatus,
        pub download: Download,
        pub context: BrowsingContext,
        #[serde(deserialize_with = "crate::required")]
        pub navigation: crate::Nullable<Navigation>,
        pub timestamp: crate::JsUint,
        pub url: String,
        #[serde(rename = "userContext", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_context: Option<crate::browser::UserContext>,
    }

    impl serde::Serialize for DownloadCanceledParams {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            DownloadCanceledParams::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for DownloadCanceledParams {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            DownloadCanceledParams::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.DownloadCanceledParams#Status`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum DownloadCanceledParamsStatus {
        #[serde(rename = "canceled")]
        Canceled,
    }

    impl DownloadCanceledParamsStatus {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Canceled => "canceled",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.DownloadCompleteParams`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct DownloadCompleteParams {
        pub status: DownloadCompleteParamsStatus,
        pub download: Download,
        #[serde(deserialize_with = "crate::required")]
        pub filepath: crate::Nullable<String>,
        pub context: BrowsingContext,
        #[serde(deserialize_with = "crate::required")]
        pub navigation: crate::Nullable<Navigation>,
        pub timestamp: crate::JsUint,
        pub url: String,
        #[serde(rename = "userContext", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_context: Option<crate::browser::UserContext>,
    }

    impl serde::Serialize for DownloadCompleteParams {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            DownloadCompleteParams::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for DownloadCompleteParams {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            DownloadCompleteParams::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.DownloadCompleteParams#Status`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum DownloadCompleteParamsStatus {
        #[serde(rename = "complete")]
        Complete,
    }

    impl DownloadCompleteParamsStatus {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Complete => "complete",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.DownloadEndParams`
    #[derive(Clone, Debug, Eq, Hash, PartialEq)]
    pub enum DownloadEndParams {
        DownloadCanceledParams(DownloadCanceledParams),
        DownloadCompleteParams(DownloadCompleteParams),
    }

    impl serde::Serialize for DownloadEndParams {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::DownloadCanceledParams(value) => value.serialize(serializer),
                Self::DownloadCompleteParams(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for DownloadEndParams {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            match value.get("status").and_then(serde_json::Value::as_str) {
                Some("canceled") => serde_json::from_value(value).map(Self::DownloadCanceledParams).map_err(serde::de::Error::custom),
                Some("complete") => serde_json::from_value(value).map(Self::DownloadCompleteParams).map_err(serde::de::Error::custom),
                _ => Err(serde::de::Error::custom(format!("DownloadEndParams has no variant for {}: {value}", "status"))),
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.DownloadWillBeginParams`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct DownloadWillBeginParams {
        pub download: Download,
        #[serde(rename = "suggestedFilename")]
        pub suggested_filename: String,
        pub context: BrowsingContext,
        #[serde(deserialize_with = "crate::required")]
        pub navigation: crate::Nullable<Navigation>,
        pub timestamp: crate::JsUint,
        pub url: String,
        #[serde(rename = "userContext", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_context: Option<crate::browser::UserContext>,
    }

    impl serde::Serialize for DownloadWillBeginParams {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            DownloadWillBeginParams::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for DownloadWillBeginParams {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            DownloadWillBeginParams::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.ElementClipRectangle`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ElementClipRectangle {
        pub r#type: ElementClipRectangleType,
        pub element: crate::script::SharedReference,
    }

    impl serde::Serialize for ElementClipRectangle {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ElementClipRectangle::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ElementClipRectangle {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ElementClipRectangle::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.ElementClipRectangle#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ElementClipRectangleType {
        #[serde(rename = "element")]
        Element,
    }

    impl ElementClipRectangleType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Element => "element",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.GetTreeParameters`
    #[derive(Clone, Debug, Default, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct GetTreeParameters {
        #[serde(rename = "maxDepth", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub max_depth: Option<crate::JsUint>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub root: Option<BrowsingContext>,
    }

    impl serde::Serialize for GetTreeParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            GetTreeParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for GetTreeParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            GetTreeParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.GetTreeResult`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct GetTreeResult {
        pub contexts: InfoList,
    }

    impl serde::Serialize for GetTreeResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            GetTreeResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for GetTreeResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            GetTreeResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.HandleUserPromptParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct HandleUserPromptParameters {
        pub context: BrowsingContext,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub accept: Option<bool>,
        #[serde(rename = "userText", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_text: Option<String>,
    }

    impl serde::Serialize for HandleUserPromptParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            HandleUserPromptParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for HandleUserPromptParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            HandleUserPromptParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.HandleUserPromptResult`
    pub type HandleUserPromptResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.HistoryUpdatedParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct HistoryUpdatedParameters {
        pub context: BrowsingContext,
        pub timestamp: crate::JsUint,
        pub url: String,
        #[serde(rename = "userContext", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_context: Option<crate::browser::UserContext>,
    }

    impl serde::Serialize for HistoryUpdatedParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            HistoryUpdatedParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for HistoryUpdatedParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            HistoryUpdatedParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.ImageFormat`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ImageFormat {
        pub r#type: String,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub quality: Option<ImageFormatQuality>,
    }

    impl serde::Serialize for ImageFormat {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ImageFormat::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ImageFormat {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ImageFormat::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.ImageFormat#Quality`
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct ImageFormatQuality(f64);

    impl ImageFormatQuality {
        pub const MIN: f64 = 0.0;
        pub const MAX: f64 = 1.0;

        #[must_use]
        pub fn new(value: f64) -> Option<Self> {
            if (Self::MIN..=Self::MAX).contains(&value) {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn get(self) -> f64 {
            self.0
        }
    }

    impl serde::Serialize for ImageFormatQuality {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ImageFormatQuality {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <f64 as serde::Deserialize>::deserialize(deserializer)?;
            Self::new(value).ok_or_else(|| serde::de::Error::custom(format!("ImageFormatQuality must be in [0, 1]: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.ImageSize`
    #[derive(Clone, Debug, Default, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ImageSize {
        #[serde(rename = "maxWidth", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub max_width: Option<ImageSizeMaxWidth>,
        #[serde(rename = "maxHeight", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub max_height: Option<ImageSizeMaxHeight>,
    }

    impl serde::Serialize for ImageSize {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ImageSize::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ImageSize {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ImageSize::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.ImageSize#MaxHeight`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
    pub struct ImageSizeMaxHeight(u64);

    impl ImageSizeMaxHeight {
        pub const MIN: u64 = 1;
        pub const MAX: u64 = 9_007_199_254_740_991;

        #[must_use]
        pub fn new(value: u64) -> Option<Self> {
            if (Self::MIN..=Self::MAX).contains(&value) {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn saturating(value: u64) -> Self {
            Self(value.clamp(Self::MIN, Self::MAX))
        }

        #[must_use]
        pub fn get(self) -> u64 {
            self.0
        }
    }

    impl serde::Serialize for ImageSizeMaxHeight {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ImageSizeMaxHeight {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = crate::integer(deserializer)?;
            u64::try_from(value).ok().and_then(Self::new).ok_or_else(|| serde::de::Error::custom(format!("ImageSizeMaxHeight must be in [1, 9007199254740991]: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.ImageSize#MaxWidth`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
    pub struct ImageSizeMaxWidth(u64);

    impl ImageSizeMaxWidth {
        pub const MIN: u64 = 1;
        pub const MAX: u64 = 9_007_199_254_740_991;

        #[must_use]
        pub fn new(value: u64) -> Option<Self> {
            if (Self::MIN..=Self::MAX).contains(&value) {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn saturating(value: u64) -> Self {
            Self(value.clamp(Self::MIN, Self::MAX))
        }

        #[must_use]
        pub fn get(self) -> u64 {
            self.0
        }
    }

    impl serde::Serialize for ImageSizeMaxWidth {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ImageSizeMaxWidth {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = crate::integer(deserializer)?;
            u64::try_from(value).ok().and_then(Self::new).ok_or_else(|| serde::de::Error::custom(format!("ImageSizeMaxWidth must be in [1, 9007199254740991]: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.Info`
    pub type Info = BaseInfo;

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.InfoList`
    pub type InfoList = Vec<Info>;

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.InnerTextLocator`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct InnerTextLocator {
        pub r#type: InnerTextLocatorType,
        pub value: String,
        #[serde(rename = "ignoreCase", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub ignore_case: Option<bool>,
        #[serde(rename = "matchType", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub match_type: Option<InnerTextLocatorMatchType>,
        #[serde(rename = "maxDepth", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub max_depth: Option<crate::JsUint>,
    }

    impl serde::Serialize for InnerTextLocator {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            InnerTextLocator::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for InnerTextLocator {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            InnerTextLocator::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.InnerTextLocator#MatchType`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum InnerTextLocatorMatchType {
        #[serde(rename = "full")]
        Full,
        #[serde(rename = "partial")]
        Partial,
    }

    impl InnerTextLocatorMatchType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Full => "full",
                Self::Partial => "partial",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.InnerTextLocator#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum InnerTextLocatorType {
        #[serde(rename = "innerText")]
        InnerText,
    }

    impl InnerTextLocatorType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::InnerText => "innerText",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.LocateNodesParameters`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct LocateNodesParameters {
        pub context: BrowsingContext,
        pub locator: Locator,
        #[serde(rename = "maxNodeCount", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub max_node_count: Option<LocateNodesParametersMaxNodeCount>,
        #[serde(rename = "serializationOptions", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub serialization_options: Option<crate::script::SerializationOptions>,
        #[serde(rename = "startNodes", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub start_nodes: Option<crate::NonEmpty<crate::script::SharedReference>>,
    }

    impl serde::Serialize for LocateNodesParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            LocateNodesParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for LocateNodesParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            LocateNodesParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.LocateNodesParameters#MaxNodeCount`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
    pub struct LocateNodesParametersMaxNodeCount(u64);

    impl LocateNodesParametersMaxNodeCount {
        pub const MIN: u64 = 1;
        pub const MAX: u64 = 9_007_199_254_740_991;

        #[must_use]
        pub fn new(value: u64) -> Option<Self> {
            if (Self::MIN..=Self::MAX).contains(&value) {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn saturating(value: u64) -> Self {
            Self(value.clamp(Self::MIN, Self::MAX))
        }

        #[must_use]
        pub fn get(self) -> u64 {
            self.0
        }
    }

    impl serde::Serialize for LocateNodesParametersMaxNodeCount {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for LocateNodesParametersMaxNodeCount {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = crate::integer(deserializer)?;
            u64::try_from(value).ok().and_then(Self::new).ok_or_else(|| serde::de::Error::custom(format!("LocateNodesParametersMaxNodeCount must be in [1, 9007199254740991]: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.LocateNodesResult`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct LocateNodesResult {
        pub nodes: Vec<crate::script::NodeRemoteValue>,
    }

    impl serde::Serialize for LocateNodesResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            LocateNodesResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for LocateNodesResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            LocateNodesResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.Locator`
    #[derive(Clone, Debug, Eq, Hash, PartialEq)]
    pub enum Locator {
        AccessibilityLocator(AccessibilityLocator),
        CssLocator(CssLocator),
        ContextLocator(ContextLocator),
        InnerTextLocator(InnerTextLocator),
        XPathLocator(XPathLocator),
    }

    impl serde::Serialize for Locator {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::AccessibilityLocator(value) => value.serialize(serializer),
                Self::CssLocator(value) => value.serialize(serializer),
                Self::ContextLocator(value) => value.serialize(serializer),
                Self::InnerTextLocator(value) => value.serialize(serializer),
                Self::XPathLocator(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for Locator {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            match value.get("type").and_then(serde_json::Value::as_str) {
                Some("accessibility") => serde_json::from_value(value).map(Self::AccessibilityLocator).map_err(serde::de::Error::custom),
                Some("css") => serde_json::from_value(value).map(Self::CssLocator).map_err(serde::de::Error::custom),
                Some("context") => serde_json::from_value(value).map(Self::ContextLocator).map_err(serde::de::Error::custom),
                Some("innerText") => serde_json::from_value(value).map(Self::InnerTextLocator).map_err(serde::de::Error::custom),
                Some("xpath") => serde_json::from_value(value).map(Self::XPathLocator).map_err(serde::de::Error::custom),
                _ => Err(serde::de::Error::custom(format!("Locator has no variant for {}: {value}", "type"))),
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.NavigateParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct NavigateParameters {
        pub context: BrowsingContext,
        pub url: String,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub wait: Option<ReadinessState>,
    }

    impl serde::Serialize for NavigateParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            NavigateParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for NavigateParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            NavigateParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.NavigateResult`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct NavigateResult {
        #[serde(deserialize_with = "crate::required")]
        pub navigation: crate::Nullable<Navigation>,
        pub url: String,
    }

    impl serde::Serialize for NavigateResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            NavigateResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for NavigateResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            NavigateResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.Navigation`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct Navigation(pub String);

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.NavigationInfo`
    pub type NavigationInfo = BaseNavigationInfo;

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.ReadinessState`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ReadinessState {
        #[serde(rename = "none")]
        None,
        #[serde(rename = "interactive")]
        Interactive,
        #[serde(rename = "complete")]
        Complete,
    }

    impl ReadinessState {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::None => "none",
                Self::Interactive => "interactive",
                Self::Complete => "complete",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.ReloadParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ReloadParameters {
        pub context: BrowsingContext,
        #[serde(rename = "ignoreCache", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub ignore_cache: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub wait: Option<ReadinessState>,
    }

    impl serde::Serialize for ReloadParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ReloadParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ReloadParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ReloadParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.ReloadResult`
    pub type ReloadResult = NavigateResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.SetBypassCSPParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetBypassCspParameters {
        #[serde(deserialize_with = "crate::required")]
        pub bypass: crate::Nullable<SetBypassCspParametersBypass>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub contexts: Option<crate::NonEmpty<BrowsingContext>>,
        #[serde(rename = "userContexts", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_contexts: Option<crate::NonEmpty<crate::browser::UserContext>>,
    }

    impl serde::Serialize for SetBypassCspParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetBypassCspParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetBypassCspParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetBypassCspParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.SetBypassCSPParameters#Bypass`
    #[derive(Clone, Debug, Eq, Hash, PartialEq)]
    pub enum SetBypassCspParametersBypass {
        True,
    }

    impl serde::Serialize for SetBypassCspParametersBypass {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::True => serializer.serialize_bool(true),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for SetBypassCspParametersBypass {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            if value == serde_json::json!(true) {
                return Ok(Self::True);
            }
            Err(serde::de::Error::custom(format!("SetBypassCspParametersBypass is not one of its literals: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.SetBypassCSPResult`
    pub type SetBypassCspResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.SetViewportParameters`
    #[derive(Clone, Debug, Default, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetViewportParameters {
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub context: Option<BrowsingContext>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub viewport: Option<crate::Nullable<Viewport>>,
        #[serde(rename = "devicePixelRatio", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub device_pixel_ratio: Option<crate::Nullable<SetViewportParametersDevicePixelRatio>>,
        #[serde(rename = "userContexts", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_contexts: Option<crate::NonEmpty<crate::browser::UserContext>>,
    }

    impl serde::Serialize for SetViewportParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetViewportParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetViewportParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetViewportParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.SetViewportParameters#DevicePixelRatio`
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct SetViewportParametersDevicePixelRatio(f64);

    impl SetViewportParametersDevicePixelRatio {
        pub const MIN: f64 = 0.0;

        #[must_use]
        pub fn new(value: f64) -> Option<Self> {
            if value > Self::MIN {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn get(self) -> f64 {
            self.0
        }
    }

    impl serde::Serialize for SetViewportParametersDevicePixelRatio {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetViewportParametersDevicePixelRatio {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <f64 as serde::Deserialize>::deserialize(deserializer)?;
            Self::new(value).ok_or_else(|| serde::de::Error::custom(format!("SetViewportParametersDevicePixelRatio must be in (0, : {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.SetViewportResult`
    pub type SetViewportResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.TraverseHistoryParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct TraverseHistoryParameters {
        pub context: BrowsingContext,
        pub delta: crate::JsInt,
    }

    impl serde::Serialize for TraverseHistoryParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            TraverseHistoryParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for TraverseHistoryParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            TraverseHistoryParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.TraverseHistoryResult`
    pub type TraverseHistoryResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.UserPromptClosedParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct UserPromptClosedParameters {
        pub context: BrowsingContext,
        pub accepted: bool,
        pub r#type: UserPromptType,
        #[serde(rename = "userContext", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_context: Option<crate::browser::UserContext>,
        #[serde(rename = "userText", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_text: Option<String>,
    }

    impl serde::Serialize for UserPromptClosedParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            UserPromptClosedParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for UserPromptClosedParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            UserPromptClosedParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.UserPromptOpenedParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct UserPromptOpenedParameters {
        pub context: BrowsingContext,
        pub handler: crate::session::UserPromptHandlerType,
        pub message: String,
        pub r#type: UserPromptType,
        #[serde(rename = "userContext", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_context: Option<crate::browser::UserContext>,
        #[serde(rename = "defaultValue", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub default_value: Option<String>,
    }

    impl serde::Serialize for UserPromptOpenedParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            UserPromptOpenedParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for UserPromptOpenedParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            UserPromptOpenedParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.UserPromptType`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum UserPromptType {
        #[serde(rename = "alert")]
        Alert,
        #[serde(rename = "beforeunload")]
        Beforeunload,
        #[serde(rename = "confirm")]
        Confirm,
        #[serde(rename = "prompt")]
        Prompt,
    }

    impl UserPromptType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Alert => "alert",
                Self::Beforeunload => "beforeunload",
                Self::Confirm => "confirm",
                Self::Prompt => "prompt",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.Viewport`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct Viewport {
        pub width: crate::JsUint,
        pub height: crate::JsUint,
    }

    impl serde::Serialize for Viewport {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            Viewport::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for Viewport {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            Viewport::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.XPathLocator`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct XPathLocator {
        pub r#type: XPathLocatorType,
        pub value: String,
    }

    impl serde::Serialize for XPathLocator {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            XPathLocator::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for XPathLocator {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            XPathLocator::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.XPathLocator#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum XPathLocatorType {
        #[serde(rename = "xpath")]
        Xpath,
    }

    impl XPathLocatorType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Xpath => "xpath",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.activate`
    #[derive(Clone, Copy, Debug)]
    pub struct Activate;

    impl crate::Method for Activate {
        const NAME: &'static str = "browsingContext.activate";
        type Params = ActivateParameters;
        type Result = ActivateResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.captureScreenshot`
    #[derive(Clone, Copy, Debug)]
    pub struct CaptureScreenshot;

    impl crate::Method for CaptureScreenshot {
        const NAME: &'static str = "browsingContext.captureScreenshot";
        type Params = CaptureScreenshotParameters;
        type Result = CaptureScreenshotResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.close`
    #[derive(Clone, Copy, Debug)]
    pub struct Close;

    impl crate::Method for Close {
        const NAME: &'static str = "browsingContext.close";
        type Params = CloseParameters;
        type Result = CloseResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.create`
    #[derive(Clone, Copy, Debug)]
    pub struct Create;

    impl crate::Method for Create {
        const NAME: &'static str = "browsingContext.create";
        type Params = CreateParameters;
        type Result = CreateResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.getTree`
    #[derive(Clone, Copy, Debug)]
    pub struct GetTree;

    impl crate::Method for GetTree {
        const NAME: &'static str = "browsingContext.getTree";
        type Params = GetTreeParameters;
        type Result = GetTreeResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.handleUserPrompt`
    #[derive(Clone, Copy, Debug)]
    pub struct HandleUserPrompt;

    impl crate::Method for HandleUserPrompt {
        const NAME: &'static str = "browsingContext.handleUserPrompt";
        type Params = HandleUserPromptParameters;
        type Result = HandleUserPromptResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.locateNodes`
    #[derive(Clone, Copy, Debug)]
    pub struct LocateNodes;

    impl crate::Method for LocateNodes {
        const NAME: &'static str = "browsingContext.locateNodes";
        type Params = LocateNodesParameters;
        type Result = LocateNodesResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.navigate`
    #[derive(Clone, Copy, Debug)]
    pub struct Navigate;

    impl crate::Method for Navigate {
        const NAME: &'static str = "browsingContext.navigate";
        type Params = NavigateParameters;
        type Result = NavigateResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.reload`
    #[derive(Clone, Copy, Debug)]
    pub struct Reload;

    impl crate::Method for Reload {
        const NAME: &'static str = "browsingContext.reload";
        type Params = ReloadParameters;
        type Result = ReloadResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.setBypassCSP`
    #[derive(Clone, Copy, Debug)]
    pub struct SetBypassCsp;

    impl crate::Method for SetBypassCsp {
        const NAME: &'static str = "browsingContext.setBypassCSP";
        type Params = SetBypassCspParameters;
        type Result = SetBypassCspResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.setViewport`
    #[derive(Clone, Copy, Debug)]
    pub struct SetViewport;

    impl crate::Method for SetViewport {
        const NAME: &'static str = "browsingContext.setViewport";
        type Params = SetViewportParameters;
        type Result = SetViewportResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.traverseHistory`
    #[derive(Clone, Copy, Debug)]
    pub struct TraverseHistory;

    impl crate::Method for TraverseHistory {
        const NAME: &'static str = "browsingContext.traverseHistory";
        type Params = TraverseHistoryParameters;
        type Result = TraverseHistoryResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.contextCreated`
    #[derive(Clone, Copy, Debug)]
    pub struct ContextCreated;

    impl crate::EventMethod for ContextCreated {
        const METHOD: &'static str = "browsingContext.contextCreated";
        type Params = ContextCreatedParameters;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.contextDestroyed`
    #[derive(Clone, Copy, Debug)]
    pub struct ContextDestroyed;

    impl crate::EventMethod for ContextDestroyed {
        const METHOD: &'static str = "browsingContext.contextDestroyed";
        type Params = Info;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.domContentLoaded`
    #[derive(Clone, Copy, Debug)]
    pub struct DomContentLoaded;

    impl crate::EventMethod for DomContentLoaded {
        const METHOD: &'static str = "browsingContext.domContentLoaded";
        type Params = NavigationInfo;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.downloadEnd`
    #[derive(Clone, Copy, Debug)]
    pub struct DownloadEnd;

    impl crate::EventMethod for DownloadEnd {
        const METHOD: &'static str = "browsingContext.downloadEnd";
        type Params = DownloadEndParams;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.downloadWillBegin`
    #[derive(Clone, Copy, Debug)]
    pub struct DownloadWillBegin;

    impl crate::EventMethod for DownloadWillBegin {
        const METHOD: &'static str = "browsingContext.downloadWillBegin";
        type Params = DownloadWillBeginParams;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.fragmentNavigated`
    #[derive(Clone, Copy, Debug)]
    pub struct FragmentNavigated;

    impl crate::EventMethod for FragmentNavigated {
        const METHOD: &'static str = "browsingContext.fragmentNavigated";
        type Params = NavigationInfo;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.historyUpdated`
    #[derive(Clone, Copy, Debug)]
    pub struct HistoryUpdated;

    impl crate::EventMethod for HistoryUpdated {
        const METHOD: &'static str = "browsingContext.historyUpdated";
        type Params = HistoryUpdatedParameters;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.load`
    #[derive(Clone, Copy, Debug)]
    pub struct Load;

    impl crate::EventMethod for Load {
        const METHOD: &'static str = "browsingContext.load";
        type Params = NavigationInfo;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.navigationAborted`
    #[derive(Clone, Copy, Debug)]
    pub struct NavigationAborted;

    impl crate::EventMethod for NavigationAborted {
        const METHOD: &'static str = "browsingContext.navigationAborted";
        type Params = NavigationInfo;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.navigationCommitted`
    #[derive(Clone, Copy, Debug)]
    pub struct NavigationCommitted;

    impl crate::EventMethod for NavigationCommitted {
        const METHOD: &'static str = "browsingContext.navigationCommitted";
        type Params = NavigationInfo;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.navigationFailed`
    #[derive(Clone, Copy, Debug)]
    pub struct NavigationFailed;

    impl crate::EventMethod for NavigationFailed {
        const METHOD: &'static str = "browsingContext.navigationFailed";
        type Params = NavigationInfo;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.navigationStarted`
    #[derive(Clone, Copy, Debug)]
    pub struct NavigationStarted;

    impl crate::EventMethod for NavigationStarted {
        const METHOD: &'static str = "browsingContext.navigationStarted";
        type Params = NavigationInfo;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.userPromptClosed`
    #[derive(Clone, Copy, Debug)]
    pub struct UserPromptClosed;

    impl crate::EventMethod for UserPromptClosed {
        const METHOD: &'static str = "browsingContext.userPromptClosed";
        type Params = UserPromptClosedParameters;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.userPromptOpened`
    #[derive(Clone, Copy, Debug)]
    pub struct UserPromptOpened;

    impl crate::EventMethod for UserPromptOpened {
        const METHOD: &'static str = "browsingContext.userPromptOpened";
        type Params = UserPromptOpenedParameters;
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.activate`
        Activate(ActivateParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.captureScreenshot`
        CaptureScreenshot(CaptureScreenshotParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.close`
        Close(CloseParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.create`
        Create(CreateParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.getTree`
        GetTree(GetTreeParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.handleUserPrompt`
        HandleUserPrompt(HandleUserPromptParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.locateNodes`
        LocateNodes(LocateNodesParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.navigate`
        Navigate(NavigateParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.reload`
        Reload(ReloadParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.setBypassCSP`
        SetBypassCsp(SetBypassCspParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.setViewport`
        SetViewport(SetViewportParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-browsingContext> — `browsingContext.traverseHistory`
        TraverseHistory(TraverseHistoryParameters),
    }

    impl Command {
        pub(crate) fn parse(method: &str, params: serde_json::Value) -> core::result::Result<Self, crate::CommandError> {
            match method {
                "browsingContext.activate" => serde_json::from_value(params).map(Self::Activate).map_err(crate::CommandError::InvalidParams),
                "browsingContext.captureScreenshot" => serde_json::from_value(params).map(Self::CaptureScreenshot).map_err(crate::CommandError::InvalidParams),
                "browsingContext.close" => serde_json::from_value(params).map(Self::Close).map_err(crate::CommandError::InvalidParams),
                "browsingContext.create" => serde_json::from_value(params).map(Self::Create).map_err(crate::CommandError::InvalidParams),
                "browsingContext.getTree" => serde_json::from_value(params).map(Self::GetTree).map_err(crate::CommandError::InvalidParams),
                "browsingContext.handleUserPrompt" => serde_json::from_value(params).map(Self::HandleUserPrompt).map_err(crate::CommandError::InvalidParams),
                "browsingContext.locateNodes" => serde_json::from_value(params).map(Self::LocateNodes).map_err(crate::CommandError::InvalidParams),
                "browsingContext.navigate" => serde_json::from_value(params).map(Self::Navigate).map_err(crate::CommandError::InvalidParams),
                "browsingContext.reload" => serde_json::from_value(params).map(Self::Reload).map_err(crate::CommandError::InvalidParams),
                "browsingContext.setBypassCSP" => serde_json::from_value(params).map(Self::SetBypassCsp).map_err(crate::CommandError::InvalidParams),
                "browsingContext.setViewport" => serde_json::from_value(params).map(Self::SetViewport).map_err(crate::CommandError::InvalidParams),
                "browsingContext.traverseHistory" => serde_json::from_value(params).map(Self::TraverseHistory).map_err(crate::CommandError::InvalidParams),
                _ => Err(crate::CommandError::UnknownCommand),
            }
        }
    }
}

#[rustfmt::skip]
pub mod emulation {
    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.ForcedColorsModeTheme`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ForcedColorsModeTheme {
        #[serde(rename = "light")]
        Light,
        #[serde(rename = "dark")]
        Dark,
    }

    impl ForcedColorsModeTheme {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Light => "light",
                Self::Dark => "dark",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.GeolocationCoordinates`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct GeolocationCoordinates {
        pub latitude: GeolocationCoordinatesLatitude,
        pub longitude: GeolocationCoordinatesLongitude,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub accuracy: Option<GeolocationCoordinatesAccuracy>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub altitude: Option<crate::Nullable<f64>>,
        #[serde(rename = "altitudeAccuracy", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub altitude_accuracy: Option<crate::Nullable<GeolocationCoordinatesAltitudeAccuracy>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub heading: Option<crate::Nullable<GeolocationCoordinatesHeading>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub speed: Option<crate::Nullable<GeolocationCoordinatesSpeed>>,
    }

    impl serde::Serialize for GeolocationCoordinates {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            GeolocationCoordinates::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for GeolocationCoordinates {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            GeolocationCoordinates::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.GeolocationCoordinates#Accuracy`
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct GeolocationCoordinatesAccuracy(f64);

    impl GeolocationCoordinatesAccuracy {
        pub const MIN: f64 = 0.0;

        #[must_use]
        pub fn new(value: f64) -> Option<Self> {
            if value >= Self::MIN {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn get(self) -> f64 {
            self.0
        }
    }

    impl serde::Serialize for GeolocationCoordinatesAccuracy {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for GeolocationCoordinatesAccuracy {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <f64 as serde::Deserialize>::deserialize(deserializer)?;
            Self::new(value).ok_or_else(|| serde::de::Error::custom(format!("GeolocationCoordinatesAccuracy must be in [0, : {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.GeolocationCoordinates#AltitudeAccuracy`
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct GeolocationCoordinatesAltitudeAccuracy(f64);

    impl GeolocationCoordinatesAltitudeAccuracy {
        pub const MIN: f64 = 0.0;

        #[must_use]
        pub fn new(value: f64) -> Option<Self> {
            if value >= Self::MIN {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn get(self) -> f64 {
            self.0
        }
    }

    impl serde::Serialize for GeolocationCoordinatesAltitudeAccuracy {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for GeolocationCoordinatesAltitudeAccuracy {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <f64 as serde::Deserialize>::deserialize(deserializer)?;
            Self::new(value).ok_or_else(|| serde::de::Error::custom(format!("GeolocationCoordinatesAltitudeAccuracy must be in [0, : {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.GeolocationCoordinates#Heading`
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct GeolocationCoordinatesHeading(f64);

    impl GeolocationCoordinatesHeading {
        pub const MIN: f64 = 0.0;
        pub const MAX: f64 = 360.0;

        #[must_use]
        pub fn new(value: f64) -> Option<Self> {
            if (Self::MIN..Self::MAX).contains(&value) {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn get(self) -> f64 {
            self.0
        }
    }

    impl serde::Serialize for GeolocationCoordinatesHeading {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for GeolocationCoordinatesHeading {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <f64 as serde::Deserialize>::deserialize(deserializer)?;
            Self::new(value).ok_or_else(|| serde::de::Error::custom(format!("GeolocationCoordinatesHeading must be in [0, 360): {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.GeolocationCoordinates#Latitude`
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct GeolocationCoordinatesLatitude(f64);

    impl GeolocationCoordinatesLatitude {
        pub const MIN: f64 = -90.0;
        pub const MAX: f64 = 90.0;

        #[must_use]
        pub fn new(value: f64) -> Option<Self> {
            if (Self::MIN..=Self::MAX).contains(&value) {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn get(self) -> f64 {
            self.0
        }
    }

    impl serde::Serialize for GeolocationCoordinatesLatitude {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for GeolocationCoordinatesLatitude {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <f64 as serde::Deserialize>::deserialize(deserializer)?;
            Self::new(value).ok_or_else(|| serde::de::Error::custom(format!("GeolocationCoordinatesLatitude must be in [-90, 90]: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.GeolocationCoordinates#Longitude`
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct GeolocationCoordinatesLongitude(f64);

    impl GeolocationCoordinatesLongitude {
        pub const MIN: f64 = -180.0;
        pub const MAX: f64 = 180.0;

        #[must_use]
        pub fn new(value: f64) -> Option<Self> {
            if (Self::MIN..=Self::MAX).contains(&value) {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn get(self) -> f64 {
            self.0
        }
    }

    impl serde::Serialize for GeolocationCoordinatesLongitude {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for GeolocationCoordinatesLongitude {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <f64 as serde::Deserialize>::deserialize(deserializer)?;
            Self::new(value).ok_or_else(|| serde::de::Error::custom(format!("GeolocationCoordinatesLongitude must be in [-180, 180]: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.GeolocationCoordinates#Speed`
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct GeolocationCoordinatesSpeed(f64);

    impl GeolocationCoordinatesSpeed {
        pub const MIN: f64 = 0.0;

        #[must_use]
        pub fn new(value: f64) -> Option<Self> {
            if value >= Self::MIN {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn get(self) -> f64 {
            self.0
        }
    }

    impl serde::Serialize for GeolocationCoordinatesSpeed {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for GeolocationCoordinatesSpeed {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <f64 as serde::Deserialize>::deserialize(deserializer)?;
            Self::new(value).ok_or_else(|| serde::de::Error::custom(format!("GeolocationCoordinatesSpeed must be in [0, : {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.GeolocationPositionError`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct GeolocationPositionError {
        pub r#type: GeolocationPositionErrorType,
    }

    impl serde::Serialize for GeolocationPositionError {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            GeolocationPositionError::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for GeolocationPositionError {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            GeolocationPositionError::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.GeolocationPositionError#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum GeolocationPositionErrorType {
        #[serde(rename = "positionUnavailable")]
        PositionUnavailable,
    }

    impl GeolocationPositionErrorType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::PositionUnavailable => "positionUnavailable",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures`
    #[derive(Clone, Debug, Default, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self", deny_unknown_fields)]
    pub struct MediaFeatures {
        #[serde(rename = "any-hover", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub any_hover: Option<crate::Nullable<MediaFeaturesAnyHover>>,
        #[serde(rename = "any-pointer", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub any_pointer: Option<crate::Nullable<MediaFeaturesAnyPointer>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub color: Option<crate::Nullable<crate::JsUint>>,
        #[serde(rename = "color-gamut", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub color_gamut: Option<crate::Nullable<MediaFeaturesColorGamut>>,
        #[serde(rename = "color-index", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub color_index: Option<crate::Nullable<crate::JsUint>>,
        #[serde(rename = "display-mode", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub display_mode: Option<crate::Nullable<MediaFeaturesDisplayMode>>,
        #[serde(rename = "dynamic-range", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub dynamic_range: Option<crate::Nullable<MediaFeaturesDynamicRange>>,
        #[serde(rename = "environment-blending", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub environment_blending: Option<crate::Nullable<MediaFeaturesEnvironmentBlending>>,
        #[serde(rename = "forced-colors", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub forced_colors: Option<crate::Nullable<MediaFeaturesForcedColors>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub grid: Option<crate::Nullable<MediaFeaturesGrid>>,
        #[serde(rename = "horizontal-viewport-segments", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub horizontal_viewport_segments: Option<crate::Nullable<crate::JsUint>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub hover: Option<crate::Nullable<MediaFeaturesHover>>,
        #[serde(rename = "inverted-colors", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub inverted_colors: Option<crate::Nullable<MediaFeaturesInvertedColors>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub monochrome: Option<crate::Nullable<crate::JsUint>>,
        #[serde(rename = "nav-controls", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub nav_controls: Option<crate::Nullable<MediaFeaturesNavControls>>,
        #[serde(rename = "overflow-block", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub overflow_block: Option<crate::Nullable<MediaFeaturesOverflowBlock>>,
        #[serde(rename = "overflow-inline", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub overflow_inline: Option<crate::Nullable<MediaFeaturesOverflowInline>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub pointer: Option<crate::Nullable<MediaFeaturesPointer>>,
        #[serde(rename = "prefers-color-scheme", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub prefers_color_scheme: Option<crate::Nullable<MediaFeaturesPrefersColorScheme>>,
        #[serde(rename = "prefers-contrast", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub prefers_contrast: Option<crate::Nullable<MediaFeaturesPrefersContrast>>,
        #[serde(rename = "prefers-reduced-data", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub prefers_reduced_data: Option<crate::Nullable<MediaFeaturesPrefersReducedData>>,
        #[serde(rename = "prefers-reduced-motion", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub prefers_reduced_motion: Option<crate::Nullable<MediaFeaturesPrefersReducedMotion>>,
        #[serde(rename = "prefers-reduced-transparency", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub prefers_reduced_transparency: Option<crate::Nullable<MediaFeaturesPrefersReducedTransparency>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub scan: Option<crate::Nullable<MediaFeaturesScan>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub scripting: Option<crate::Nullable<MediaFeaturesScripting>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub update: Option<crate::Nullable<MediaFeaturesUpdate>>,
        #[serde(rename = "vertical-viewport-segments", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub vertical_viewport_segments: Option<crate::Nullable<crate::JsUint>>,
        #[serde(rename = "video-color-gamut", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub video_color_gamut: Option<crate::Nullable<MediaFeaturesVideoColorGamut>>,
        #[serde(rename = "video-dynamic-range", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub video_dynamic_range: Option<crate::Nullable<MediaFeaturesVideoDynamicRange>>,
    }

    impl serde::Serialize for MediaFeatures {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            MediaFeatures::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for MediaFeatures {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            MediaFeatures::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Any-hover`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesAnyHover {
        #[serde(rename = "none")]
        None,
        #[serde(rename = "hover")]
        Hover,
    }

    impl MediaFeaturesAnyHover {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::None => "none",
                Self::Hover => "hover",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Any-pointer`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesAnyPointer {
        #[serde(rename = "none")]
        None,
        #[serde(rename = "coarse")]
        Coarse,
        #[serde(rename = "fine")]
        Fine,
    }

    impl MediaFeaturesAnyPointer {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::None => "none",
                Self::Coarse => "coarse",
                Self::Fine => "fine",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Color-gamut`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesColorGamut {
        #[serde(rename = "srgb")]
        Srgb,
        #[serde(rename = "p3")]
        P3,
        #[serde(rename = "rec2020")]
        Rec2020,
    }

    impl MediaFeaturesColorGamut {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Srgb => "srgb",
                Self::P3 => "p3",
                Self::Rec2020 => "rec2020",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Display-mode`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesDisplayMode {
        #[serde(rename = "fullscreen")]
        Fullscreen,
        #[serde(rename = "standalone")]
        Standalone,
        #[serde(rename = "minimal-ui")]
        MinimalUi,
        #[serde(rename = "browser")]
        Browser,
        #[serde(rename = "picture-in-picture")]
        PictureInPicture,
    }

    impl MediaFeaturesDisplayMode {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Fullscreen => "fullscreen",
                Self::Standalone => "standalone",
                Self::MinimalUi => "minimal-ui",
                Self::Browser => "browser",
                Self::PictureInPicture => "picture-in-picture",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Dynamic-range`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesDynamicRange {
        #[serde(rename = "standard")]
        Standard,
        #[serde(rename = "high")]
        High,
    }

    impl MediaFeaturesDynamicRange {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Standard => "standard",
                Self::High => "high",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Environment-blending`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesEnvironmentBlending {
        #[serde(rename = "opaque")]
        Opaque,
        #[serde(rename = "additive")]
        Additive,
        #[serde(rename = "subtractive")]
        Subtractive,
    }

    impl MediaFeaturesEnvironmentBlending {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Opaque => "opaque",
                Self::Additive => "additive",
                Self::Subtractive => "subtractive",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Forced-colors`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesForcedColors {
        #[serde(rename = "none")]
        None,
        #[serde(rename = "active")]
        Active,
    }

    impl MediaFeaturesForcedColors {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::None => "none",
                Self::Active => "active",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Grid`
    #[derive(Clone, Debug, PartialEq)]
    pub enum MediaFeaturesGrid {
        V0,
        V1,
    }

    impl serde::Serialize for MediaFeaturesGrid {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::V0 => serializer.serialize_f64(0.0),
                Self::V1 => serializer.serialize_f64(1.0),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for MediaFeaturesGrid {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            if value == serde_json::json!(0) {
                return Ok(Self::V0);
            }
            if value == serde_json::json!(1) {
                return Ok(Self::V1);
            }
            Err(serde::de::Error::custom(format!("MediaFeaturesGrid is not one of its literals: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Hover`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesHover {
        #[serde(rename = "none")]
        None,
        #[serde(rename = "hover")]
        Hover,
    }

    impl MediaFeaturesHover {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::None => "none",
                Self::Hover => "hover",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Inverted-colors`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesInvertedColors {
        #[serde(rename = "none")]
        None,
        #[serde(rename = "inverted")]
        Inverted,
    }

    impl MediaFeaturesInvertedColors {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::None => "none",
                Self::Inverted => "inverted",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Nav-controls`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesNavControls {
        #[serde(rename = "none")]
        None,
        #[serde(rename = "back")]
        Back,
    }

    impl MediaFeaturesNavControls {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::None => "none",
                Self::Back => "back",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Overflow-block`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesOverflowBlock {
        #[serde(rename = "none")]
        None,
        #[serde(rename = "scroll")]
        Scroll,
        #[serde(rename = "optional-paged")]
        OptionalPaged,
        #[serde(rename = "paged")]
        Paged,
    }

    impl MediaFeaturesOverflowBlock {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::None => "none",
                Self::Scroll => "scroll",
                Self::OptionalPaged => "optional-paged",
                Self::Paged => "paged",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Overflow-inline`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesOverflowInline {
        #[serde(rename = "none")]
        None,
        #[serde(rename = "scroll")]
        Scroll,
    }

    impl MediaFeaturesOverflowInline {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::None => "none",
                Self::Scroll => "scroll",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Pointer`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesPointer {
        #[serde(rename = "none")]
        None,
        #[serde(rename = "coarse")]
        Coarse,
        #[serde(rename = "fine")]
        Fine,
    }

    impl MediaFeaturesPointer {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::None => "none",
                Self::Coarse => "coarse",
                Self::Fine => "fine",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Prefers-color-scheme`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesPrefersColorScheme {
        #[serde(rename = "light")]
        Light,
        #[serde(rename = "dark")]
        Dark,
    }

    impl MediaFeaturesPrefersColorScheme {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Light => "light",
                Self::Dark => "dark",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Prefers-contrast`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesPrefersContrast {
        #[serde(rename = "no-preference")]
        NoPreference,
        #[serde(rename = "more")]
        More,
        #[serde(rename = "less")]
        Less,
        #[serde(rename = "custom")]
        Custom,
    }

    impl MediaFeaturesPrefersContrast {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::NoPreference => "no-preference",
                Self::More => "more",
                Self::Less => "less",
                Self::Custom => "custom",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Prefers-reduced-data`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesPrefersReducedData {
        #[serde(rename = "no-preference")]
        NoPreference,
        #[serde(rename = "reduce")]
        Reduce,
    }

    impl MediaFeaturesPrefersReducedData {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::NoPreference => "no-preference",
                Self::Reduce => "reduce",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Prefers-reduced-motion`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesPrefersReducedMotion {
        #[serde(rename = "no-preference")]
        NoPreference,
        #[serde(rename = "reduce")]
        Reduce,
    }

    impl MediaFeaturesPrefersReducedMotion {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::NoPreference => "no-preference",
                Self::Reduce => "reduce",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Prefers-reduced-transparency`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesPrefersReducedTransparency {
        #[serde(rename = "no-preference")]
        NoPreference,
        #[serde(rename = "reduce")]
        Reduce,
    }

    impl MediaFeaturesPrefersReducedTransparency {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::NoPreference => "no-preference",
                Self::Reduce => "reduce",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Scan`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesScan {
        #[serde(rename = "interlace")]
        Interlace,
        #[serde(rename = "progressive")]
        Progressive,
    }

    impl MediaFeaturesScan {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Interlace => "interlace",
                Self::Progressive => "progressive",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Scripting`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesScripting {
        #[serde(rename = "none")]
        None,
        #[serde(rename = "initial-only")]
        InitialOnly,
        #[serde(rename = "enabled")]
        Enabled,
    }

    impl MediaFeaturesScripting {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::None => "none",
                Self::InitialOnly => "initial-only",
                Self::Enabled => "enabled",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Update`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesUpdate {
        #[serde(rename = "none")]
        None,
        #[serde(rename = "slow")]
        Slow,
        #[serde(rename = "fast")]
        Fast,
    }

    impl MediaFeaturesUpdate {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::None => "none",
                Self::Slow => "slow",
                Self::Fast => "fast",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Video-color-gamut`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesVideoColorGamut {
        #[serde(rename = "srgb")]
        Srgb,
        #[serde(rename = "p3")]
        P3,
        #[serde(rename = "rec2020")]
        Rec2020,
    }

    impl MediaFeaturesVideoColorGamut {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Srgb => "srgb",
                Self::P3 => "p3",
                Self::Rec2020 => "rec2020",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.MediaFeatures#Video-dynamic-range`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MediaFeaturesVideoDynamicRange {
        #[serde(rename = "standard")]
        Standard,
        #[serde(rename = "high")]
        High,
    }

    impl MediaFeaturesVideoDynamicRange {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Standard => "standard",
                Self::High => "high",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.NetworkConditions`
    pub type NetworkConditions = NetworkConditionsOffline;

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.NetworkConditionsOffline`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct NetworkConditionsOffline {
        pub r#type: NetworkConditionsOfflineType,
    }

    impl serde::Serialize for NetworkConditionsOffline {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            NetworkConditionsOffline::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for NetworkConditionsOffline {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            NetworkConditionsOffline::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.NetworkConditionsOffline#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum NetworkConditionsOfflineType {
        #[serde(rename = "offline")]
        Offline,
    }

    impl NetworkConditionsOfflineType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Offline => "offline",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.ScreenOrientation`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ScreenOrientation {
        pub natural: ScreenOrientationNatural,
        pub r#type: ScreenOrientationType,
    }

    impl serde::Serialize for ScreenOrientation {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ScreenOrientation::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ScreenOrientation {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ScreenOrientation::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.ScreenOrientationNatural`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ScreenOrientationNatural {
        #[serde(rename = "portrait")]
        Portrait,
        #[serde(rename = "landscape")]
        Landscape,
    }

    impl ScreenOrientationNatural {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Portrait => "portrait",
                Self::Landscape => "landscape",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.ScreenOrientationType`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ScreenOrientationType {
        #[serde(rename = "portrait-primary")]
        PortraitPrimary,
        #[serde(rename = "portrait-secondary")]
        PortraitSecondary,
        #[serde(rename = "landscape-primary")]
        LandscapePrimary,
        #[serde(rename = "landscape-secondary")]
        LandscapeSecondary,
    }

    impl ScreenOrientationType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::PortraitPrimary => "portrait-primary",
                Self::PortraitSecondary => "portrait-secondary",
                Self::LandscapePrimary => "landscape-primary",
                Self::LandscapeSecondary => "landscape-secondary",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetForcedColorsModeThemeOverrideParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetForcedColorsModeThemeOverrideParameters {
        #[serde(deserialize_with = "crate::required")]
        pub theme: crate::Nullable<ForcedColorsModeTheme>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub contexts: Option<crate::NonEmpty<crate::browsing_context::BrowsingContext>>,
        #[serde(rename = "userContexts", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_contexts: Option<crate::NonEmpty<crate::browser::UserContext>>,
    }

    impl serde::Serialize for SetForcedColorsModeThemeOverrideParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetForcedColorsModeThemeOverrideParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetForcedColorsModeThemeOverrideParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetForcedColorsModeThemeOverrideParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetForcedColorsModeThemeOverrideResult`
    pub type SetForcedColorsModeThemeOverrideResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetGeolocationOverrideParameters`
    #[derive(Clone, Debug, PartialEq)]
    pub enum SetGeolocationOverrideParameters {
        Coordinates(SetGeolocationOverrideParametersCoordinates),
        Error(SetGeolocationOverrideParametersError),
    }

    impl serde::Serialize for SetGeolocationOverrideParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::Coordinates(value) => value.serialize(serializer),
                Self::Error(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for SetGeolocationOverrideParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            match (value.get("coordinates").is_some(), value.get("error").is_some()) {
                (true, false) => serde_json::from_value(value).map(Self::Coordinates).map_err(serde::de::Error::custom),
                (false, true) => serde_json::from_value(value).map(Self::Error).map_err(serde::de::Error::custom),
                _ => Err(serde::de::Error::custom(format!("SetGeolocationOverrideParameters needs exactly one of coordinates, error: {value}"))),
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetGeolocationOverrideParameters#coordinates`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetGeolocationOverrideParametersCoordinates {
        #[serde(deserialize_with = "crate::required")]
        pub coordinates: crate::Nullable<GeolocationCoordinates>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub contexts: Option<crate::NonEmpty<crate::browsing_context::BrowsingContext>>,
        #[serde(rename = "userContexts", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_contexts: Option<crate::NonEmpty<crate::browser::UserContext>>,
    }

    impl serde::Serialize for SetGeolocationOverrideParametersCoordinates {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetGeolocationOverrideParametersCoordinates::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetGeolocationOverrideParametersCoordinates {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetGeolocationOverrideParametersCoordinates::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetGeolocationOverrideParameters#error`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetGeolocationOverrideParametersError {
        pub error: GeolocationPositionError,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub contexts: Option<crate::NonEmpty<crate::browsing_context::BrowsingContext>>,
        #[serde(rename = "userContexts", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_contexts: Option<crate::NonEmpty<crate::browser::UserContext>>,
    }

    impl serde::Serialize for SetGeolocationOverrideParametersError {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetGeolocationOverrideParametersError::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetGeolocationOverrideParametersError {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetGeolocationOverrideParametersError::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetGeolocationOverrideResult`
    pub type SetGeolocationOverrideResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetLocaleOverrideParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetLocaleOverrideParameters {
        #[serde(deserialize_with = "crate::required")]
        pub locale: crate::Nullable<String>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub contexts: Option<crate::NonEmpty<crate::browsing_context::BrowsingContext>>,
        #[serde(rename = "userContexts", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_contexts: Option<crate::NonEmpty<crate::browser::UserContext>>,
    }

    impl serde::Serialize for SetLocaleOverrideParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetLocaleOverrideParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetLocaleOverrideParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetLocaleOverrideParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetLocaleOverrideResult`
    pub type SetLocaleOverrideResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetMediaFeaturesOverrideParameters`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetMediaFeaturesOverrideParameters {
        #[serde(deserialize_with = "crate::required")]
        pub features: crate::Nullable<MediaFeatures>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub contexts: Option<crate::NonEmpty<crate::browsing_context::BrowsingContext>>,
        #[serde(rename = "userContexts", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_contexts: Option<crate::NonEmpty<crate::browser::UserContext>>,
    }

    impl serde::Serialize for SetMediaFeaturesOverrideParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetMediaFeaturesOverrideParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetMediaFeaturesOverrideParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetMediaFeaturesOverrideParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetMediaFeaturesOverrideResult`
    pub type SetMediaFeaturesOverrideResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetNetworkConditionsParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetNetworkConditionsParameters {
        #[serde(rename = "networkConditions", deserialize_with = "crate::required")]
        pub network_conditions: crate::Nullable<NetworkConditions>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub contexts: Option<crate::NonEmpty<crate::browsing_context::BrowsingContext>>,
        #[serde(rename = "userContexts", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_contexts: Option<crate::NonEmpty<crate::browser::UserContext>>,
    }

    impl serde::Serialize for SetNetworkConditionsParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetNetworkConditionsParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetNetworkConditionsParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetNetworkConditionsParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetNetworkConditionsResult`
    pub type SetNetworkConditionsResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetScreenOrientationOverrideParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetScreenOrientationOverrideParameters {
        #[serde(rename = "screenOrientation", deserialize_with = "crate::required")]
        pub screen_orientation: crate::Nullable<ScreenOrientation>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub contexts: Option<crate::NonEmpty<crate::browsing_context::BrowsingContext>>,
        #[serde(rename = "userContexts", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_contexts: Option<crate::NonEmpty<crate::browser::UserContext>>,
    }

    impl serde::Serialize for SetScreenOrientationOverrideParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetScreenOrientationOverrideParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetScreenOrientationOverrideParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetScreenOrientationOverrideParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetScreenOrientationOverrideResult`
    pub type SetScreenOrientationOverrideResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetScriptingEnabledParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetScriptingEnabledParameters {
        #[serde(deserialize_with = "crate::required")]
        pub enabled: crate::Nullable<SetScriptingEnabledParametersEnabled>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub contexts: Option<crate::NonEmpty<crate::browsing_context::BrowsingContext>>,
        #[serde(rename = "userContexts", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_contexts: Option<crate::NonEmpty<crate::browser::UserContext>>,
    }

    impl serde::Serialize for SetScriptingEnabledParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetScriptingEnabledParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetScriptingEnabledParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetScriptingEnabledParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetScriptingEnabledParameters#Enabled`
    #[derive(Clone, Debug, Eq, Hash, PartialEq)]
    pub enum SetScriptingEnabledParametersEnabled {
        False,
    }

    impl serde::Serialize for SetScriptingEnabledParametersEnabled {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::False => serializer.serialize_bool(false),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for SetScriptingEnabledParametersEnabled {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            if value == serde_json::json!(false) {
                return Ok(Self::False);
            }
            Err(serde::de::Error::custom(format!("SetScriptingEnabledParametersEnabled is not one of its literals: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetScriptingEnabledResult`
    pub type SetScriptingEnabledResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetTimezoneOverrideParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetTimezoneOverrideParameters {
        #[serde(deserialize_with = "crate::required")]
        pub timezone: crate::Nullable<String>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub contexts: Option<crate::NonEmpty<crate::browsing_context::BrowsingContext>>,
        #[serde(rename = "userContexts", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_contexts: Option<crate::NonEmpty<crate::browser::UserContext>>,
    }

    impl serde::Serialize for SetTimezoneOverrideParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetTimezoneOverrideParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetTimezoneOverrideParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetTimezoneOverrideParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetTimezoneOverrideResult`
    pub type SetTimezoneOverrideResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetTouchOverrideParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetTouchOverrideParameters {
        #[serde(rename = "maxTouchPoints", deserialize_with = "crate::required")]
        pub max_touch_points: crate::Nullable<SetTouchOverrideParametersMaxTouchPoints>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub contexts: Option<crate::NonEmpty<crate::browsing_context::BrowsingContext>>,
        #[serde(rename = "userContexts", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_contexts: Option<crate::NonEmpty<crate::browser::UserContext>>,
    }

    impl serde::Serialize for SetTouchOverrideParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetTouchOverrideParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetTouchOverrideParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetTouchOverrideParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetTouchOverrideParameters#MaxTouchPoints`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
    pub struct SetTouchOverrideParametersMaxTouchPoints(u64);

    impl SetTouchOverrideParametersMaxTouchPoints {
        pub const MIN: u64 = 1;
        pub const MAX: u64 = 9_007_199_254_740_991;

        #[must_use]
        pub fn new(value: u64) -> Option<Self> {
            if (Self::MIN..=Self::MAX).contains(&value) {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn saturating(value: u64) -> Self {
            Self(value.clamp(Self::MIN, Self::MAX))
        }

        #[must_use]
        pub fn get(self) -> u64 {
            self.0
        }
    }

    impl serde::Serialize for SetTouchOverrideParametersMaxTouchPoints {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetTouchOverrideParametersMaxTouchPoints {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = crate::integer(deserializer)?;
            u64::try_from(value).ok().and_then(Self::new).ok_or_else(|| serde::de::Error::custom(format!("SetTouchOverrideParametersMaxTouchPoints must be in [1, 9007199254740991]: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetTouchOverrideResult`
    pub type SetTouchOverrideResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetUserAgentOverrideParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetUserAgentOverrideParameters {
        #[serde(rename = "userAgent", deserialize_with = "crate::required")]
        pub user_agent: crate::Nullable<String>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub contexts: Option<crate::NonEmpty<crate::browsing_context::BrowsingContext>>,
        #[serde(rename = "userContexts", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_contexts: Option<crate::NonEmpty<crate::browser::UserContext>>,
    }

    impl serde::Serialize for SetUserAgentOverrideParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetUserAgentOverrideParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetUserAgentOverrideParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetUserAgentOverrideParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.SetUserAgentOverrideResult`
    pub type SetUserAgentOverrideResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.setForcedColorsModeThemeOverride`
    #[derive(Clone, Copy, Debug)]
    pub struct SetForcedColorsModeThemeOverride;

    impl crate::Method for SetForcedColorsModeThemeOverride {
        const NAME: &'static str = "emulation.setForcedColorsModeThemeOverride";
        type Params = SetForcedColorsModeThemeOverrideParameters;
        type Result = SetForcedColorsModeThemeOverrideResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.setGeolocationOverride`
    #[derive(Clone, Copy, Debug)]
    pub struct SetGeolocationOverride;

    impl crate::Method for SetGeolocationOverride {
        const NAME: &'static str = "emulation.setGeolocationOverride";
        type Params = SetGeolocationOverrideParameters;
        type Result = SetGeolocationOverrideResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.setLocaleOverride`
    #[derive(Clone, Copy, Debug)]
    pub struct SetLocaleOverride;

    impl crate::Method for SetLocaleOverride {
        const NAME: &'static str = "emulation.setLocaleOverride";
        type Params = SetLocaleOverrideParameters;
        type Result = SetLocaleOverrideResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.setMediaFeaturesOverride`
    #[derive(Clone, Copy, Debug)]
    pub struct SetMediaFeaturesOverride;

    impl crate::Method for SetMediaFeaturesOverride {
        const NAME: &'static str = "emulation.setMediaFeaturesOverride";
        type Params = SetMediaFeaturesOverrideParameters;
        type Result = SetMediaFeaturesOverrideResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.setNetworkConditions`
    #[derive(Clone, Copy, Debug)]
    pub struct SetNetworkConditions;

    impl crate::Method for SetNetworkConditions {
        const NAME: &'static str = "emulation.setNetworkConditions";
        type Params = SetNetworkConditionsParameters;
        type Result = SetNetworkConditionsResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.setScreenOrientationOverride`
    #[derive(Clone, Copy, Debug)]
    pub struct SetScreenOrientationOverride;

    impl crate::Method for SetScreenOrientationOverride {
        const NAME: &'static str = "emulation.setScreenOrientationOverride";
        type Params = SetScreenOrientationOverrideParameters;
        type Result = SetScreenOrientationOverrideResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.setScriptingEnabled`
    #[derive(Clone, Copy, Debug)]
    pub struct SetScriptingEnabled;

    impl crate::Method for SetScriptingEnabled {
        const NAME: &'static str = "emulation.setScriptingEnabled";
        type Params = SetScriptingEnabledParameters;
        type Result = SetScriptingEnabledResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.setTimezoneOverride`
    #[derive(Clone, Copy, Debug)]
    pub struct SetTimezoneOverride;

    impl crate::Method for SetTimezoneOverride {
        const NAME: &'static str = "emulation.setTimezoneOverride";
        type Params = SetTimezoneOverrideParameters;
        type Result = SetTimezoneOverrideResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.setTouchOverride`
    #[derive(Clone, Copy, Debug)]
    pub struct SetTouchOverride;

    impl crate::Method for SetTouchOverride {
        const NAME: &'static str = "emulation.setTouchOverride";
        type Params = SetTouchOverrideParameters;
        type Result = SetTouchOverrideResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.setUserAgentOverride`
    #[derive(Clone, Copy, Debug)]
    pub struct SetUserAgentOverride;

    impl crate::Method for SetUserAgentOverride {
        const NAME: &'static str = "emulation.setUserAgentOverride";
        type Params = SetUserAgentOverrideParameters;
        type Result = SetUserAgentOverrideResult;
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.setForcedColorsModeThemeOverride`
        SetForcedColorsModeThemeOverride(SetForcedColorsModeThemeOverrideParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.setGeolocationOverride`
        SetGeolocationOverride(SetGeolocationOverrideParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.setLocaleOverride`
        SetLocaleOverride(SetLocaleOverrideParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.setMediaFeaturesOverride`
        SetMediaFeaturesOverride(SetMediaFeaturesOverrideParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.setNetworkConditions`
        SetNetworkConditions(SetNetworkConditionsParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.setScreenOrientationOverride`
        SetScreenOrientationOverride(SetScreenOrientationOverrideParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.setScriptingEnabled`
        SetScriptingEnabled(SetScriptingEnabledParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.setTimezoneOverride`
        SetTimezoneOverride(SetTimezoneOverrideParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.setTouchOverride`
        SetTouchOverride(SetTouchOverrideParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-emulation> — `emulation.setUserAgentOverride`
        SetUserAgentOverride(SetUserAgentOverrideParameters),
    }

    impl Command {
        pub(crate) fn parse(method: &str, params: serde_json::Value) -> core::result::Result<Self, crate::CommandError> {
            match method {
                "emulation.setForcedColorsModeThemeOverride" => serde_json::from_value(params).map(Self::SetForcedColorsModeThemeOverride).map_err(crate::CommandError::InvalidParams),
                "emulation.setGeolocationOverride" => serde_json::from_value(params).map(Self::SetGeolocationOverride).map_err(crate::CommandError::InvalidParams),
                "emulation.setLocaleOverride" => serde_json::from_value(params).map(Self::SetLocaleOverride).map_err(crate::CommandError::InvalidParams),
                "emulation.setMediaFeaturesOverride" => serde_json::from_value(params).map(Self::SetMediaFeaturesOverride).map_err(crate::CommandError::InvalidParams),
                "emulation.setNetworkConditions" => serde_json::from_value(params).map(Self::SetNetworkConditions).map_err(crate::CommandError::InvalidParams),
                "emulation.setScreenOrientationOverride" => serde_json::from_value(params).map(Self::SetScreenOrientationOverride).map_err(crate::CommandError::InvalidParams),
                "emulation.setScriptingEnabled" => serde_json::from_value(params).map(Self::SetScriptingEnabled).map_err(crate::CommandError::InvalidParams),
                "emulation.setTimezoneOverride" => serde_json::from_value(params).map(Self::SetTimezoneOverride).map_err(crate::CommandError::InvalidParams),
                "emulation.setTouchOverride" => serde_json::from_value(params).map(Self::SetTouchOverride).map_err(crate::CommandError::InvalidParams),
                "emulation.setUserAgentOverride" => serde_json::from_value(params).map(Self::SetUserAgentOverride).map_err(crate::CommandError::InvalidParams),
                _ => Err(crate::CommandError::UnknownCommand),
            }
        }
    }
}

#[rustfmt::skip]
pub mod input {
    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.ElementOrigin`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ElementOrigin {
        pub r#type: ElementOriginType,
        pub element: crate::script::SharedReference,
    }

    impl serde::Serialize for ElementOrigin {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ElementOrigin::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ElementOrigin {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ElementOrigin::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.ElementOrigin#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ElementOriginType {
        #[serde(rename = "element")]
        Element,
    }

    impl ElementOriginType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Element => "element",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.FileDialogInfo`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct FileDialogInfo {
        pub context: crate::browsing_context::BrowsingContext,
        #[serde(rename = "userContext", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_context: Option<crate::browser::UserContext>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub element: Option<crate::script::SharedReference>,
        pub multiple: bool,
    }

    impl serde::Serialize for FileDialogInfo {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            FileDialogInfo::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for FileDialogInfo {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            FileDialogInfo::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.KeyDownAction`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct KeyDownAction {
        pub r#type: KeyDownActionType,
        pub value: String,
    }

    impl serde::Serialize for KeyDownAction {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            KeyDownAction::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for KeyDownAction {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            KeyDownAction::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.KeyDownAction#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum KeyDownActionType {
        #[serde(rename = "keyDown")]
        KeyDown,
    }

    impl KeyDownActionType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::KeyDown => "keyDown",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.KeySourceAction`
    #[derive(Clone, Debug, Eq, Hash, PartialEq)]
    pub enum KeySourceAction {
        PauseAction(PauseAction),
        KeyDownAction(KeyDownAction),
        KeyUpAction(KeyUpAction),
    }

    impl serde::Serialize for KeySourceAction {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::PauseAction(value) => value.serialize(serializer),
                Self::KeyDownAction(value) => value.serialize(serializer),
                Self::KeyUpAction(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for KeySourceAction {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            match value.get("type").and_then(serde_json::Value::as_str) {
                Some("pause") => serde_json::from_value(value).map(Self::PauseAction).map_err(serde::de::Error::custom),
                Some("keyDown") => serde_json::from_value(value).map(Self::KeyDownAction).map_err(serde::de::Error::custom),
                Some("keyUp") => serde_json::from_value(value).map(Self::KeyUpAction).map_err(serde::de::Error::custom),
                _ => Err(serde::de::Error::custom(format!("KeySourceAction has no variant for {}: {value}", "type"))),
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.KeySourceActions`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct KeySourceActions {
        pub r#type: KeySourceActionsType,
        pub id: String,
        pub actions: Vec<KeySourceAction>,
    }

    impl serde::Serialize for KeySourceActions {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            KeySourceActions::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for KeySourceActions {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            KeySourceActions::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.KeySourceActions#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum KeySourceActionsType {
        #[serde(rename = "key")]
        Key,
    }

    impl KeySourceActionsType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Key => "key",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.KeyUpAction`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct KeyUpAction {
        pub r#type: KeyUpActionType,
        pub value: String,
    }

    impl serde::Serialize for KeyUpAction {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            KeyUpAction::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for KeyUpAction {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            KeyUpAction::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.KeyUpAction#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum KeyUpActionType {
        #[serde(rename = "keyUp")]
        KeyUp,
    }

    impl KeyUpActionType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::KeyUp => "keyUp",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.NoneSourceAction`
    pub type NoneSourceAction = PauseAction;

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.NoneSourceActions`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct NoneSourceActions {
        pub r#type: NoneSourceActionsType,
        pub id: String,
        pub actions: Vec<NoneSourceAction>,
    }

    impl serde::Serialize for NoneSourceActions {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            NoneSourceActions::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for NoneSourceActions {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            NoneSourceActions::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.NoneSourceActions#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum NoneSourceActionsType {
        #[serde(rename = "none")]
        None,
    }

    impl NoneSourceActionsType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::None => "none",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.Origin`
    #[derive(Clone, Debug, PartialEq)]
    pub enum Origin {
        Viewport,
        Pointer,
        ElementOrigin(ElementOrigin),
    }

    impl serde::Serialize for Origin {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::Viewport => serializer.serialize_str("viewport"),
                Self::Pointer => serializer.serialize_str("pointer"),
                Self::ElementOrigin(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for Origin {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            if value == serde_json::json!("viewport") {
                return Ok(Self::Viewport);
            }
            if value == serde_json::json!("pointer") {
                return Ok(Self::Pointer);
            }
            match value.get("type").and_then(serde_json::Value::as_str) {
                Some("element") => serde_json::from_value(value).map(Self::ElementOrigin).map_err(serde::de::Error::custom),
                _ => Err(serde::de::Error::custom(format!("Origin has no variant for {}: {value}", "type"))),
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PauseAction`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct PauseAction {
        pub r#type: PauseActionType,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub duration: Option<crate::JsUint>,
    }

    impl serde::Serialize for PauseAction {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            PauseAction::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PauseAction {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            PauseAction::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PauseAction#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum PauseActionType {
        #[serde(rename = "pause")]
        Pause,
    }

    impl PauseActionType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Pause => "pause",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PerformActionsParameters`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct PerformActionsParameters {
        pub context: crate::browsing_context::BrowsingContext,
        pub actions: Vec<SourceActions>,
    }

    impl serde::Serialize for PerformActionsParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            PerformActionsParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PerformActionsParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            PerformActionsParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PerformActionsResult`
    pub type PerformActionsResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PointerDownAction`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct PointerDownAction {
        pub r#type: PointerDownActionType,
        pub button: crate::JsUint,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub width: Option<crate::JsUint>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub height: Option<crate::JsUint>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub pressure: Option<PointerDownActionPressure>,
        #[serde(rename = "tangentialPressure", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub tangential_pressure: Option<PointerDownActionTangentialPressure>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub twist: Option<PointerDownActionTwist>,
        #[serde(rename = "altitudeAngle", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub altitude_angle: Option<PointerDownActionAltitudeAngle>,
        #[serde(rename = "azimuthAngle", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub azimuth_angle: Option<PointerDownActionAzimuthAngle>,
    }

    impl serde::Serialize for PointerDownAction {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            PointerDownAction::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PointerDownAction {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            PointerDownAction::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PointerDownAction#AltitudeAngle`
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct PointerDownActionAltitudeAngle(f64);

    impl PointerDownActionAltitudeAngle {
        pub const MIN: f64 = 0.0;
        pub const MAX: f64 = core::f64::consts::FRAC_PI_2;

        #[must_use]
        pub fn new(value: f64) -> Option<Self> {
            if (Self::MIN..=Self::MAX).contains(&value) {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn get(self) -> f64 {
            self.0
        }
    }

    impl serde::Serialize for PointerDownActionAltitudeAngle {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PointerDownActionAltitudeAngle {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <f64 as serde::Deserialize>::deserialize(deserializer)?;
            Self::new(value).ok_or_else(|| serde::de::Error::custom(format!("PointerDownActionAltitudeAngle must be in [0, 1.5707963267948966]: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PointerDownAction#AzimuthAngle`
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct PointerDownActionAzimuthAngle(f64);

    impl PointerDownActionAzimuthAngle {
        pub const MIN: f64 = 0.0;
        pub const MAX: f64 = core::f64::consts::TAU;

        #[must_use]
        pub fn new(value: f64) -> Option<Self> {
            if (Self::MIN..=Self::MAX).contains(&value) {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn get(self) -> f64 {
            self.0
        }
    }

    impl serde::Serialize for PointerDownActionAzimuthAngle {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PointerDownActionAzimuthAngle {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <f64 as serde::Deserialize>::deserialize(deserializer)?;
            Self::new(value).ok_or_else(|| serde::de::Error::custom(format!("PointerDownActionAzimuthAngle must be in [0, 6.283185307179586]: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PointerDownAction#Pressure`
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct PointerDownActionPressure(f64);

    impl PointerDownActionPressure {
        pub const MIN: f64 = 0.0;
        pub const MAX: f64 = 1.0;

        #[must_use]
        pub fn new(value: f64) -> Option<Self> {
            if (Self::MIN..=Self::MAX).contains(&value) {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn get(self) -> f64 {
            self.0
        }
    }

    impl serde::Serialize for PointerDownActionPressure {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PointerDownActionPressure {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <f64 as serde::Deserialize>::deserialize(deserializer)?;
            Self::new(value).ok_or_else(|| serde::de::Error::custom(format!("PointerDownActionPressure must be in [0, 1]: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PointerDownAction#TangentialPressure`
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct PointerDownActionTangentialPressure(f64);

    impl PointerDownActionTangentialPressure {
        pub const MIN: f64 = -1.0;
        pub const MAX: f64 = 1.0;

        #[must_use]
        pub fn new(value: f64) -> Option<Self> {
            if (Self::MIN..=Self::MAX).contains(&value) {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn get(self) -> f64 {
            self.0
        }
    }

    impl serde::Serialize for PointerDownActionTangentialPressure {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PointerDownActionTangentialPressure {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <f64 as serde::Deserialize>::deserialize(deserializer)?;
            Self::new(value).ok_or_else(|| serde::de::Error::custom(format!("PointerDownActionTangentialPressure must be in [-1, 1]: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PointerDownAction#Twist`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
    pub struct PointerDownActionTwist(u64);

    impl PointerDownActionTwist {
        pub const MIN: u64 = 0;
        pub const MAX: u64 = 359;

        #[must_use]
        pub fn new(value: u64) -> Option<Self> {
            if value <= Self::MAX {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn saturating(value: u64) -> Self {
            Self(value.min(Self::MAX))
        }

        #[must_use]
        pub fn get(self) -> u64 {
            self.0
        }
    }

    impl serde::Serialize for PointerDownActionTwist {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PointerDownActionTwist {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = crate::integer(deserializer)?;
            u64::try_from(value).ok().and_then(Self::new).ok_or_else(|| serde::de::Error::custom(format!("PointerDownActionTwist must be in [0, 359]: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PointerDownAction#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum PointerDownActionType {
        #[serde(rename = "pointerDown")]
        PointerDown,
    }

    impl PointerDownActionType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::PointerDown => "pointerDown",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PointerMoveAction`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct PointerMoveAction {
        pub r#type: PointerMoveActionType,
        pub x: f64,
        pub y: f64,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub duration: Option<crate::JsUint>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub origin: Option<Origin>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub width: Option<crate::JsUint>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub height: Option<crate::JsUint>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub pressure: Option<PointerMoveActionPressure>,
        #[serde(rename = "tangentialPressure", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub tangential_pressure: Option<PointerMoveActionTangentialPressure>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub twist: Option<PointerMoveActionTwist>,
        #[serde(rename = "altitudeAngle", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub altitude_angle: Option<PointerMoveActionAltitudeAngle>,
        #[serde(rename = "azimuthAngle", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub azimuth_angle: Option<PointerMoveActionAzimuthAngle>,
    }

    impl serde::Serialize for PointerMoveAction {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            PointerMoveAction::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PointerMoveAction {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            PointerMoveAction::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PointerMoveAction#AltitudeAngle`
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct PointerMoveActionAltitudeAngle(f64);

    impl PointerMoveActionAltitudeAngle {
        pub const MIN: f64 = 0.0;
        pub const MAX: f64 = core::f64::consts::FRAC_PI_2;

        #[must_use]
        pub fn new(value: f64) -> Option<Self> {
            if (Self::MIN..=Self::MAX).contains(&value) {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn get(self) -> f64 {
            self.0
        }
    }

    impl serde::Serialize for PointerMoveActionAltitudeAngle {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PointerMoveActionAltitudeAngle {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <f64 as serde::Deserialize>::deserialize(deserializer)?;
            Self::new(value).ok_or_else(|| serde::de::Error::custom(format!("PointerMoveActionAltitudeAngle must be in [0, 1.5707963267948966]: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PointerMoveAction#AzimuthAngle`
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct PointerMoveActionAzimuthAngle(f64);

    impl PointerMoveActionAzimuthAngle {
        pub const MIN: f64 = 0.0;
        pub const MAX: f64 = core::f64::consts::TAU;

        #[must_use]
        pub fn new(value: f64) -> Option<Self> {
            if (Self::MIN..=Self::MAX).contains(&value) {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn get(self) -> f64 {
            self.0
        }
    }

    impl serde::Serialize for PointerMoveActionAzimuthAngle {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PointerMoveActionAzimuthAngle {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <f64 as serde::Deserialize>::deserialize(deserializer)?;
            Self::new(value).ok_or_else(|| serde::de::Error::custom(format!("PointerMoveActionAzimuthAngle must be in [0, 6.283185307179586]: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PointerMoveAction#Pressure`
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct PointerMoveActionPressure(f64);

    impl PointerMoveActionPressure {
        pub const MIN: f64 = 0.0;
        pub const MAX: f64 = 1.0;

        #[must_use]
        pub fn new(value: f64) -> Option<Self> {
            if (Self::MIN..=Self::MAX).contains(&value) {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn get(self) -> f64 {
            self.0
        }
    }

    impl serde::Serialize for PointerMoveActionPressure {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PointerMoveActionPressure {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <f64 as serde::Deserialize>::deserialize(deserializer)?;
            Self::new(value).ok_or_else(|| serde::de::Error::custom(format!("PointerMoveActionPressure must be in [0, 1]: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PointerMoveAction#TangentialPressure`
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct PointerMoveActionTangentialPressure(f64);

    impl PointerMoveActionTangentialPressure {
        pub const MIN: f64 = -1.0;
        pub const MAX: f64 = 1.0;

        #[must_use]
        pub fn new(value: f64) -> Option<Self> {
            if (Self::MIN..=Self::MAX).contains(&value) {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn get(self) -> f64 {
            self.0
        }
    }

    impl serde::Serialize for PointerMoveActionTangentialPressure {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PointerMoveActionTangentialPressure {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <f64 as serde::Deserialize>::deserialize(deserializer)?;
            Self::new(value).ok_or_else(|| serde::de::Error::custom(format!("PointerMoveActionTangentialPressure must be in [-1, 1]: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PointerMoveAction#Twist`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
    pub struct PointerMoveActionTwist(u64);

    impl PointerMoveActionTwist {
        pub const MIN: u64 = 0;
        pub const MAX: u64 = 359;

        #[must_use]
        pub fn new(value: u64) -> Option<Self> {
            if value <= Self::MAX {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn saturating(value: u64) -> Self {
            Self(value.min(Self::MAX))
        }

        #[must_use]
        pub fn get(self) -> u64 {
            self.0
        }
    }

    impl serde::Serialize for PointerMoveActionTwist {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PointerMoveActionTwist {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = crate::integer(deserializer)?;
            u64::try_from(value).ok().and_then(Self::new).ok_or_else(|| serde::de::Error::custom(format!("PointerMoveActionTwist must be in [0, 359]: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PointerMoveAction#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum PointerMoveActionType {
        #[serde(rename = "pointerMove")]
        PointerMove,
    }

    impl PointerMoveActionType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::PointerMove => "pointerMove",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PointerParameters`
    #[derive(Clone, Debug, Default, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct PointerParameters {
        #[serde(rename = "pointerType", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub pointer_type: Option<PointerType>,
    }

    impl serde::Serialize for PointerParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            PointerParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PointerParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            PointerParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PointerSourceAction`
    #[derive(Clone, Debug, PartialEq)]
    pub enum PointerSourceAction {
        PauseAction(PauseAction),
        PointerDownAction(PointerDownAction),
        PointerUpAction(PointerUpAction),
        PointerMoveAction(PointerMoveAction),
    }

    impl serde::Serialize for PointerSourceAction {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::PauseAction(value) => value.serialize(serializer),
                Self::PointerDownAction(value) => value.serialize(serializer),
                Self::PointerUpAction(value) => value.serialize(serializer),
                Self::PointerMoveAction(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for PointerSourceAction {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            match value.get("type").and_then(serde_json::Value::as_str) {
                Some("pause") => serde_json::from_value(value).map(Self::PauseAction).map_err(serde::de::Error::custom),
                Some("pointerDown") => serde_json::from_value(value).map(Self::PointerDownAction).map_err(serde::de::Error::custom),
                Some("pointerUp") => serde_json::from_value(value).map(Self::PointerUpAction).map_err(serde::de::Error::custom),
                Some("pointerMove") => serde_json::from_value(value).map(Self::PointerMoveAction).map_err(serde::de::Error::custom),
                _ => Err(serde::de::Error::custom(format!("PointerSourceAction has no variant for {}: {value}", "type"))),
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PointerSourceActions`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct PointerSourceActions {
        pub r#type: PointerSourceActionsType,
        pub id: String,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub parameters: Option<PointerParameters>,
        pub actions: Vec<PointerSourceAction>,
    }

    impl serde::Serialize for PointerSourceActions {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            PointerSourceActions::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PointerSourceActions {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            PointerSourceActions::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PointerSourceActions#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum PointerSourceActionsType {
        #[serde(rename = "pointer")]
        Pointer,
    }

    impl PointerSourceActionsType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Pointer => "pointer",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PointerType`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum PointerType {
        #[serde(rename = "mouse")]
        Mouse,
        #[serde(rename = "pen")]
        Pen,
        #[serde(rename = "touch")]
        Touch,
    }

    impl PointerType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Mouse => "mouse",
                Self::Pen => "pen",
                Self::Touch => "touch",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PointerUpAction`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct PointerUpAction {
        pub r#type: PointerUpActionType,
        pub button: crate::JsUint,
    }

    impl serde::Serialize for PointerUpAction {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            PointerUpAction::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PointerUpAction {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            PointerUpAction::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.PointerUpAction#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum PointerUpActionType {
        #[serde(rename = "pointerUp")]
        PointerUp,
    }

    impl PointerUpActionType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::PointerUp => "pointerUp",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.ReleaseActionsParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ReleaseActionsParameters {
        pub context: crate::browsing_context::BrowsingContext,
    }

    impl serde::Serialize for ReleaseActionsParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ReleaseActionsParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ReleaseActionsParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ReleaseActionsParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.ReleaseActionsResult`
    pub type ReleaseActionsResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.SetFilesParameters`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetFilesParameters {
        pub context: crate::browsing_context::BrowsingContext,
        pub element: crate::script::SharedReference,
        pub files: Vec<String>,
    }

    impl serde::Serialize for SetFilesParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetFilesParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetFilesParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetFilesParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.SetFilesResult`
    pub type SetFilesResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.SourceActions`
    #[derive(Clone, Debug, PartialEq)]
    pub enum SourceActions {
        NoneSourceActions(NoneSourceActions),
        KeySourceActions(KeySourceActions),
        PointerSourceActions(PointerSourceActions),
        WheelSourceActions(WheelSourceActions),
    }

    impl serde::Serialize for SourceActions {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::NoneSourceActions(value) => value.serialize(serializer),
                Self::KeySourceActions(value) => value.serialize(serializer),
                Self::PointerSourceActions(value) => value.serialize(serializer),
                Self::WheelSourceActions(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for SourceActions {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            match value.get("type").and_then(serde_json::Value::as_str) {
                Some("none") => serde_json::from_value(value).map(Self::NoneSourceActions).map_err(serde::de::Error::custom),
                Some("key") => serde_json::from_value(value).map(Self::KeySourceActions).map_err(serde::de::Error::custom),
                Some("pointer") => serde_json::from_value(value).map(Self::PointerSourceActions).map_err(serde::de::Error::custom),
                Some("wheel") => serde_json::from_value(value).map(Self::WheelSourceActions).map_err(serde::de::Error::custom),
                _ => Err(serde::de::Error::custom(format!("SourceActions has no variant for {}: {value}", "type"))),
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.WheelScrollAction`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct WheelScrollAction {
        pub r#type: WheelScrollActionType,
        pub x: crate::JsInt,
        pub y: crate::JsInt,
        #[serde(rename = "deltaX")]
        pub delta_x: crate::JsInt,
        #[serde(rename = "deltaY")]
        pub delta_y: crate::JsInt,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub duration: Option<crate::JsUint>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub origin: Option<Origin>,
    }

    impl serde::Serialize for WheelScrollAction {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            WheelScrollAction::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for WheelScrollAction {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            WheelScrollAction::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.WheelScrollAction#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum WheelScrollActionType {
        #[serde(rename = "scroll")]
        Scroll,
    }

    impl WheelScrollActionType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Scroll => "scroll",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.WheelSourceAction`
    #[derive(Clone, Debug, PartialEq)]
    pub enum WheelSourceAction {
        PauseAction(PauseAction),
        WheelScrollAction(WheelScrollAction),
    }

    impl serde::Serialize for WheelSourceAction {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::PauseAction(value) => value.serialize(serializer),
                Self::WheelScrollAction(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for WheelSourceAction {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            match value.get("type").and_then(serde_json::Value::as_str) {
                Some("pause") => serde_json::from_value(value).map(Self::PauseAction).map_err(serde::de::Error::custom),
                Some("scroll") => serde_json::from_value(value).map(Self::WheelScrollAction).map_err(serde::de::Error::custom),
                _ => Err(serde::de::Error::custom(format!("WheelSourceAction has no variant for {}: {value}", "type"))),
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.WheelSourceActions`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct WheelSourceActions {
        pub r#type: WheelSourceActionsType,
        pub id: String,
        pub actions: Vec<WheelSourceAction>,
    }

    impl serde::Serialize for WheelSourceActions {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            WheelSourceActions::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for WheelSourceActions {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            WheelSourceActions::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.WheelSourceActions#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum WheelSourceActionsType {
        #[serde(rename = "wheel")]
        Wheel,
    }

    impl WheelSourceActionsType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Wheel => "wheel",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.performActions`
    #[derive(Clone, Copy, Debug)]
    pub struct PerformActions;

    impl crate::Method for PerformActions {
        const NAME: &'static str = "input.performActions";
        type Params = PerformActionsParameters;
        type Result = PerformActionsResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.releaseActions`
    #[derive(Clone, Copy, Debug)]
    pub struct ReleaseActions;

    impl crate::Method for ReleaseActions {
        const NAME: &'static str = "input.releaseActions";
        type Params = ReleaseActionsParameters;
        type Result = ReleaseActionsResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.setFiles`
    #[derive(Clone, Copy, Debug)]
    pub struct SetFiles;

    impl crate::Method for SetFiles {
        const NAME: &'static str = "input.setFiles";
        type Params = SetFilesParameters;
        type Result = SetFilesResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.fileDialogOpened`
    #[derive(Clone, Copy, Debug)]
    pub struct FileDialogOpened;

    impl crate::EventMethod for FileDialogOpened {
        const METHOD: &'static str = "input.fileDialogOpened";
        type Params = FileDialogInfo;
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.performActions`
        PerformActions(PerformActionsParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.releaseActions`
        ReleaseActions(ReleaseActionsParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-input> — `input.setFiles`
        SetFiles(SetFilesParameters),
    }

    impl Command {
        pub(crate) fn parse(method: &str, params: serde_json::Value) -> core::result::Result<Self, crate::CommandError> {
            match method {
                "input.performActions" => serde_json::from_value(params).map(Self::PerformActions).map_err(crate::CommandError::InvalidParams),
                "input.releaseActions" => serde_json::from_value(params).map(Self::ReleaseActions).map_err(crate::CommandError::InvalidParams),
                "input.setFiles" => serde_json::from_value(params).map(Self::SetFiles).map_err(crate::CommandError::InvalidParams),
                _ => Err(crate::CommandError::UnknownCommand),
            }
        }
    }
}

#[rustfmt::skip]
pub mod log {
    /// <https://w3c.github.io/webdriver-bidi/#module-log> — `log.ConsoleLogEntry`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ConsoleLogEntry {
        pub level: Level,
        pub source: crate::script::Source,
        #[serde(deserialize_with = "crate::required")]
        pub text: crate::Nullable<String>,
        pub timestamp: crate::JsUint,
        #[serde(rename = "stackTrace", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub stack_trace: Option<crate::script::StackTrace>,
        pub r#type: ConsoleLogEntryType,
        pub method: String,
        pub args: Vec<crate::script::RemoteValue>,
    }

    impl serde::Serialize for ConsoleLogEntry {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ConsoleLogEntry::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ConsoleLogEntry {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ConsoleLogEntry::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-log> — `log.ConsoleLogEntry#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ConsoleLogEntryType {
        #[serde(rename = "console")]
        Console,
    }

    impl ConsoleLogEntryType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Console => "console",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-log> — `log.Entry`
    #[derive(Clone, Debug, PartialEq)]
    pub enum Entry {
        GenericLogEntry(GenericLogEntry),
        ConsoleLogEntry(ConsoleLogEntry),
        JavascriptLogEntry(JavascriptLogEntry),
    }

    impl serde::Serialize for Entry {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::GenericLogEntry(value) => value.serialize(serializer),
                Self::ConsoleLogEntry(value) => value.serialize(serializer),
                Self::JavascriptLogEntry(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for Entry {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            if let Ok(parsed) = serde_json::from_value(value.clone()) {
                return Ok(Self::GenericLogEntry(parsed));
            }
            if let Ok(parsed) = serde_json::from_value(value.clone()) {
                return Ok(Self::ConsoleLogEntry(parsed));
            }
            if let Ok(parsed) = serde_json::from_value(value.clone()) {
                return Ok(Self::JavascriptLogEntry(parsed));
            }
            Err(serde::de::Error::custom(format!("Entry matches none of its variants: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-log> — `log.GenericLogEntry`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct GenericLogEntry {
        pub level: Level,
        pub source: crate::script::Source,
        #[serde(deserialize_with = "crate::required")]
        pub text: crate::Nullable<String>,
        pub timestamp: crate::JsUint,
        #[serde(rename = "stackTrace", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub stack_trace: Option<crate::script::StackTrace>,
        pub r#type: String,
    }

    impl serde::Serialize for GenericLogEntry {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            GenericLogEntry::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for GenericLogEntry {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            GenericLogEntry::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-log> — `log.JavascriptLogEntry`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct JavascriptLogEntry {
        pub level: Level,
        pub source: crate::script::Source,
        #[serde(deserialize_with = "crate::required")]
        pub text: crate::Nullable<String>,
        pub timestamp: crate::JsUint,
        #[serde(rename = "stackTrace", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub stack_trace: Option<crate::script::StackTrace>,
        pub r#type: JavascriptLogEntryType,
    }

    impl serde::Serialize for JavascriptLogEntry {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            JavascriptLogEntry::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for JavascriptLogEntry {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            JavascriptLogEntry::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-log> — `log.JavascriptLogEntry#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum JavascriptLogEntryType {
        #[serde(rename = "javascript")]
        Javascript,
    }

    impl JavascriptLogEntryType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Javascript => "javascript",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-log> — `log.Level`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum Level {
        #[serde(rename = "debug")]
        Debug,
        #[serde(rename = "info")]
        Info,
        #[serde(rename = "warn")]
        Warn,
        #[serde(rename = "error")]
        Error,
    }

    impl Level {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Debug => "debug",
                Self::Info => "info",
                Self::Warn => "warn",
                Self::Error => "error",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-log> — `log.entryAdded`
    #[derive(Clone, Copy, Debug)]
    pub struct EntryAdded;

    impl crate::EventMethod for EntryAdded {
        const METHOD: &'static str = "log.entryAdded";
        type Params = Entry;
    }
}

#[rustfmt::skip]
pub mod network {
    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.AddDataCollectorParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct AddDataCollectorParameters {
        #[serde(rename = "dataTypes")]
        pub data_types: crate::NonEmpty<DataType>,
        #[serde(rename = "maxEncodedDataSize")]
        pub max_encoded_data_size: crate::JsUint,
        #[serde(rename = "collectorType", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub collector_type: Option<CollectorType>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub contexts: Option<crate::NonEmpty<crate::browsing_context::BrowsingContext>>,
        #[serde(rename = "userContexts", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_contexts: Option<crate::NonEmpty<crate::browser::UserContext>>,
    }

    impl serde::Serialize for AddDataCollectorParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            AddDataCollectorParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for AddDataCollectorParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            AddDataCollectorParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.AddDataCollectorResult`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct AddDataCollectorResult {
        pub collector: Collector,
    }

    impl serde::Serialize for AddDataCollectorResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            AddDataCollectorResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for AddDataCollectorResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            AddDataCollectorResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.AddInterceptParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct AddInterceptParameters {
        pub phases: crate::NonEmpty<InterceptPhase>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub contexts: Option<crate::NonEmpty<crate::browsing_context::BrowsingContext>>,
        #[serde(rename = "urlPatterns", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub url_patterns: Option<Vec<UrlPattern>>,
    }

    impl serde::Serialize for AddInterceptParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            AddInterceptParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for AddInterceptParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            AddInterceptParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.AddInterceptResult`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct AddInterceptResult {
        pub intercept: Intercept,
    }

    impl serde::Serialize for AddInterceptResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            AddInterceptResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for AddInterceptResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            AddInterceptResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.AuthChallenge`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct AuthChallenge {
        pub scheme: String,
        pub realm: String,
    }

    impl serde::Serialize for AuthChallenge {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            AuthChallenge::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for AuthChallenge {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            AuthChallenge::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.AuthCredentials`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct AuthCredentials {
        pub r#type: AuthCredentialsType,
        pub username: String,
        pub password: String,
    }

    impl serde::Serialize for AuthCredentials {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            AuthCredentials::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for AuthCredentials {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            AuthCredentials::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.AuthCredentials#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum AuthCredentialsType {
        #[serde(rename = "password")]
        Password,
    }

    impl AuthCredentialsType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Password => "password",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.AuthRequiredParameters`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct AuthRequiredParameters {
        #[serde(deserialize_with = "crate::required")]
        pub context: crate::Nullable<crate::browsing_context::BrowsingContext>,
        #[serde(rename = "isBlocked")]
        pub is_blocked: bool,
        #[serde(deserialize_with = "crate::required")]
        pub navigation: crate::Nullable<crate::browsing_context::Navigation>,
        #[serde(rename = "redirectCount")]
        pub redirect_count: crate::JsUint,
        pub request: RequestData,
        pub timestamp: crate::JsUint,
        #[serde(rename = "userContext", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_context: Option<crate::Nullable<crate::browser::UserContext>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub intercepts: Option<crate::NonEmpty<Intercept>>,
        pub response: ResponseData,
    }

    impl serde::Serialize for AuthRequiredParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            AuthRequiredParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for AuthRequiredParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            AuthRequiredParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.Base64Value`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct Base64Value {
        pub r#type: Base64ValueType,
        pub value: String,
    }

    impl serde::Serialize for Base64Value {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            Base64Value::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for Base64Value {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            Base64Value::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.Base64Value#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum Base64ValueType {
        #[serde(rename = "base64")]
        Base64,
    }

    impl Base64ValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Base64 => "base64",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.BeforeRequestSentParameters`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct BeforeRequestSentParameters {
        #[serde(deserialize_with = "crate::required")]
        pub context: crate::Nullable<crate::browsing_context::BrowsingContext>,
        #[serde(rename = "isBlocked")]
        pub is_blocked: bool,
        #[serde(deserialize_with = "crate::required")]
        pub navigation: crate::Nullable<crate::browsing_context::Navigation>,
        #[serde(rename = "redirectCount")]
        pub redirect_count: crate::JsUint,
        pub request: RequestData,
        pub timestamp: crate::JsUint,
        #[serde(rename = "userContext", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_context: Option<crate::Nullable<crate::browser::UserContext>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub intercepts: Option<crate::NonEmpty<Intercept>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub initiator: Option<Initiator>,
    }

    impl serde::Serialize for BeforeRequestSentParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            BeforeRequestSentParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for BeforeRequestSentParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            BeforeRequestSentParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.BytesValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq)]
    pub enum BytesValue {
        StringValue(StringValue),
        Base64Value(Base64Value),
    }

    impl serde::Serialize for BytesValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::StringValue(value) => value.serialize(serializer),
                Self::Base64Value(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for BytesValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            match value.get("type").and_then(serde_json::Value::as_str) {
                Some("string") => serde_json::from_value(value).map(Self::StringValue).map_err(serde::de::Error::custom),
                Some("base64") => serde_json::from_value(value).map(Self::Base64Value).map_err(serde::de::Error::custom),
                _ => Err(serde::de::Error::custom(format!("BytesValue has no variant for {}: {value}", "type"))),
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.Collector`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct Collector(pub String);

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.CollectorType`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum CollectorType {
        #[serde(rename = "blob")]
        Blob,
    }

    impl CollectorType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Blob => "blob",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.ContinueRequestParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ContinueRequestParameters {
        pub request: Request,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub body: Option<BytesValue>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub cookies: Option<Vec<CookieHeader>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub headers: Option<Vec<Header>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub method: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub url: Option<String>,
    }

    impl serde::Serialize for ContinueRequestParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ContinueRequestParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ContinueRequestParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ContinueRequestParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.ContinueRequestResult`
    pub type ContinueRequestResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.ContinueResponseParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ContinueResponseParameters {
        pub request: Request,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub cookies: Option<Vec<SetCookieHeader>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub credentials: Option<AuthCredentials>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub headers: Option<Vec<Header>>,
        #[serde(rename = "reasonPhrase", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub reason_phrase: Option<String>,
        #[serde(rename = "statusCode", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub status_code: Option<crate::JsUint>,
    }

    impl serde::Serialize for ContinueResponseParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ContinueResponseParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ContinueResponseParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ContinueResponseParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.ContinueResponseResult`
    pub type ContinueResponseResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.ContinueWithAuthParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq)]
    pub enum ContinueWithAuthParameters {
        Credentials(ContinueWithAuthParametersCredentials),
        Variant2(ContinueWithAuthParametersVariant2),
    }

    impl serde::Serialize for ContinueWithAuthParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::Credentials(value) => value.serialize(serializer),
                Self::Variant2(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for ContinueWithAuthParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            match value.get("action").and_then(serde_json::Value::as_str) {
                Some("provideCredentials") => serde_json::from_value(value).map(Self::Credentials).map_err(serde::de::Error::custom),
                Some("default" | "cancel") => serde_json::from_value(value).map(Self::Variant2).map_err(serde::de::Error::custom),
                _ => Err(serde::de::Error::custom(format!("ContinueWithAuthParameters has no variant for {}: {value}", "action"))),
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.ContinueWithAuthParameters#credentials`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ContinueWithAuthParametersCredentials {
        pub request: Request,
        pub action: ContinueWithAuthParametersCredentialsAction,
        pub credentials: AuthCredentials,
    }

    impl serde::Serialize for ContinueWithAuthParametersCredentials {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ContinueWithAuthParametersCredentials::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ContinueWithAuthParametersCredentials {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ContinueWithAuthParametersCredentials::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.ContinueWithAuthParameters#credentialsAction`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ContinueWithAuthParametersCredentialsAction {
        #[serde(rename = "provideCredentials")]
        ProvideCredentials,
    }

    impl ContinueWithAuthParametersCredentialsAction {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::ProvideCredentials => "provideCredentials",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.ContinueWithAuthParameters#variant2`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ContinueWithAuthParametersVariant2 {
        pub request: Request,
        pub action: ContinueWithAuthParametersVariant2Action,
    }

    impl serde::Serialize for ContinueWithAuthParametersVariant2 {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ContinueWithAuthParametersVariant2::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ContinueWithAuthParametersVariant2 {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ContinueWithAuthParametersVariant2::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.ContinueWithAuthParameters#variant2Action`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ContinueWithAuthParametersVariant2Action {
        #[serde(rename = "default")]
        Default,
        #[serde(rename = "cancel")]
        Cancel,
    }

    impl ContinueWithAuthParametersVariant2Action {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Default => "default",
                Self::Cancel => "cancel",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.ContinueWithAuthResult`
    pub type ContinueWithAuthResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.Cookie`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct Cookie {
        pub name: String,
        pub value: BytesValue,
        pub domain: String,
        pub path: String,
        pub size: crate::JsUint,
        #[serde(rename = "httpOnly")]
        pub http_only: bool,
        pub secure: bool,
        #[serde(rename = "sameSite")]
        pub same_site: SameSite,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub expiry: Option<crate::JsUint>,
        #[serde(flatten)]
        pub extensible: serde_json::Map<String, serde_json::Value>,
    }

    impl serde::Serialize for Cookie {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            Cookie::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for Cookie {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            Cookie::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.CookieHeader`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct CookieHeader {
        pub name: String,
        pub value: BytesValue,
    }

    impl serde::Serialize for CookieHeader {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            CookieHeader::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for CookieHeader {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            CookieHeader::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.DataType`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum DataType {
        #[serde(rename = "request")]
        Request,
        #[serde(rename = "response")]
        Response,
    }

    impl DataType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Request => "request",
                Self::Response => "response",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.DisownDataParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct DisownDataParameters {
        #[serde(rename = "dataType")]
        pub data_type: DataType,
        pub collector: Collector,
        pub request: Request,
    }

    impl serde::Serialize for DisownDataParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            DisownDataParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for DisownDataParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            DisownDataParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.DisownDataResult`
    pub type DisownDataResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.FailRequestParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct FailRequestParameters {
        pub request: Request,
    }

    impl serde::Serialize for FailRequestParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            FailRequestParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for FailRequestParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            FailRequestParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.FailRequestResult`
    pub type FailRequestResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.FetchErrorParameters`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct FetchErrorParameters {
        #[serde(deserialize_with = "crate::required")]
        pub context: crate::Nullable<crate::browsing_context::BrowsingContext>,
        #[serde(rename = "isBlocked")]
        pub is_blocked: bool,
        #[serde(deserialize_with = "crate::required")]
        pub navigation: crate::Nullable<crate::browsing_context::Navigation>,
        #[serde(rename = "redirectCount")]
        pub redirect_count: crate::JsUint,
        pub request: RequestData,
        pub timestamp: crate::JsUint,
        #[serde(rename = "userContext", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_context: Option<crate::Nullable<crate::browser::UserContext>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub intercepts: Option<crate::NonEmpty<Intercept>>,
        #[serde(rename = "errorText")]
        pub error_text: String,
    }

    impl serde::Serialize for FetchErrorParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            FetchErrorParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for FetchErrorParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            FetchErrorParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.FetchTimingInfo`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct FetchTimingInfo {
        #[serde(rename = "timeOrigin")]
        pub time_origin: f64,
        #[serde(rename = "requestTime")]
        pub request_time: f64,
        #[serde(rename = "redirectStart")]
        pub redirect_start: f64,
        #[serde(rename = "redirectEnd")]
        pub redirect_end: f64,
        #[serde(rename = "fetchStart")]
        pub fetch_start: f64,
        #[serde(rename = "dnsStart")]
        pub dns_start: f64,
        #[serde(rename = "dnsEnd")]
        pub dns_end: f64,
        #[serde(rename = "connectStart")]
        pub connect_start: f64,
        #[serde(rename = "connectEnd")]
        pub connect_end: f64,
        #[serde(rename = "tlsStart")]
        pub tls_start: f64,
        #[serde(rename = "requestStart")]
        pub request_start: f64,
        #[serde(rename = "responseStart")]
        pub response_start: f64,
        #[serde(rename = "responseEnd")]
        pub response_end: f64,
    }

    impl serde::Serialize for FetchTimingInfo {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            FetchTimingInfo::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for FetchTimingInfo {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            FetchTimingInfo::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.GetDataParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct GetDataParameters {
        #[serde(rename = "dataType")]
        pub data_type: DataType,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub collector: Option<Collector>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub disown: Option<bool>,
        pub request: Request,
    }

    impl serde::Serialize for GetDataParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            GetDataParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for GetDataParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            GetDataParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.GetDataResult`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct GetDataResult {
        pub bytes: BytesValue,
    }

    impl serde::Serialize for GetDataResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            GetDataResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for GetDataResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            GetDataResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.Header`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct Header {
        pub name: String,
        pub value: BytesValue,
    }

    impl serde::Serialize for Header {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            Header::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for Header {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            Header::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.Initiator`
    #[derive(Clone, Debug, Default, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct Initiator {
        #[serde(rename = "columnNumber", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub column_number: Option<crate::JsUint>,
        #[serde(rename = "lineNumber", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub line_number: Option<crate::JsUint>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub request: Option<Request>,
        #[serde(rename = "stackTrace", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub stack_trace: Option<crate::script::StackTrace>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub r#type: Option<InitiatorType>,
    }

    impl serde::Serialize for Initiator {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            Initiator::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for Initiator {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            Initiator::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.Initiator#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum InitiatorType {
        #[serde(rename = "parser")]
        Parser,
        #[serde(rename = "script")]
        Script,
        #[serde(rename = "preflight")]
        Preflight,
        #[serde(rename = "other")]
        Other,
    }

    impl InitiatorType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Parser => "parser",
                Self::Script => "script",
                Self::Preflight => "preflight",
                Self::Other => "other",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.Intercept`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct Intercept(pub String);

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.InterceptPhase`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum InterceptPhase {
        #[serde(rename = "beforeRequestSent")]
        BeforeRequestSent,
        #[serde(rename = "responseStarted")]
        ResponseStarted,
        #[serde(rename = "authRequired")]
        AuthRequired,
    }

    impl InterceptPhase {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::BeforeRequestSent => "beforeRequestSent",
                Self::ResponseStarted => "responseStarted",
                Self::AuthRequired => "authRequired",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.ProvideResponseParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ProvideResponseParameters {
        pub request: Request,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub body: Option<BytesValue>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub cookies: Option<Vec<SetCookieHeader>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub headers: Option<Vec<Header>>,
        #[serde(rename = "reasonPhrase", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub reason_phrase: Option<String>,
        #[serde(rename = "statusCode", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub status_code: Option<crate::JsUint>,
    }

    impl serde::Serialize for ProvideResponseParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ProvideResponseParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ProvideResponseParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ProvideResponseParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.ProvideResponseResult`
    pub type ProvideResponseResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.RemoveDataCollectorParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct RemoveDataCollectorParameters {
        pub collector: Collector,
    }

    impl serde::Serialize for RemoveDataCollectorParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            RemoveDataCollectorParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for RemoveDataCollectorParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            RemoveDataCollectorParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.RemoveDataCollectorResult`
    pub type RemoveDataCollectorResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.RemoveInterceptParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct RemoveInterceptParameters {
        pub intercept: Intercept,
    }

    impl serde::Serialize for RemoveInterceptParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            RemoveInterceptParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for RemoveInterceptParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            RemoveInterceptParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.RemoveInterceptResult`
    pub type RemoveInterceptResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.Request`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct Request(pub String);

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.RequestData`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct RequestData {
        pub request: Request,
        pub url: String,
        pub method: String,
        pub headers: Vec<Header>,
        pub cookies: Vec<Cookie>,
        #[serde(rename = "headersSize")]
        pub headers_size: crate::JsUint,
        #[serde(rename = "bodySize", deserialize_with = "crate::required")]
        pub body_size: crate::Nullable<crate::JsUint>,
        pub destination: String,
        #[serde(rename = "initiatorType", deserialize_with = "crate::required")]
        pub initiator_type: crate::Nullable<String>,
        pub timings: FetchTimingInfo,
    }

    impl serde::Serialize for RequestData {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            RequestData::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for RequestData {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            RequestData::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.ResponseCompletedParameters`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ResponseCompletedParameters {
        #[serde(deserialize_with = "crate::required")]
        pub context: crate::Nullable<crate::browsing_context::BrowsingContext>,
        #[serde(rename = "isBlocked")]
        pub is_blocked: bool,
        #[serde(deserialize_with = "crate::required")]
        pub navigation: crate::Nullable<crate::browsing_context::Navigation>,
        #[serde(rename = "redirectCount")]
        pub redirect_count: crate::JsUint,
        pub request: RequestData,
        pub timestamp: crate::JsUint,
        #[serde(rename = "userContext", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_context: Option<crate::Nullable<crate::browser::UserContext>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub intercepts: Option<crate::NonEmpty<Intercept>>,
        pub response: ResponseData,
    }

    impl serde::Serialize for ResponseCompletedParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ResponseCompletedParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ResponseCompletedParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ResponseCompletedParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.ResponseContent`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ResponseContent {
        pub size: crate::JsUint,
    }

    impl serde::Serialize for ResponseContent {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ResponseContent::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ResponseContent {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ResponseContent::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.ResponseData`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ResponseData {
        pub url: String,
        pub protocol: String,
        pub status: crate::JsUint,
        #[serde(rename = "statusText")]
        pub status_text: String,
        #[serde(rename = "fromCache")]
        pub from_cache: bool,
        pub headers: Vec<Header>,
        #[serde(rename = "mimeType")]
        pub mime_type: String,
        #[serde(rename = "bytesReceived")]
        pub bytes_received: crate::JsUint,
        #[serde(rename = "headersSize", deserialize_with = "crate::required")]
        pub headers_size: crate::Nullable<crate::JsUint>,
        #[serde(rename = "bodySize", deserialize_with = "crate::required")]
        pub body_size: crate::Nullable<crate::JsUint>,
        pub content: ResponseContent,
        #[serde(rename = "authChallenges", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub auth_challenges: Option<Vec<AuthChallenge>>,
    }

    impl serde::Serialize for ResponseData {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ResponseData::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ResponseData {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ResponseData::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.ResponseStartedParameters`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ResponseStartedParameters {
        #[serde(deserialize_with = "crate::required")]
        pub context: crate::Nullable<crate::browsing_context::BrowsingContext>,
        #[serde(rename = "isBlocked")]
        pub is_blocked: bool,
        #[serde(deserialize_with = "crate::required")]
        pub navigation: crate::Nullable<crate::browsing_context::Navigation>,
        #[serde(rename = "redirectCount")]
        pub redirect_count: crate::JsUint,
        pub request: RequestData,
        pub timestamp: crate::JsUint,
        #[serde(rename = "userContext", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_context: Option<crate::Nullable<crate::browser::UserContext>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub intercepts: Option<crate::NonEmpty<Intercept>>,
        pub response: ResponseData,
    }

    impl serde::Serialize for ResponseStartedParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ResponseStartedParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ResponseStartedParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ResponseStartedParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.SameSite`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum SameSite {
        #[serde(rename = "strict")]
        Strict,
        #[serde(rename = "lax")]
        Lax,
        #[serde(rename = "none")]
        None,
        #[serde(rename = "default")]
        Default,
    }

    impl SameSite {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Strict => "strict",
                Self::Lax => "lax",
                Self::None => "none",
                Self::Default => "default",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.SetCacheBehaviorParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetCacheBehaviorParameters {
        #[serde(rename = "cacheBehavior")]
        pub cache_behavior: SetCacheBehaviorParametersCacheBehavior,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub contexts: Option<crate::NonEmpty<crate::browsing_context::BrowsingContext>>,
    }

    impl serde::Serialize for SetCacheBehaviorParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetCacheBehaviorParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetCacheBehaviorParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetCacheBehaviorParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.SetCacheBehaviorParameters#CacheBehavior`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum SetCacheBehaviorParametersCacheBehavior {
        #[serde(rename = "default")]
        Default,
        #[serde(rename = "bypass")]
        Bypass,
    }

    impl SetCacheBehaviorParametersCacheBehavior {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Default => "default",
                Self::Bypass => "bypass",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.SetCacheBehaviorResult`
    pub type SetCacheBehaviorResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.SetCookieHeader`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetCookieHeader {
        pub name: String,
        pub value: BytesValue,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub domain: Option<String>,
        #[serde(rename = "httpOnly", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub http_only: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub expiry: Option<String>,
        #[serde(rename = "maxAge", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub max_age: Option<crate::JsInt>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub path: Option<String>,
        #[serde(rename = "sameSite", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub same_site: Option<SameSite>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub secure: Option<bool>,
    }

    impl serde::Serialize for SetCookieHeader {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetCookieHeader::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetCookieHeader {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetCookieHeader::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.SetExtraHeadersParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetExtraHeadersParameters {
        pub headers: Vec<Header>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub contexts: Option<crate::NonEmpty<crate::browsing_context::BrowsingContext>>,
        #[serde(rename = "userContexts", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_contexts: Option<crate::NonEmpty<crate::browser::UserContext>>,
    }

    impl serde::Serialize for SetExtraHeadersParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetExtraHeadersParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetExtraHeadersParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetExtraHeadersParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.SetExtraHeadersResult`
    pub type SetExtraHeadersResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.StringValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct StringValue {
        pub r#type: StringValueType,
        pub value: String,
    }

    impl serde::Serialize for StringValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            StringValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for StringValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            StringValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.StringValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum StringValueType {
        #[serde(rename = "string")]
        String,
    }

    impl StringValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::String => "string",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.UrlPattern`
    #[derive(Clone, Debug, Eq, Hash, PartialEq)]
    pub enum UrlPattern {
        UrlPatternPattern(UrlPatternPattern),
        UrlPatternString(UrlPatternString),
    }

    impl serde::Serialize for UrlPattern {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::UrlPatternPattern(value) => value.serialize(serializer),
                Self::UrlPatternString(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for UrlPattern {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            match value.get("type").and_then(serde_json::Value::as_str) {
                Some("pattern") => serde_json::from_value(value).map(Self::UrlPatternPattern).map_err(serde::de::Error::custom),
                Some("string") => serde_json::from_value(value).map(Self::UrlPatternString).map_err(serde::de::Error::custom),
                _ => Err(serde::de::Error::custom(format!("UrlPattern has no variant for {}: {value}", "type"))),
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.UrlPatternPattern`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct UrlPatternPattern {
        pub r#type: UrlPatternPatternType,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub protocol: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub hostname: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub port: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub pathname: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub search: Option<String>,
    }

    impl serde::Serialize for UrlPatternPattern {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            UrlPatternPattern::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for UrlPatternPattern {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            UrlPatternPattern::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.UrlPatternPattern#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum UrlPatternPatternType {
        #[serde(rename = "pattern")]
        Pattern,
    }

    impl UrlPatternPatternType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Pattern => "pattern",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.UrlPatternString`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct UrlPatternString {
        pub r#type: UrlPatternStringType,
        pub pattern: String,
    }

    impl serde::Serialize for UrlPatternString {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            UrlPatternString::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for UrlPatternString {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            UrlPatternString::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.UrlPatternString#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum UrlPatternStringType {
        #[serde(rename = "string")]
        String,
    }

    impl UrlPatternStringType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::String => "string",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.addDataCollector`
    #[derive(Clone, Copy, Debug)]
    pub struct AddDataCollector;

    impl crate::Method for AddDataCollector {
        const NAME: &'static str = "network.addDataCollector";
        type Params = AddDataCollectorParameters;
        type Result = AddDataCollectorResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.addIntercept`
    #[derive(Clone, Copy, Debug)]
    pub struct AddIntercept;

    impl crate::Method for AddIntercept {
        const NAME: &'static str = "network.addIntercept";
        type Params = AddInterceptParameters;
        type Result = AddInterceptResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.continueRequest`
    #[derive(Clone, Copy, Debug)]
    pub struct ContinueRequest;

    impl crate::Method for ContinueRequest {
        const NAME: &'static str = "network.continueRequest";
        type Params = ContinueRequestParameters;
        type Result = ContinueRequestResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.continueResponse`
    #[derive(Clone, Copy, Debug)]
    pub struct ContinueResponse;

    impl crate::Method for ContinueResponse {
        const NAME: &'static str = "network.continueResponse";
        type Params = ContinueResponseParameters;
        type Result = ContinueResponseResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.continueWithAuth`
    #[derive(Clone, Copy, Debug)]
    pub struct ContinueWithAuth;

    impl crate::Method for ContinueWithAuth {
        const NAME: &'static str = "network.continueWithAuth";
        type Params = ContinueWithAuthParameters;
        type Result = ContinueWithAuthResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.disownData`
    #[derive(Clone, Copy, Debug)]
    pub struct DisownData;

    impl crate::Method for DisownData {
        const NAME: &'static str = "network.disownData";
        type Params = DisownDataParameters;
        type Result = DisownDataResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.failRequest`
    #[derive(Clone, Copy, Debug)]
    pub struct FailRequest;

    impl crate::Method for FailRequest {
        const NAME: &'static str = "network.failRequest";
        type Params = FailRequestParameters;
        type Result = FailRequestResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.getData`
    #[derive(Clone, Copy, Debug)]
    pub struct GetData;

    impl crate::Method for GetData {
        const NAME: &'static str = "network.getData";
        type Params = GetDataParameters;
        type Result = GetDataResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.provideResponse`
    #[derive(Clone, Copy, Debug)]
    pub struct ProvideResponse;

    impl crate::Method for ProvideResponse {
        const NAME: &'static str = "network.provideResponse";
        type Params = ProvideResponseParameters;
        type Result = ProvideResponseResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.removeDataCollector`
    #[derive(Clone, Copy, Debug)]
    pub struct RemoveDataCollector;

    impl crate::Method for RemoveDataCollector {
        const NAME: &'static str = "network.removeDataCollector";
        type Params = RemoveDataCollectorParameters;
        type Result = RemoveDataCollectorResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.removeIntercept`
    #[derive(Clone, Copy, Debug)]
    pub struct RemoveIntercept;

    impl crate::Method for RemoveIntercept {
        const NAME: &'static str = "network.removeIntercept";
        type Params = RemoveInterceptParameters;
        type Result = RemoveInterceptResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.setCacheBehavior`
    #[derive(Clone, Copy, Debug)]
    pub struct SetCacheBehavior;

    impl crate::Method for SetCacheBehavior {
        const NAME: &'static str = "network.setCacheBehavior";
        type Params = SetCacheBehaviorParameters;
        type Result = SetCacheBehaviorResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.setExtraHeaders`
    #[derive(Clone, Copy, Debug)]
    pub struct SetExtraHeaders;

    impl crate::Method for SetExtraHeaders {
        const NAME: &'static str = "network.setExtraHeaders";
        type Params = SetExtraHeadersParameters;
        type Result = SetExtraHeadersResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.authRequired`
    #[derive(Clone, Copy, Debug)]
    pub struct AuthRequired;

    impl crate::EventMethod for AuthRequired {
        const METHOD: &'static str = "network.authRequired";
        type Params = AuthRequiredParameters;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.beforeRequestSent`
    #[derive(Clone, Copy, Debug)]
    pub struct BeforeRequestSent;

    impl crate::EventMethod for BeforeRequestSent {
        const METHOD: &'static str = "network.beforeRequestSent";
        type Params = BeforeRequestSentParameters;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.fetchError`
    #[derive(Clone, Copy, Debug)]
    pub struct FetchError;

    impl crate::EventMethod for FetchError {
        const METHOD: &'static str = "network.fetchError";
        type Params = FetchErrorParameters;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.responseCompleted`
    #[derive(Clone, Copy, Debug)]
    pub struct ResponseCompleted;

    impl crate::EventMethod for ResponseCompleted {
        const METHOD: &'static str = "network.responseCompleted";
        type Params = ResponseCompletedParameters;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.responseStarted`
    #[derive(Clone, Copy, Debug)]
    pub struct ResponseStarted;

    impl crate::EventMethod for ResponseStarted {
        const METHOD: &'static str = "network.responseStarted";
        type Params = ResponseStartedParameters;
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.addDataCollector`
        AddDataCollector(AddDataCollectorParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.addIntercept`
        AddIntercept(AddInterceptParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.continueRequest`
        ContinueRequest(ContinueRequestParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.continueResponse`
        ContinueResponse(ContinueResponseParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.continueWithAuth`
        ContinueWithAuth(ContinueWithAuthParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.disownData`
        DisownData(DisownDataParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.failRequest`
        FailRequest(FailRequestParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.getData`
        GetData(GetDataParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.provideResponse`
        ProvideResponse(ProvideResponseParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.removeDataCollector`
        RemoveDataCollector(RemoveDataCollectorParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.removeIntercept`
        RemoveIntercept(RemoveInterceptParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.setCacheBehavior`
        SetCacheBehavior(SetCacheBehaviorParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-network> — `network.setExtraHeaders`
        SetExtraHeaders(SetExtraHeadersParameters),
    }

    impl Command {
        pub(crate) fn parse(method: &str, params: serde_json::Value) -> core::result::Result<Self, crate::CommandError> {
            match method {
                "network.addDataCollector" => serde_json::from_value(params).map(Self::AddDataCollector).map_err(crate::CommandError::InvalidParams),
                "network.addIntercept" => serde_json::from_value(params).map(Self::AddIntercept).map_err(crate::CommandError::InvalidParams),
                "network.continueRequest" => serde_json::from_value(params).map(Self::ContinueRequest).map_err(crate::CommandError::InvalidParams),
                "network.continueResponse" => serde_json::from_value(params).map(Self::ContinueResponse).map_err(crate::CommandError::InvalidParams),
                "network.continueWithAuth" => serde_json::from_value(params).map(Self::ContinueWithAuth).map_err(crate::CommandError::InvalidParams),
                "network.disownData" => serde_json::from_value(params).map(Self::DisownData).map_err(crate::CommandError::InvalidParams),
                "network.failRequest" => serde_json::from_value(params).map(Self::FailRequest).map_err(crate::CommandError::InvalidParams),
                "network.getData" => serde_json::from_value(params).map(Self::GetData).map_err(crate::CommandError::InvalidParams),
                "network.provideResponse" => serde_json::from_value(params).map(Self::ProvideResponse).map_err(crate::CommandError::InvalidParams),
                "network.removeDataCollector" => serde_json::from_value(params).map(Self::RemoveDataCollector).map_err(crate::CommandError::InvalidParams),
                "network.removeIntercept" => serde_json::from_value(params).map(Self::RemoveIntercept).map_err(crate::CommandError::InvalidParams),
                "network.setCacheBehavior" => serde_json::from_value(params).map(Self::SetCacheBehavior).map_err(crate::CommandError::InvalidParams),
                "network.setExtraHeaders" => serde_json::from_value(params).map(Self::SetExtraHeaders).map_err(crate::CommandError::InvalidParams),
                _ => Err(crate::CommandError::UnknownCommand),
            }
        }
    }
}

#[rustfmt::skip]
pub mod permissions {
    /// <https://w3c.github.io/permissions/#webdriver-bidi-module-permissions> — `permissions.PermissionDescriptor`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct PermissionDescriptor {
        pub name: String,
    }

    impl serde::Serialize for PermissionDescriptor {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            PermissionDescriptor::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PermissionDescriptor {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            PermissionDescriptor::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/permissions/#webdriver-bidi-module-permissions> — `permissions.PermissionState`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum PermissionState {
        #[serde(rename = "granted")]
        Granted,
        #[serde(rename = "denied")]
        Denied,
        #[serde(rename = "prompt")]
        Prompt,
    }

    impl PermissionState {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Granted => "granted",
                Self::Denied => "denied",
                Self::Prompt => "prompt",
            }
        }
    }

    /// <https://w3c.github.io/permissions/#webdriver-bidi-module-permissions> — `permissions.SetPermissionParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetPermissionParameters {
        pub descriptor: PermissionDescriptor,
        pub state: PermissionState,
        pub origin: String,
        #[serde(rename = "embeddedOrigin", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub embedded_origin: Option<String>,
        #[serde(rename = "userContext", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_context: Option<String>,
    }

    impl serde::Serialize for SetPermissionParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetPermissionParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetPermissionParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetPermissionParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/permissions/#webdriver-bidi-module-permissions> — `permissions.setPermission`
    #[derive(Clone, Copy, Debug)]
    pub struct SetPermission;

    impl crate::Method for SetPermission {
        const NAME: &'static str = "permissions.setPermission";
        type Params = SetPermissionParameters;
        type Result = crate::EmptyResult;
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://w3c.github.io/permissions/#webdriver-bidi-module-permissions> — `permissions.setPermission`
        SetPermission(SetPermissionParameters),
    }

    impl Command {
        pub(crate) fn parse(method: &str, params: serde_json::Value) -> core::result::Result<Self, crate::CommandError> {
            match method {
                "permissions.setPermission" => serde_json::from_value(params).map(Self::SetPermission).map_err(crate::CommandError::InvalidParams),
                _ => Err(crate::CommandError::UnknownCommand),
            }
        }
    }
}

#[rustfmt::skip]
pub mod script {
    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.AddPreloadScriptParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct AddPreloadScriptParameters {
        #[serde(rename = "functionDeclaration")]
        pub function_declaration: String,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub arguments: Option<Vec<ChannelValue>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub contexts: Option<crate::NonEmpty<crate::browsing_context::BrowsingContext>>,
        #[serde(rename = "userContexts", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_contexts: Option<crate::NonEmpty<crate::browser::UserContext>>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub sandbox: Option<String>,
    }

    impl serde::Serialize for AddPreloadScriptParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            AddPreloadScriptParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for AddPreloadScriptParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            AddPreloadScriptParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.AddPreloadScriptResult`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct AddPreloadScriptResult {
        pub script: PreloadScript,
    }

    impl serde::Serialize for AddPreloadScriptResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            AddPreloadScriptResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for AddPreloadScriptResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            AddPreloadScriptResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ArrayBufferRemoteValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ArrayBufferRemoteValue {
        pub r#type: ArrayBufferRemoteValueType,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub handle: Option<Handle>,
        #[serde(rename = "internalId", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub internal_id: Option<InternalId>,
    }

    impl serde::Serialize for ArrayBufferRemoteValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ArrayBufferRemoteValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ArrayBufferRemoteValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ArrayBufferRemoteValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ArrayBufferRemoteValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ArrayBufferRemoteValueType {
        #[serde(rename = "arraybuffer")]
        Arraybuffer,
    }

    impl ArrayBufferRemoteValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Arraybuffer => "arraybuffer",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ArrayLocalValue`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ArrayLocalValue {
        pub r#type: ArrayLocalValueType,
        pub value: ListLocalValue,
    }

    impl serde::Serialize for ArrayLocalValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ArrayLocalValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ArrayLocalValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ArrayLocalValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ArrayLocalValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ArrayLocalValueType {
        #[serde(rename = "array")]
        Array,
    }

    impl ArrayLocalValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Array => "array",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ArrayRemoteValue`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ArrayRemoteValue {
        pub r#type: ArrayRemoteValueType,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub handle: Option<Handle>,
        #[serde(rename = "internalId", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub internal_id: Option<InternalId>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub value: Option<ListRemoteValue>,
    }

    impl serde::Serialize for ArrayRemoteValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ArrayRemoteValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ArrayRemoteValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ArrayRemoteValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ArrayRemoteValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ArrayRemoteValueType {
        #[serde(rename = "array")]
        Array,
    }

    impl ArrayRemoteValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Array => "array",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.AudioWorkletRealmInfo`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct AudioWorkletRealmInfo {
        pub realm: Realm,
        pub origin: String,
        pub r#type: AudioWorkletRealmInfoType,
    }

    impl serde::Serialize for AudioWorkletRealmInfo {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            AudioWorkletRealmInfo::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for AudioWorkletRealmInfo {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            AudioWorkletRealmInfo::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.AudioWorkletRealmInfo#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum AudioWorkletRealmInfoType {
        #[serde(rename = "audio-worklet")]
        AudioWorklet,
    }

    impl AudioWorkletRealmInfoType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::AudioWorklet => "audio-worklet",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.BigIntValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct BigIntValue {
        pub r#type: BigIntValueType,
        pub value: String,
    }

    impl serde::Serialize for BigIntValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            BigIntValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for BigIntValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            BigIntValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.BigIntValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum BigIntValueType {
        #[serde(rename = "bigint")]
        Bigint,
    }

    impl BigIntValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Bigint => "bigint",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.BooleanValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct BooleanValue {
        pub r#type: BooleanValueType,
        pub value: bool,
    }

    impl serde::Serialize for BooleanValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            BooleanValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for BooleanValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            BooleanValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.BooleanValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum BooleanValueType {
        #[serde(rename = "boolean")]
        Boolean,
    }

    impl BooleanValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Boolean => "boolean",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.CallFunctionParameters`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct CallFunctionParameters {
        #[serde(rename = "functionDeclaration")]
        pub function_declaration: String,
        #[serde(rename = "awaitPromise")]
        pub await_promise: bool,
        pub target: Target,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub arguments: Option<Vec<LocalValue>>,
        #[serde(rename = "resultOwnership", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub result_ownership: Option<ResultOwnership>,
        #[serde(rename = "serializationOptions", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub serialization_options: Option<SerializationOptions>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub this: Option<LocalValue>,
        #[serde(rename = "userActivation", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_activation: Option<bool>,
    }

    impl serde::Serialize for CallFunctionParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            CallFunctionParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for CallFunctionParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            CallFunctionParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.CallFunctionResult`
    pub type CallFunctionResult = EvaluationResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.Channel`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct Channel(pub String);

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ChannelProperties`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ChannelProperties {
        pub channel: Channel,
        #[serde(rename = "serializationOptions", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub serialization_options: Option<SerializationOptions>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub ownership: Option<ResultOwnership>,
    }

    impl serde::Serialize for ChannelProperties {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ChannelProperties::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ChannelProperties {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ChannelProperties::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ChannelValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ChannelValue {
        pub r#type: ChannelValueType,
        pub value: ChannelProperties,
    }

    impl serde::Serialize for ChannelValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ChannelValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ChannelValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ChannelValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ChannelValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ChannelValueType {
        #[serde(rename = "channel")]
        Channel,
    }

    impl ChannelValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Channel => "channel",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ContextTarget`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ContextTarget {
        pub context: crate::browsing_context::BrowsingContext,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub sandbox: Option<String>,
    }

    impl serde::Serialize for ContextTarget {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ContextTarget::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ContextTarget {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ContextTarget::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.DateLocalValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct DateLocalValue {
        pub r#type: DateLocalValueType,
        pub value: String,
    }

    impl serde::Serialize for DateLocalValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            DateLocalValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for DateLocalValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            DateLocalValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.DateLocalValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum DateLocalValueType {
        #[serde(rename = "date")]
        Date,
    }

    impl DateLocalValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Date => "date",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.DateRemoteValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct DateRemoteValue {
        pub r#type: DateRemoteValueType,
        pub value: String,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub handle: Option<Handle>,
        #[serde(rename = "internalId", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub internal_id: Option<InternalId>,
    }

    impl serde::Serialize for DateRemoteValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            DateRemoteValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for DateRemoteValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            DateRemoteValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.DateRemoteValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum DateRemoteValueType {
        #[serde(rename = "date")]
        Date,
    }

    impl DateRemoteValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Date => "date",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.DedicatedWorkerRealmInfo`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct DedicatedWorkerRealmInfo {
        pub realm: Realm,
        pub origin: String,
        pub r#type: DedicatedWorkerRealmInfoType,
        pub owners: (Realm,),
    }

    impl serde::Serialize for DedicatedWorkerRealmInfo {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            DedicatedWorkerRealmInfo::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for DedicatedWorkerRealmInfo {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            DedicatedWorkerRealmInfo::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.DedicatedWorkerRealmInfo#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum DedicatedWorkerRealmInfoType {
        #[serde(rename = "dedicated-worker")]
        DedicatedWorker,
    }

    impl DedicatedWorkerRealmInfoType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::DedicatedWorker => "dedicated-worker",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.DisownParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct DisownParameters {
        pub handles: Vec<Handle>,
        pub target: Target,
    }

    impl serde::Serialize for DisownParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            DisownParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for DisownParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            DisownParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.DisownResult`
    pub type DisownResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ErrorRemoteValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ErrorRemoteValue {
        pub r#type: ErrorRemoteValueType,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub handle: Option<Handle>,
        #[serde(rename = "internalId", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub internal_id: Option<InternalId>,
    }

    impl serde::Serialize for ErrorRemoteValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ErrorRemoteValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ErrorRemoteValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ErrorRemoteValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ErrorRemoteValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ErrorRemoteValueType {
        #[serde(rename = "error")]
        Error,
    }

    impl ErrorRemoteValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Error => "error",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.EvaluateParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct EvaluateParameters {
        pub expression: String,
        pub target: Target,
        #[serde(rename = "awaitPromise")]
        pub await_promise: bool,
        #[serde(rename = "resultOwnership", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub result_ownership: Option<ResultOwnership>,
        #[serde(rename = "serializationOptions", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub serialization_options: Option<SerializationOptions>,
        #[serde(rename = "userActivation", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_activation: Option<bool>,
    }

    impl serde::Serialize for EvaluateParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            EvaluateParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for EvaluateParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            EvaluateParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.EvaluateResult`
    pub type EvaluateResult = EvaluationResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.EvaluationResult`
    #[derive(Clone, Debug, PartialEq)]
    pub enum EvaluationResult {
        EvaluationResultSuccess(EvaluationResultSuccess),
        EvaluationResultException(EvaluationResultException),
    }

    impl serde::Serialize for EvaluationResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::EvaluationResultSuccess(value) => value.serialize(serializer),
                Self::EvaluationResultException(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for EvaluationResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            match value.get("type").and_then(serde_json::Value::as_str) {
                Some("success") => serde_json::from_value(value).map(Self::EvaluationResultSuccess).map_err(serde::de::Error::custom),
                Some("exception") => serde_json::from_value(value).map(Self::EvaluationResultException).map_err(serde::de::Error::custom),
                _ => Err(serde::de::Error::custom(format!("EvaluationResult has no variant for {}: {value}", "type"))),
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.EvaluationResultException`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct EvaluationResultException {
        pub r#type: EvaluationResultExceptionType,
        #[serde(rename = "exceptionDetails")]
        pub exception_details: ExceptionDetails,
        pub realm: Realm,
    }

    impl serde::Serialize for EvaluationResultException {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            EvaluationResultException::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for EvaluationResultException {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            EvaluationResultException::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.EvaluationResultException#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum EvaluationResultExceptionType {
        #[serde(rename = "exception")]
        Exception,
    }

    impl EvaluationResultExceptionType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Exception => "exception",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.EvaluationResultSuccess`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct EvaluationResultSuccess {
        pub r#type: EvaluationResultSuccessType,
        pub result: RemoteValue,
        pub realm: Realm,
    }

    impl serde::Serialize for EvaluationResultSuccess {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            EvaluationResultSuccess::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for EvaluationResultSuccess {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            EvaluationResultSuccess::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.EvaluationResultSuccess#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum EvaluationResultSuccessType {
        #[serde(rename = "success")]
        Success,
    }

    impl EvaluationResultSuccessType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Success => "success",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ExceptionDetails`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ExceptionDetails {
        #[serde(rename = "columnNumber")]
        pub column_number: crate::JsUint,
        pub exception: RemoteValue,
        #[serde(rename = "lineNumber")]
        pub line_number: crate::JsUint,
        #[serde(rename = "stackTrace")]
        pub stack_trace: StackTrace,
        pub text: String,
    }

    impl serde::Serialize for ExceptionDetails {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ExceptionDetails::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ExceptionDetails {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ExceptionDetails::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.FunctionRemoteValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct FunctionRemoteValue {
        pub r#type: FunctionRemoteValueType,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub handle: Option<Handle>,
        #[serde(rename = "internalId", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub internal_id: Option<InternalId>,
    }

    impl serde::Serialize for FunctionRemoteValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            FunctionRemoteValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for FunctionRemoteValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            FunctionRemoteValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.FunctionRemoteValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum FunctionRemoteValueType {
        #[serde(rename = "function")]
        Function,
    }

    impl FunctionRemoteValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Function => "function",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.GeneratorRemoteValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct GeneratorRemoteValue {
        pub r#type: GeneratorRemoteValueType,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub handle: Option<Handle>,
        #[serde(rename = "internalId", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub internal_id: Option<InternalId>,
    }

    impl serde::Serialize for GeneratorRemoteValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            GeneratorRemoteValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for GeneratorRemoteValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            GeneratorRemoteValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.GeneratorRemoteValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum GeneratorRemoteValueType {
        #[serde(rename = "generator")]
        Generator,
    }

    impl GeneratorRemoteValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Generator => "generator",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.GetRealmsParameters`
    #[derive(Clone, Debug, Default, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct GetRealmsParameters {
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub context: Option<crate::browsing_context::BrowsingContext>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub r#type: Option<RealmType>,
    }

    impl serde::Serialize for GetRealmsParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            GetRealmsParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for GetRealmsParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            GetRealmsParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.GetRealmsResult`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct GetRealmsResult {
        pub realms: Vec<RealmInfo>,
    }

    impl serde::Serialize for GetRealmsResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            GetRealmsResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for GetRealmsResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            GetRealmsResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.Handle`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct Handle(pub String);

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.HTMLCollectionRemoteValue`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct HtmlCollectionRemoteValue {
        pub r#type: HtmlCollectionRemoteValueType,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub handle: Option<Handle>,
        #[serde(rename = "internalId", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub internal_id: Option<InternalId>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub value: Option<ListRemoteValue>,
    }

    impl serde::Serialize for HtmlCollectionRemoteValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            HtmlCollectionRemoteValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for HtmlCollectionRemoteValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            HtmlCollectionRemoteValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.HTMLCollectionRemoteValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum HtmlCollectionRemoteValueType {
        #[serde(rename = "htmlcollection")]
        Htmlcollection,
    }

    impl HtmlCollectionRemoteValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Htmlcollection => "htmlcollection",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.InternalId`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct InternalId(pub String);

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ListLocalValue`
    pub type ListLocalValue = Vec<LocalValue>;

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ListRemoteValue`
    pub type ListRemoteValue = Vec<RemoteValue>;

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.LocalValue`
    #[derive(Clone, Debug, PartialEq)]
    pub enum LocalValue {
        RemoteReference(RemoteReference),
        PrimitiveProtocolValue(PrimitiveProtocolValue),
        ChannelValue(ChannelValue),
        ArrayLocalValue(ArrayLocalValue),
        DateLocalValue(DateLocalValue),
        MapLocalValue(MapLocalValue),
        ObjectLocalValue(ObjectLocalValue),
        RegExpLocalValue(RegExpLocalValue),
        SetLocalValue(SetLocalValue),
    }

    impl serde::Serialize for LocalValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::RemoteReference(value) => value.serialize(serializer),
                Self::PrimitiveProtocolValue(value) => value.serialize(serializer),
                Self::ChannelValue(value) => value.serialize(serializer),
                Self::ArrayLocalValue(value) => value.serialize(serializer),
                Self::DateLocalValue(value) => value.serialize(serializer),
                Self::MapLocalValue(value) => value.serialize(serializer),
                Self::ObjectLocalValue(value) => value.serialize(serializer),
                Self::RegExpLocalValue(value) => value.serialize(serializer),
                Self::SetLocalValue(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for LocalValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            if let Ok(parsed) = serde_json::from_value(value.clone()) {
                return Ok(Self::RemoteReference(parsed));
            }
            if let Ok(parsed) = serde_json::from_value(value.clone()) {
                return Ok(Self::PrimitiveProtocolValue(parsed));
            }
            if let Ok(parsed) = serde_json::from_value(value.clone()) {
                return Ok(Self::ChannelValue(parsed));
            }
            if let Ok(parsed) = serde_json::from_value(value.clone()) {
                return Ok(Self::ArrayLocalValue(parsed));
            }
            if let Ok(parsed) = serde_json::from_value(value.clone()) {
                return Ok(Self::DateLocalValue(parsed));
            }
            if let Ok(parsed) = serde_json::from_value(value.clone()) {
                return Ok(Self::MapLocalValue(parsed));
            }
            if let Ok(parsed) = serde_json::from_value(value.clone()) {
                return Ok(Self::ObjectLocalValue(parsed));
            }
            if let Ok(parsed) = serde_json::from_value(value.clone()) {
                return Ok(Self::RegExpLocalValue(parsed));
            }
            if let Ok(parsed) = serde_json::from_value(value.clone()) {
                return Ok(Self::SetLocalValue(parsed));
            }
            Err(serde::de::Error::custom(format!("LocalValue matches none of its variants: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.MapLocalValue`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct MapLocalValue {
        pub r#type: MapLocalValueType,
        pub value: MappingLocalValue,
    }

    impl serde::Serialize for MapLocalValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            MapLocalValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for MapLocalValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            MapLocalValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.MapLocalValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MapLocalValueType {
        #[serde(rename = "map")]
        Map,
    }

    impl MapLocalValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Map => "map",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.MappingLocalValue`
    pub type MappingLocalValue = Vec<(MappingLocalValueItemItem0, LocalValue)>;

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.MappingLocalValue#itemItem0`
    #[derive(Clone, Debug, PartialEq)]
    pub enum MappingLocalValueItemItem0 {
        LocalValue(LocalValue),
        Text(String),
    }

    impl serde::Serialize for MappingLocalValueItemItem0 {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::LocalValue(value) => value.serialize(serializer),
                Self::Text(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for MappingLocalValueItemItem0 {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            if let Ok(parsed) = serde_json::from_value(value.clone()) {
                return Ok(Self::LocalValue(parsed));
            }
            if let Ok(parsed) = serde_json::from_value(value.clone()) {
                return Ok(Self::Text(parsed));
            }
            Err(serde::de::Error::custom(format!("MappingLocalValueItemItem0 matches none of its variants: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.MappingRemoteValue`
    pub type MappingRemoteValue = Vec<(MappingRemoteValueItemItem0, RemoteValue)>;

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.MappingRemoteValue#itemItem0`
    #[derive(Clone, Debug, PartialEq)]
    pub enum MappingRemoteValueItemItem0 {
        RemoteValue(RemoteValue),
        Text(String),
    }

    impl serde::Serialize for MappingRemoteValueItemItem0 {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::RemoteValue(value) => value.serialize(serializer),
                Self::Text(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for MappingRemoteValueItemItem0 {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            if let Ok(parsed) = serde_json::from_value(value.clone()) {
                return Ok(Self::RemoteValue(parsed));
            }
            if let Ok(parsed) = serde_json::from_value(value.clone()) {
                return Ok(Self::Text(parsed));
            }
            Err(serde::de::Error::custom(format!("MappingRemoteValueItemItem0 matches none of its variants: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.MapRemoteValue`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct MapRemoteValue {
        pub r#type: MapRemoteValueType,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub handle: Option<Handle>,
        #[serde(rename = "internalId", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub internal_id: Option<InternalId>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub value: Option<MappingRemoteValue>,
    }

    impl serde::Serialize for MapRemoteValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            MapRemoteValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for MapRemoteValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            MapRemoteValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.MapRemoteValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MapRemoteValueType {
        #[serde(rename = "map")]
        Map,
    }

    impl MapRemoteValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Map => "map",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.MessageParameters`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct MessageParameters {
        pub channel: Channel,
        pub data: RemoteValue,
        pub source: Source,
    }

    impl serde::Serialize for MessageParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            MessageParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for MessageParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            MessageParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.NodeListRemoteValue`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct NodeListRemoteValue {
        pub r#type: NodeListRemoteValueType,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub handle: Option<Handle>,
        #[serde(rename = "internalId", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub internal_id: Option<InternalId>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub value: Option<ListRemoteValue>,
    }

    impl serde::Serialize for NodeListRemoteValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            NodeListRemoteValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for NodeListRemoteValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            NodeListRemoteValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.NodeListRemoteValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum NodeListRemoteValueType {
        #[serde(rename = "nodelist")]
        Nodelist,
    }

    impl NodeListRemoteValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Nodelist => "nodelist",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.NodeProperties`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct NodeProperties {
        #[serde(rename = "nodeType")]
        pub node_type: crate::JsUint,
        #[serde(rename = "childNodeCount")]
        pub child_node_count: crate::JsUint,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub attributes: Option<NodePropertiesAttributes>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub children: Option<Vec<NodeRemoteValue>>,
        #[serde(rename = "localName", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub local_name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub mode: Option<NodePropertiesMode>,
        #[serde(rename = "namespaceURI", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub namespace_uri: Option<crate::Nullable<String>>,
        #[serde(rename = "nodeValue", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub node_value: Option<String>,
        #[serde(rename = "shadowRoot", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub shadow_root: Option<crate::Nullable<Box<NodeRemoteValue>>>,
    }

    impl serde::Serialize for NodeProperties {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            NodeProperties::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for NodeProperties {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            NodeProperties::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.NodeProperties#Attributes`
    #[derive(Clone, Debug, Default, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct NodePropertiesAttributes {
        #[serde(flatten)]
        pub extensible: std::collections::BTreeMap<String, String>,
    }

    impl serde::Serialize for NodePropertiesAttributes {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            NodePropertiesAttributes::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for NodePropertiesAttributes {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            NodePropertiesAttributes::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.NodeProperties#Mode`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum NodePropertiesMode {
        #[serde(rename = "open")]
        Open,
        #[serde(rename = "closed")]
        Closed,
    }

    impl NodePropertiesMode {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Open => "open",
                Self::Closed => "closed",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.NodeRemoteValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct NodeRemoteValue {
        pub r#type: NodeRemoteValueType,
        #[serde(rename = "sharedId", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub shared_id: Option<SharedId>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub handle: Option<Handle>,
        #[serde(rename = "internalId", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub internal_id: Option<InternalId>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub value: Option<Box<NodeProperties>>,
    }

    impl serde::Serialize for NodeRemoteValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            NodeRemoteValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for NodeRemoteValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            NodeRemoteValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.NodeRemoteValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum NodeRemoteValueType {
        #[serde(rename = "node")]
        Node,
    }

    impl NodeRemoteValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Node => "node",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.NullValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct NullValue {
        pub r#type: NullValueType,
    }

    impl serde::Serialize for NullValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            NullValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for NullValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            NullValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.NullValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum NullValueType {
        #[serde(rename = "null")]
        Null,
    }

    impl NullValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Null => "null",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.NumberValue`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct NumberValue {
        pub r#type: NumberValueType,
        pub value: NumberValueValue,
    }

    impl serde::Serialize for NumberValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            NumberValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for NumberValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            NumberValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.NumberValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum NumberValueType {
        #[serde(rename = "number")]
        Number,
    }

    impl NumberValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Number => "number",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.NumberValue#Value`
    #[derive(Clone, Debug, PartialEq)]
    pub enum NumberValueValue {
        Number(f64),
        SpecialNumber(SpecialNumber),
    }

    impl serde::Serialize for NumberValueValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::Number(value) => value.serialize(serializer),
                Self::SpecialNumber(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for NumberValueValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            if let Ok(parsed) = serde_json::from_value(value.clone()) {
                return Ok(Self::Number(parsed));
            }
            if let Ok(parsed) = serde_json::from_value(value.clone()) {
                return Ok(Self::SpecialNumber(parsed));
            }
            Err(serde::de::Error::custom(format!("NumberValueValue matches none of its variants: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ObjectLocalValue`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ObjectLocalValue {
        pub r#type: ObjectLocalValueType,
        pub value: MappingLocalValue,
    }

    impl serde::Serialize for ObjectLocalValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ObjectLocalValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ObjectLocalValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ObjectLocalValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ObjectLocalValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ObjectLocalValueType {
        #[serde(rename = "object")]
        Object,
    }

    impl ObjectLocalValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Object => "object",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ObjectRemoteValue`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ObjectRemoteValue {
        pub r#type: ObjectRemoteValueType,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub handle: Option<Handle>,
        #[serde(rename = "internalId", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub internal_id: Option<InternalId>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub value: Option<MappingRemoteValue>,
    }

    impl serde::Serialize for ObjectRemoteValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ObjectRemoteValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ObjectRemoteValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ObjectRemoteValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ObjectRemoteValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ObjectRemoteValueType {
        #[serde(rename = "object")]
        Object,
    }

    impl ObjectRemoteValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Object => "object",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.PaintWorkletRealmInfo`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct PaintWorkletRealmInfo {
        pub realm: Realm,
        pub origin: String,
        pub r#type: PaintWorkletRealmInfoType,
    }

    impl serde::Serialize for PaintWorkletRealmInfo {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            PaintWorkletRealmInfo::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PaintWorkletRealmInfo {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            PaintWorkletRealmInfo::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.PaintWorkletRealmInfo#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum PaintWorkletRealmInfoType {
        #[serde(rename = "paint-worklet")]
        PaintWorklet,
    }

    impl PaintWorkletRealmInfoType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::PaintWorklet => "paint-worklet",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.PreloadScript`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct PreloadScript(pub String);

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.PrimitiveProtocolValue`
    #[derive(Clone, Debug, PartialEq)]
    pub enum PrimitiveProtocolValue {
        UndefinedValue(UndefinedValue),
        NullValue(NullValue),
        StringValue(StringValue),
        NumberValue(NumberValue),
        BooleanValue(BooleanValue),
        BigIntValue(BigIntValue),
    }

    impl serde::Serialize for PrimitiveProtocolValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::UndefinedValue(value) => value.serialize(serializer),
                Self::NullValue(value) => value.serialize(serializer),
                Self::StringValue(value) => value.serialize(serializer),
                Self::NumberValue(value) => value.serialize(serializer),
                Self::BooleanValue(value) => value.serialize(serializer),
                Self::BigIntValue(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for PrimitiveProtocolValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            match value.get("type").and_then(serde_json::Value::as_str) {
                Some("undefined") => serde_json::from_value(value).map(Self::UndefinedValue).map_err(serde::de::Error::custom),
                Some("null") => serde_json::from_value(value).map(Self::NullValue).map_err(serde::de::Error::custom),
                Some("string") => serde_json::from_value(value).map(Self::StringValue).map_err(serde::de::Error::custom),
                Some("number") => serde_json::from_value(value).map(Self::NumberValue).map_err(serde::de::Error::custom),
                Some("boolean") => serde_json::from_value(value).map(Self::BooleanValue).map_err(serde::de::Error::custom),
                Some("bigint") => serde_json::from_value(value).map(Self::BigIntValue).map_err(serde::de::Error::custom),
                _ => Err(serde::de::Error::custom(format!("PrimitiveProtocolValue has no variant for {}: {value}", "type"))),
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.PromiseRemoteValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct PromiseRemoteValue {
        pub r#type: PromiseRemoteValueType,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub handle: Option<Handle>,
        #[serde(rename = "internalId", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub internal_id: Option<InternalId>,
    }

    impl serde::Serialize for PromiseRemoteValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            PromiseRemoteValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PromiseRemoteValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            PromiseRemoteValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.PromiseRemoteValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum PromiseRemoteValueType {
        #[serde(rename = "promise")]
        Promise,
    }

    impl PromiseRemoteValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Promise => "promise",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ProxyRemoteValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ProxyRemoteValue {
        pub r#type: ProxyRemoteValueType,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub handle: Option<Handle>,
        #[serde(rename = "internalId", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub internal_id: Option<InternalId>,
    }

    impl serde::Serialize for ProxyRemoteValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ProxyRemoteValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ProxyRemoteValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ProxyRemoteValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ProxyRemoteValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ProxyRemoteValueType {
        #[serde(rename = "proxy")]
        Proxy,
    }

    impl ProxyRemoteValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Proxy => "proxy",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.Realm`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct Realm(pub String);

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.RealmDestroyedParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct RealmDestroyedParameters {
        pub realm: Realm,
    }

    impl serde::Serialize for RealmDestroyedParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            RealmDestroyedParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for RealmDestroyedParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            RealmDestroyedParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.RealmInfo`
    #[derive(Clone, Debug, Eq, Hash, PartialEq)]
    pub enum RealmInfo {
        WindowRealmInfo(WindowRealmInfo),
        DedicatedWorkerRealmInfo(DedicatedWorkerRealmInfo),
        SharedWorkerRealmInfo(SharedWorkerRealmInfo),
        ServiceWorkerRealmInfo(ServiceWorkerRealmInfo),
        WorkerRealmInfo(WorkerRealmInfo),
        PaintWorkletRealmInfo(PaintWorkletRealmInfo),
        AudioWorkletRealmInfo(AudioWorkletRealmInfo),
        WorkletRealmInfo(WorkletRealmInfo),
    }

    impl serde::Serialize for RealmInfo {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::WindowRealmInfo(value) => value.serialize(serializer),
                Self::DedicatedWorkerRealmInfo(value) => value.serialize(serializer),
                Self::SharedWorkerRealmInfo(value) => value.serialize(serializer),
                Self::ServiceWorkerRealmInfo(value) => value.serialize(serializer),
                Self::WorkerRealmInfo(value) => value.serialize(serializer),
                Self::PaintWorkletRealmInfo(value) => value.serialize(serializer),
                Self::AudioWorkletRealmInfo(value) => value.serialize(serializer),
                Self::WorkletRealmInfo(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for RealmInfo {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            match value.get("type").and_then(serde_json::Value::as_str) {
                Some("window") => serde_json::from_value(value).map(Self::WindowRealmInfo).map_err(serde::de::Error::custom),
                Some("dedicated-worker") => serde_json::from_value(value).map(Self::DedicatedWorkerRealmInfo).map_err(serde::de::Error::custom),
                Some("shared-worker") => serde_json::from_value(value).map(Self::SharedWorkerRealmInfo).map_err(serde::de::Error::custom),
                Some("service-worker") => serde_json::from_value(value).map(Self::ServiceWorkerRealmInfo).map_err(serde::de::Error::custom),
                Some("worker") => serde_json::from_value(value).map(Self::WorkerRealmInfo).map_err(serde::de::Error::custom),
                Some("paint-worklet") => serde_json::from_value(value).map(Self::PaintWorkletRealmInfo).map_err(serde::de::Error::custom),
                Some("audio-worklet") => serde_json::from_value(value).map(Self::AudioWorkletRealmInfo).map_err(serde::de::Error::custom),
                Some("worklet") => serde_json::from_value(value).map(Self::WorkletRealmInfo).map_err(serde::de::Error::custom),
                _ => Err(serde::de::Error::custom(format!("RealmInfo has no variant for {}: {value}", "type"))),
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.RealmTarget`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct RealmTarget {
        pub realm: Realm,
    }

    impl serde::Serialize for RealmTarget {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            RealmTarget::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for RealmTarget {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            RealmTarget::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.RealmType`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum RealmType {
        #[serde(rename = "window")]
        Window,
        #[serde(rename = "dedicated-worker")]
        DedicatedWorker,
        #[serde(rename = "shared-worker")]
        SharedWorker,
        #[serde(rename = "service-worker")]
        ServiceWorker,
        #[serde(rename = "worker")]
        Worker,
        #[serde(rename = "paint-worklet")]
        PaintWorklet,
        #[serde(rename = "audio-worklet")]
        AudioWorklet,
        #[serde(rename = "worklet")]
        Worklet,
    }

    impl RealmType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Window => "window",
                Self::DedicatedWorker => "dedicated-worker",
                Self::SharedWorker => "shared-worker",
                Self::ServiceWorker => "service-worker",
                Self::Worker => "worker",
                Self::PaintWorklet => "paint-worklet",
                Self::AudioWorklet => "audio-worklet",
                Self::Worklet => "worklet",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.RegExpLocalValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct RegExpLocalValue {
        pub r#type: RegExpLocalValueType,
        pub value: RegExpValue,
    }

    impl serde::Serialize for RegExpLocalValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            RegExpLocalValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for RegExpLocalValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            RegExpLocalValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.RegExpLocalValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum RegExpLocalValueType {
        #[serde(rename = "regexp")]
        Regexp,
    }

    impl RegExpLocalValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Regexp => "regexp",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.RegExpRemoteValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct RegExpRemoteValue {
        pub r#type: RegExpRemoteValueType,
        pub value: RegExpValue,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub handle: Option<Handle>,
        #[serde(rename = "internalId", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub internal_id: Option<InternalId>,
    }

    impl serde::Serialize for RegExpRemoteValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            RegExpRemoteValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for RegExpRemoteValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            RegExpRemoteValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.RegExpRemoteValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum RegExpRemoteValueType {
        #[serde(rename = "regexp")]
        Regexp,
    }

    impl RegExpRemoteValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Regexp => "regexp",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.RegExpValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct RegExpValue {
        pub pattern: String,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub flags: Option<String>,
    }

    impl serde::Serialize for RegExpValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            RegExpValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for RegExpValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            RegExpValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.RemoteObjectReference`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct RemoteObjectReference {
        pub handle: Handle,
        #[serde(rename = "sharedId", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub shared_id: Option<SharedId>,
        #[serde(flatten)]
        pub extensible: serde_json::Map<String, serde_json::Value>,
    }

    impl serde::Serialize for RemoteObjectReference {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            RemoteObjectReference::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for RemoteObjectReference {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            RemoteObjectReference::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.RemoteReference`
    #[derive(Clone, Debug, PartialEq)]
    pub enum RemoteReference {
        SharedReference(SharedReference),
        RemoteObjectReference(RemoteObjectReference),
    }

    impl serde::Serialize for RemoteReference {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::SharedReference(value) => value.serialize(serializer),
                Self::RemoteObjectReference(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for RemoteReference {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            if let Ok(parsed) = serde_json::from_value(value.clone()) {
                return Ok(Self::SharedReference(parsed));
            }
            if let Ok(parsed) = serde_json::from_value(value.clone()) {
                return Ok(Self::RemoteObjectReference(parsed));
            }
            Err(serde::de::Error::custom(format!("RemoteReference matches none of its variants: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.RemoteValue`
    #[derive(Clone, Debug, PartialEq)]
    pub enum RemoteValue {
        PrimitiveProtocolValue(PrimitiveProtocolValue),
        SymbolRemoteValue(SymbolRemoteValue),
        ArrayRemoteValue(ArrayRemoteValue),
        ObjectRemoteValue(ObjectRemoteValue),
        FunctionRemoteValue(FunctionRemoteValue),
        RegExpRemoteValue(RegExpRemoteValue),
        DateRemoteValue(DateRemoteValue),
        MapRemoteValue(MapRemoteValue),
        SetRemoteValue(SetRemoteValue),
        WeakMapRemoteValue(WeakMapRemoteValue),
        WeakSetRemoteValue(WeakSetRemoteValue),
        GeneratorRemoteValue(GeneratorRemoteValue),
        ErrorRemoteValue(ErrorRemoteValue),
        ProxyRemoteValue(ProxyRemoteValue),
        PromiseRemoteValue(PromiseRemoteValue),
        TypedArrayRemoteValue(TypedArrayRemoteValue),
        ArrayBufferRemoteValue(ArrayBufferRemoteValue),
        NodeListRemoteValue(NodeListRemoteValue),
        HtmlCollectionRemoteValue(HtmlCollectionRemoteValue),
        NodeRemoteValue(NodeRemoteValue),
        WindowProxyRemoteValue(WindowProxyRemoteValue),
    }

    impl serde::Serialize for RemoteValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::PrimitiveProtocolValue(value) => value.serialize(serializer),
                Self::SymbolRemoteValue(value) => value.serialize(serializer),
                Self::ArrayRemoteValue(value) => value.serialize(serializer),
                Self::ObjectRemoteValue(value) => value.serialize(serializer),
                Self::FunctionRemoteValue(value) => value.serialize(serializer),
                Self::RegExpRemoteValue(value) => value.serialize(serializer),
                Self::DateRemoteValue(value) => value.serialize(serializer),
                Self::MapRemoteValue(value) => value.serialize(serializer),
                Self::SetRemoteValue(value) => value.serialize(serializer),
                Self::WeakMapRemoteValue(value) => value.serialize(serializer),
                Self::WeakSetRemoteValue(value) => value.serialize(serializer),
                Self::GeneratorRemoteValue(value) => value.serialize(serializer),
                Self::ErrorRemoteValue(value) => value.serialize(serializer),
                Self::ProxyRemoteValue(value) => value.serialize(serializer),
                Self::PromiseRemoteValue(value) => value.serialize(serializer),
                Self::TypedArrayRemoteValue(value) => value.serialize(serializer),
                Self::ArrayBufferRemoteValue(value) => value.serialize(serializer),
                Self::NodeListRemoteValue(value) => value.serialize(serializer),
                Self::HtmlCollectionRemoteValue(value) => value.serialize(serializer),
                Self::NodeRemoteValue(value) => value.serialize(serializer),
                Self::WindowProxyRemoteValue(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for RemoteValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            match value.get("type").and_then(serde_json::Value::as_str) {
                Some("undefined" | "null" | "string" | "number" | "boolean" | "bigint") => serde_json::from_value(value).map(Self::PrimitiveProtocolValue).map_err(serde::de::Error::custom),
                Some("symbol") => serde_json::from_value(value).map(Self::SymbolRemoteValue).map_err(serde::de::Error::custom),
                Some("array") => serde_json::from_value(value).map(Self::ArrayRemoteValue).map_err(serde::de::Error::custom),
                Some("object") => serde_json::from_value(value).map(Self::ObjectRemoteValue).map_err(serde::de::Error::custom),
                Some("function") => serde_json::from_value(value).map(Self::FunctionRemoteValue).map_err(serde::de::Error::custom),
                Some("regexp") => serde_json::from_value(value).map(Self::RegExpRemoteValue).map_err(serde::de::Error::custom),
                Some("date") => serde_json::from_value(value).map(Self::DateRemoteValue).map_err(serde::de::Error::custom),
                Some("map") => serde_json::from_value(value).map(Self::MapRemoteValue).map_err(serde::de::Error::custom),
                Some("set") => serde_json::from_value(value).map(Self::SetRemoteValue).map_err(serde::de::Error::custom),
                Some("weakmap") => serde_json::from_value(value).map(Self::WeakMapRemoteValue).map_err(serde::de::Error::custom),
                Some("weakset") => serde_json::from_value(value).map(Self::WeakSetRemoteValue).map_err(serde::de::Error::custom),
                Some("generator") => serde_json::from_value(value).map(Self::GeneratorRemoteValue).map_err(serde::de::Error::custom),
                Some("error") => serde_json::from_value(value).map(Self::ErrorRemoteValue).map_err(serde::de::Error::custom),
                Some("proxy") => serde_json::from_value(value).map(Self::ProxyRemoteValue).map_err(serde::de::Error::custom),
                Some("promise") => serde_json::from_value(value).map(Self::PromiseRemoteValue).map_err(serde::de::Error::custom),
                Some("typedarray") => serde_json::from_value(value).map(Self::TypedArrayRemoteValue).map_err(serde::de::Error::custom),
                Some("arraybuffer") => serde_json::from_value(value).map(Self::ArrayBufferRemoteValue).map_err(serde::de::Error::custom),
                Some("nodelist") => serde_json::from_value(value).map(Self::NodeListRemoteValue).map_err(serde::de::Error::custom),
                Some("htmlcollection") => serde_json::from_value(value).map(Self::HtmlCollectionRemoteValue).map_err(serde::de::Error::custom),
                Some("node") => serde_json::from_value(value).map(Self::NodeRemoteValue).map_err(serde::de::Error::custom),
                Some("window") => serde_json::from_value(value).map(Self::WindowProxyRemoteValue).map_err(serde::de::Error::custom),
                _ => Err(serde::de::Error::custom(format!("RemoteValue has no variant for {}: {value}", "type"))),
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.RemovePreloadScriptParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct RemovePreloadScriptParameters {
        pub script: PreloadScript,
    }

    impl serde::Serialize for RemovePreloadScriptParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            RemovePreloadScriptParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for RemovePreloadScriptParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            RemovePreloadScriptParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.RemovePreloadScriptResult`
    pub type RemovePreloadScriptResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ResultOwnership`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ResultOwnership {
        #[serde(rename = "root")]
        Root,
        #[serde(rename = "none")]
        None,
    }

    impl ResultOwnership {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Root => "root",
                Self::None => "none",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.SerializationOptions`
    #[derive(Clone, Debug, Default, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SerializationOptions {
        #[serde(rename = "maxDomDepth", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub max_dom_depth: Option<crate::Nullable<crate::JsUint>>,
        #[serde(rename = "maxObjectDepth", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub max_object_depth: Option<crate::Nullable<crate::JsUint>>,
        #[serde(rename = "includeShadowTree", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub include_shadow_tree: Option<SerializationOptionsIncludeShadowTree>,
    }

    impl serde::Serialize for SerializationOptions {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SerializationOptions::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SerializationOptions {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SerializationOptions::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.SerializationOptions#IncludeShadowTree`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum SerializationOptionsIncludeShadowTree {
        #[serde(rename = "none")]
        None,
        #[serde(rename = "open")]
        Open,
        #[serde(rename = "all")]
        All,
    }

    impl SerializationOptionsIncludeShadowTree {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::None => "none",
                Self::Open => "open",
                Self::All => "all",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ServiceWorkerRealmInfo`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ServiceWorkerRealmInfo {
        pub realm: Realm,
        pub origin: String,
        pub r#type: ServiceWorkerRealmInfoType,
    }

    impl serde::Serialize for ServiceWorkerRealmInfo {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ServiceWorkerRealmInfo::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ServiceWorkerRealmInfo {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ServiceWorkerRealmInfo::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.ServiceWorkerRealmInfo#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ServiceWorkerRealmInfoType {
        #[serde(rename = "service-worker")]
        ServiceWorker,
    }

    impl ServiceWorkerRealmInfoType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::ServiceWorker => "service-worker",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.SetLocalValue`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetLocalValue {
        pub r#type: SetLocalValueType,
        pub value: ListLocalValue,
    }

    impl serde::Serialize for SetLocalValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetLocalValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetLocalValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetLocalValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.SetLocalValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum SetLocalValueType {
        #[serde(rename = "set")]
        Set,
    }

    impl SetLocalValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Set => "set",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.SetRemoteValue`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetRemoteValue {
        pub r#type: SetRemoteValueType,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub handle: Option<Handle>,
        #[serde(rename = "internalId", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub internal_id: Option<InternalId>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub value: Option<ListRemoteValue>,
    }

    impl serde::Serialize for SetRemoteValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetRemoteValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetRemoteValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetRemoteValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.SetRemoteValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum SetRemoteValueType {
        #[serde(rename = "set")]
        Set,
    }

    impl SetRemoteValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Set => "set",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.SharedId`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct SharedId(pub String);

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.SharedReference`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SharedReference {
        #[serde(rename = "sharedId")]
        pub shared_id: SharedId,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub handle: Option<Handle>,
        #[serde(flatten)]
        pub extensible: serde_json::Map<String, serde_json::Value>,
    }

    impl serde::Serialize for SharedReference {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SharedReference::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SharedReference {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SharedReference::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.SharedWorkerRealmInfo`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SharedWorkerRealmInfo {
        pub realm: Realm,
        pub origin: String,
        pub r#type: SharedWorkerRealmInfoType,
    }

    impl serde::Serialize for SharedWorkerRealmInfo {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SharedWorkerRealmInfo::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SharedWorkerRealmInfo {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SharedWorkerRealmInfo::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.SharedWorkerRealmInfo#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum SharedWorkerRealmInfoType {
        #[serde(rename = "shared-worker")]
        SharedWorker,
    }

    impl SharedWorkerRealmInfoType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::SharedWorker => "shared-worker",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.Source`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct Source {
        pub realm: Realm,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub context: Option<crate::browsing_context::BrowsingContext>,
        #[serde(rename = "userContext", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_context: Option<crate::browser::UserContext>,
    }

    impl serde::Serialize for Source {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            Source::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for Source {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            Source::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.SpecialNumber`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum SpecialNumber {
        #[serde(rename = "NaN")]
        NaN,
        #[serde(rename = "-0")]
        NegativeZero,
        #[serde(rename = "Infinity")]
        Infinity,
        #[serde(rename = "-Infinity")]
        NegativeInfinity,
    }

    impl SpecialNumber {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::NaN => "NaN",
                Self::NegativeZero => "-0",
                Self::Infinity => "Infinity",
                Self::NegativeInfinity => "-Infinity",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.StackFrame`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct StackFrame {
        #[serde(rename = "columnNumber")]
        pub column_number: crate::JsUint,
        #[serde(rename = "functionName")]
        pub function_name: String,
        #[serde(rename = "lineNumber")]
        pub line_number: crate::JsUint,
        pub url: String,
    }

    impl serde::Serialize for StackFrame {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            StackFrame::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for StackFrame {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            StackFrame::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.StackTrace`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct StackTrace {
        #[serde(rename = "callFrames")]
        pub call_frames: Vec<StackFrame>,
    }

    impl serde::Serialize for StackTrace {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            StackTrace::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for StackTrace {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            StackTrace::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.StringValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct StringValue {
        pub r#type: StringValueType,
        pub value: String,
    }

    impl serde::Serialize for StringValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            StringValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for StringValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            StringValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.StringValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum StringValueType {
        #[serde(rename = "string")]
        String,
    }

    impl StringValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::String => "string",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.SymbolRemoteValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SymbolRemoteValue {
        pub r#type: SymbolRemoteValueType,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub handle: Option<Handle>,
        #[serde(rename = "internalId", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub internal_id: Option<InternalId>,
    }

    impl serde::Serialize for SymbolRemoteValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SymbolRemoteValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SymbolRemoteValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SymbolRemoteValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.SymbolRemoteValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum SymbolRemoteValueType {
        #[serde(rename = "symbol")]
        Symbol,
    }

    impl SymbolRemoteValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Symbol => "symbol",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.Target`
    #[derive(Clone, Debug, Eq, Hash, PartialEq)]
    pub enum Target {
        ContextTarget(ContextTarget),
        RealmTarget(RealmTarget),
    }

    impl serde::Serialize for Target {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::ContextTarget(value) => value.serialize(serializer),
                Self::RealmTarget(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for Target {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            if value.get("context").is_some() {
                return serde_json::from_value(value).map(Self::ContextTarget).map_err(serde::de::Error::custom);
            }
            if value.get("realm").is_some() {
                return serde_json::from_value(value).map(Self::RealmTarget).map_err(serde::de::Error::custom);
            }
            Err(serde::de::Error::custom(format!("Target needs one of context, realm: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.TypedArrayRemoteValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct TypedArrayRemoteValue {
        pub r#type: TypedArrayRemoteValueType,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub handle: Option<Handle>,
        #[serde(rename = "internalId", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub internal_id: Option<InternalId>,
    }

    impl serde::Serialize for TypedArrayRemoteValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            TypedArrayRemoteValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for TypedArrayRemoteValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            TypedArrayRemoteValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.TypedArrayRemoteValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum TypedArrayRemoteValueType {
        #[serde(rename = "typedarray")]
        Typedarray,
    }

    impl TypedArrayRemoteValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Typedarray => "typedarray",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.UndefinedValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct UndefinedValue {
        pub r#type: UndefinedValueType,
    }

    impl serde::Serialize for UndefinedValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            UndefinedValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for UndefinedValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            UndefinedValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.UndefinedValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum UndefinedValueType {
        #[serde(rename = "undefined")]
        Undefined,
    }

    impl UndefinedValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Undefined => "undefined",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.WeakMapRemoteValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct WeakMapRemoteValue {
        pub r#type: WeakMapRemoteValueType,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub handle: Option<Handle>,
        #[serde(rename = "internalId", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub internal_id: Option<InternalId>,
    }

    impl serde::Serialize for WeakMapRemoteValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            WeakMapRemoteValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for WeakMapRemoteValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            WeakMapRemoteValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.WeakMapRemoteValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum WeakMapRemoteValueType {
        #[serde(rename = "weakmap")]
        Weakmap,
    }

    impl WeakMapRemoteValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Weakmap => "weakmap",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.WeakSetRemoteValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct WeakSetRemoteValue {
        pub r#type: WeakSetRemoteValueType,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub handle: Option<Handle>,
        #[serde(rename = "internalId", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub internal_id: Option<InternalId>,
    }

    impl serde::Serialize for WeakSetRemoteValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            WeakSetRemoteValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for WeakSetRemoteValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            WeakSetRemoteValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.WeakSetRemoteValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum WeakSetRemoteValueType {
        #[serde(rename = "weakset")]
        Weakset,
    }

    impl WeakSetRemoteValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Weakset => "weakset",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.WindowProxyProperties`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct WindowProxyProperties {
        pub context: crate::browsing_context::BrowsingContext,
    }

    impl serde::Serialize for WindowProxyProperties {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            WindowProxyProperties::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for WindowProxyProperties {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            WindowProxyProperties::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.WindowProxyRemoteValue`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct WindowProxyRemoteValue {
        pub r#type: WindowProxyRemoteValueType,
        pub value: WindowProxyProperties,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub handle: Option<Handle>,
        #[serde(rename = "internalId", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub internal_id: Option<InternalId>,
    }

    impl serde::Serialize for WindowProxyRemoteValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            WindowProxyRemoteValue::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for WindowProxyRemoteValue {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            WindowProxyRemoteValue::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.WindowProxyRemoteValue#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum WindowProxyRemoteValueType {
        #[serde(rename = "window")]
        Window,
    }

    impl WindowProxyRemoteValueType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Window => "window",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.WindowRealmInfo`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct WindowRealmInfo {
        pub realm: Realm,
        pub origin: String,
        pub r#type: WindowRealmInfoType,
        pub context: crate::browsing_context::BrowsingContext,
        #[serde(rename = "userContext", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_context: Option<crate::browser::UserContext>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub sandbox: Option<String>,
    }

    impl serde::Serialize for WindowRealmInfo {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            WindowRealmInfo::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for WindowRealmInfo {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            WindowRealmInfo::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.WindowRealmInfo#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum WindowRealmInfoType {
        #[serde(rename = "window")]
        Window,
    }

    impl WindowRealmInfoType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Window => "window",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.WorkerRealmInfo`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct WorkerRealmInfo {
        pub realm: Realm,
        pub origin: String,
        pub r#type: WorkerRealmInfoType,
    }

    impl serde::Serialize for WorkerRealmInfo {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            WorkerRealmInfo::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for WorkerRealmInfo {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            WorkerRealmInfo::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.WorkerRealmInfo#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum WorkerRealmInfoType {
        #[serde(rename = "worker")]
        Worker,
    }

    impl WorkerRealmInfoType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Worker => "worker",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.WorkletRealmInfo`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct WorkletRealmInfo {
        pub realm: Realm,
        pub origin: String,
        pub r#type: WorkletRealmInfoType,
    }

    impl serde::Serialize for WorkletRealmInfo {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            WorkletRealmInfo::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for WorkletRealmInfo {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            WorkletRealmInfo::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.WorkletRealmInfo#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum WorkletRealmInfoType {
        #[serde(rename = "worklet")]
        Worklet,
    }

    impl WorkletRealmInfoType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Worklet => "worklet",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.addPreloadScript`
    #[derive(Clone, Copy, Debug)]
    pub struct AddPreloadScript;

    impl crate::Method for AddPreloadScript {
        const NAME: &'static str = "script.addPreloadScript";
        type Params = AddPreloadScriptParameters;
        type Result = AddPreloadScriptResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.callFunction`
    #[derive(Clone, Copy, Debug)]
    pub struct CallFunction;

    impl crate::Method for CallFunction {
        const NAME: &'static str = "script.callFunction";
        type Params = CallFunctionParameters;
        type Result = CallFunctionResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.disown`
    #[derive(Clone, Copy, Debug)]
    pub struct Disown;

    impl crate::Method for Disown {
        const NAME: &'static str = "script.disown";
        type Params = DisownParameters;
        type Result = DisownResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.evaluate`
    #[derive(Clone, Copy, Debug)]
    pub struct Evaluate;

    impl crate::Method for Evaluate {
        const NAME: &'static str = "script.evaluate";
        type Params = EvaluateParameters;
        type Result = EvaluateResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.getRealms`
    #[derive(Clone, Copy, Debug)]
    pub struct GetRealms;

    impl crate::Method for GetRealms {
        const NAME: &'static str = "script.getRealms";
        type Params = GetRealmsParameters;
        type Result = GetRealmsResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.removePreloadScript`
    #[derive(Clone, Copy, Debug)]
    pub struct RemovePreloadScript;

    impl crate::Method for RemovePreloadScript {
        const NAME: &'static str = "script.removePreloadScript";
        type Params = RemovePreloadScriptParameters;
        type Result = RemovePreloadScriptResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.message`
    #[derive(Clone, Copy, Debug)]
    pub struct Message;

    impl crate::EventMethod for Message {
        const METHOD: &'static str = "script.message";
        type Params = MessageParameters;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.realmCreated`
    #[derive(Clone, Copy, Debug)]
    pub struct RealmCreated;

    impl crate::EventMethod for RealmCreated {
        const METHOD: &'static str = "script.realmCreated";
        type Params = RealmInfo;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.realmDestroyed`
    #[derive(Clone, Copy, Debug)]
    pub struct RealmDestroyed;

    impl crate::EventMethod for RealmDestroyed {
        const METHOD: &'static str = "script.realmDestroyed";
        type Params = RealmDestroyedParameters;
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.addPreloadScript`
        AddPreloadScript(AddPreloadScriptParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.callFunction`
        CallFunction(CallFunctionParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.disown`
        Disown(DisownParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.evaluate`
        Evaluate(EvaluateParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.getRealms`
        GetRealms(GetRealmsParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-script> — `script.removePreloadScript`
        RemovePreloadScript(RemovePreloadScriptParameters),
    }

    impl Command {
        pub(crate) fn parse(method: &str, params: serde_json::Value) -> core::result::Result<Self, crate::CommandError> {
            match method {
                "script.addPreloadScript" => serde_json::from_value(params).map(Self::AddPreloadScript).map_err(crate::CommandError::InvalidParams),
                "script.callFunction" => serde_json::from_value(params).map(Self::CallFunction).map_err(crate::CommandError::InvalidParams),
                "script.disown" => serde_json::from_value(params).map(Self::Disown).map_err(crate::CommandError::InvalidParams),
                "script.evaluate" => serde_json::from_value(params).map(Self::Evaluate).map_err(crate::CommandError::InvalidParams),
                "script.getRealms" => serde_json::from_value(params).map(Self::GetRealms).map_err(crate::CommandError::InvalidParams),
                "script.removePreloadScript" => serde_json::from_value(params).map(Self::RemovePreloadScript).map_err(crate::CommandError::InvalidParams),
                _ => Err(crate::CommandError::UnknownCommand),
            }
        }
    }
}

#[rustfmt::skip]
pub mod session {
    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.AutodetectProxyConfiguration`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct AutodetectProxyConfiguration {
        #[serde(rename = "proxyType")]
        pub proxy_type: AutodetectProxyConfigurationProxyType,
        #[serde(flatten)]
        pub extensible: serde_json::Map<String, serde_json::Value>,
    }

    impl serde::Serialize for AutodetectProxyConfiguration {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            AutodetectProxyConfiguration::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for AutodetectProxyConfiguration {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            AutodetectProxyConfiguration::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.AutodetectProxyConfiguration#ProxyType`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum AutodetectProxyConfigurationProxyType {
        #[serde(rename = "autodetect")]
        Autodetect,
    }

    impl AutodetectProxyConfigurationProxyType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Autodetect => "autodetect",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.CapabilitiesRequest`
    #[derive(Clone, Debug, Default, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct CapabilitiesRequest {
        #[serde(rename = "alwaysMatch", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub always_match: Option<CapabilityRequest>,
        #[serde(rename = "firstMatch", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub first_match: Option<Vec<CapabilityRequest>>,
    }

    impl serde::Serialize for CapabilitiesRequest {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            CapabilitiesRequest::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for CapabilitiesRequest {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            CapabilitiesRequest::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.CapabilityRequest`
    #[derive(Clone, Debug, Default, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct CapabilityRequest {
        #[serde(rename = "acceptInsecureCerts", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub accept_insecure_certs: Option<bool>,
        #[serde(rename = "browserName", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub browser_name: Option<String>,
        #[serde(rename = "browserVersion", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub browser_version: Option<String>,
        #[serde(rename = "platformName", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub platform_name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub proxy: Option<ProxyConfiguration>,
        #[serde(rename = "unhandledPromptBehavior", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub unhandled_prompt_behavior: Option<UserPromptHandler>,
        #[serde(flatten)]
        pub extensible: serde_json::Map<String, serde_json::Value>,
    }

    impl serde::Serialize for CapabilityRequest {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            CapabilityRequest::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for CapabilityRequest {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            CapabilityRequest::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.CapabilityResponse`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct CapabilityResponse {
        #[serde(rename = "acceptInsecureCerts")]
        pub accept_insecure_certs: bool,
        #[serde(rename = "browserName")]
        pub browser_name: String,
        #[serde(rename = "browserVersion")]
        pub browser_version: String,
        #[serde(rename = "platformName")]
        pub platform_name: String,
        #[serde(rename = "setWindowRect")]
        pub set_window_rect: bool,
        #[serde(rename = "userAgent")]
        pub user_agent: String,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub proxy: Option<ProxyConfiguration>,
        #[serde(rename = "unhandledPromptBehavior", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub unhandled_prompt_behavior: Option<UserPromptHandler>,
        #[serde(rename = "webSocketUrl", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub web_socket_url: Option<String>,
        #[serde(flatten)]
        pub extensible: serde_json::Map<String, serde_json::Value>,
    }

    impl serde::Serialize for CapabilityResponse {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            CapabilityResponse::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for CapabilityResponse {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            CapabilityResponse::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.DirectProxyConfiguration`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct DirectProxyConfiguration {
        #[serde(rename = "proxyType")]
        pub proxy_type: DirectProxyConfigurationProxyType,
        #[serde(flatten)]
        pub extensible: serde_json::Map<String, serde_json::Value>,
    }

    impl serde::Serialize for DirectProxyConfiguration {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            DirectProxyConfiguration::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for DirectProxyConfiguration {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            DirectProxyConfiguration::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.DirectProxyConfiguration#ProxyType`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum DirectProxyConfigurationProxyType {
        #[serde(rename = "direct")]
        Direct,
    }

    impl DirectProxyConfigurationProxyType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Direct => "direct",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.EndResult`
    pub type EndResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.ManualProxyConfiguration`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ManualProxyConfiguration {
        #[serde(rename = "proxyType")]
        pub proxy_type: ManualProxyConfigurationProxyType,
        #[serde(rename = "httpProxy", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub http_proxy: Option<String>,
        #[serde(rename = "sslProxy", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub ssl_proxy: Option<String>,
        #[serde(rename = "socksProxy", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub socks_proxy: Option<String>,
        #[serde(rename = "socksVersion", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub socks_version: Option<ManualProxyConfigurationSocksVersion>,
        #[serde(rename = "noProxy", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub no_proxy: Option<Vec<String>>,
        #[serde(flatten)]
        pub extensible: serde_json::Map<String, serde_json::Value>,
    }

    impl serde::Serialize for ManualProxyConfiguration {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ManualProxyConfiguration::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ManualProxyConfiguration {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ManualProxyConfiguration::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.ManualProxyConfiguration#ProxyType`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ManualProxyConfigurationProxyType {
        #[serde(rename = "manual")]
        Manual,
    }

    impl ManualProxyConfigurationProxyType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Manual => "manual",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.ManualProxyConfiguration#SocksVersion`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
    pub struct ManualProxyConfigurationSocksVersion(u64);

    impl ManualProxyConfigurationSocksVersion {
        pub const MIN: u64 = 0;
        pub const MAX: u64 = 255;

        #[must_use]
        pub fn new(value: u64) -> Option<Self> {
            if value <= Self::MAX {
                Some(Self(value))
            } else {
                None
            }
        }

        #[must_use]
        pub fn saturating(value: u64) -> Self {
            Self(value.min(Self::MAX))
        }

        #[must_use]
        pub fn get(self) -> u64 {
            self.0
        }
    }

    impl serde::Serialize for ManualProxyConfigurationSocksVersion {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            serde::Serialize::serialize(&self.0, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ManualProxyConfigurationSocksVersion {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = crate::integer(deserializer)?;
            u64::try_from(value).ok().and_then(Self::new).ok_or_else(|| serde::de::Error::custom(format!("ManualProxyConfigurationSocksVersion must be in [0, 255]: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.NewParameters`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct NewParameters {
        pub capabilities: CapabilitiesRequest,
    }

    impl serde::Serialize for NewParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            NewParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for NewParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            NewParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.NewResult`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct NewResult {
        #[serde(rename = "sessionId")]
        pub session_id: String,
        pub capabilities: CapabilityResponse,
    }

    impl serde::Serialize for NewResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            NewResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for NewResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            NewResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.PacProxyConfiguration`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct PacProxyConfiguration {
        #[serde(rename = "proxyType")]
        pub proxy_type: PacProxyConfigurationProxyType,
        #[serde(rename = "proxyAutoconfigUrl")]
        pub proxy_autoconfig_url: String,
        #[serde(flatten)]
        pub extensible: serde_json::Map<String, serde_json::Value>,
    }

    impl serde::Serialize for PacProxyConfiguration {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            PacProxyConfiguration::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PacProxyConfiguration {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            PacProxyConfiguration::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.PacProxyConfiguration#ProxyType`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum PacProxyConfigurationProxyType {
        #[serde(rename = "pac")]
        Pac,
    }

    impl PacProxyConfigurationProxyType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Pac => "pac",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.ProxyConfiguration`
    #[derive(Clone, Debug, PartialEq)]
    pub enum ProxyConfiguration {
        AutodetectProxyConfiguration(AutodetectProxyConfiguration),
        DirectProxyConfiguration(DirectProxyConfiguration),
        ManualProxyConfiguration(ManualProxyConfiguration),
        PacProxyConfiguration(PacProxyConfiguration),
        SystemProxyConfiguration(SystemProxyConfiguration),
    }

    impl serde::Serialize for ProxyConfiguration {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::AutodetectProxyConfiguration(value) => value.serialize(serializer),
                Self::DirectProxyConfiguration(value) => value.serialize(serializer),
                Self::ManualProxyConfiguration(value) => value.serialize(serializer),
                Self::PacProxyConfiguration(value) => value.serialize(serializer),
                Self::SystemProxyConfiguration(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for ProxyConfiguration {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            match value.get("proxyType").and_then(serde_json::Value::as_str) {
                Some("autodetect") => serde_json::from_value(value).map(Self::AutodetectProxyConfiguration).map_err(serde::de::Error::custom),
                Some("direct") => serde_json::from_value(value).map(Self::DirectProxyConfiguration).map_err(serde::de::Error::custom),
                Some("manual") => serde_json::from_value(value).map(Self::ManualProxyConfiguration).map_err(serde::de::Error::custom),
                Some("pac") => serde_json::from_value(value).map(Self::PacProxyConfiguration).map_err(serde::de::Error::custom),
                Some("system") => serde_json::from_value(value).map(Self::SystemProxyConfiguration).map_err(serde::de::Error::custom),
                _ => Err(serde::de::Error::custom(format!("ProxyConfiguration has no variant for {}: {value}", "proxyType"))),
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.StatusResult`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct StatusResult {
        pub ready: bool,
        pub message: String,
    }

    impl serde::Serialize for StatusResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            StatusResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for StatusResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            StatusResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.SubscribeParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SubscribeParameters {
        pub events: crate::NonEmpty<String>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub contexts: Option<crate::NonEmpty<crate::browsing_context::BrowsingContext>>,
        #[serde(rename = "userContexts", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_contexts: Option<crate::NonEmpty<crate::browser::UserContext>>,
    }

    impl serde::Serialize for SubscribeParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SubscribeParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SubscribeParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SubscribeParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.SubscribeResult`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SubscribeResult {
        pub subscription: Subscription,
    }

    impl serde::Serialize for SubscribeResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SubscribeResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SubscribeResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SubscribeResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.Subscription`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct Subscription(pub String);

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.SystemProxyConfiguration`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SystemProxyConfiguration {
        #[serde(rename = "proxyType")]
        pub proxy_type: SystemProxyConfigurationProxyType,
        #[serde(flatten)]
        pub extensible: serde_json::Map<String, serde_json::Value>,
    }

    impl serde::Serialize for SystemProxyConfiguration {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SystemProxyConfiguration::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SystemProxyConfiguration {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SystemProxyConfiguration::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.SystemProxyConfiguration#ProxyType`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum SystemProxyConfigurationProxyType {
        #[serde(rename = "system")]
        System,
    }

    impl SystemProxyConfigurationProxyType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::System => "system",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.UnsubscribeByAttributesRequest`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct UnsubscribeByAttributesRequest {
        pub events: crate::NonEmpty<String>,
    }

    impl serde::Serialize for UnsubscribeByAttributesRequest {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            UnsubscribeByAttributesRequest::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for UnsubscribeByAttributesRequest {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            UnsubscribeByAttributesRequest::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.UnsubscribeByIDRequest`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct UnsubscribeByIdRequest {
        pub subscriptions: crate::NonEmpty<Subscription>,
    }

    impl serde::Serialize for UnsubscribeByIdRequest {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            UnsubscribeByIdRequest::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for UnsubscribeByIdRequest {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            UnsubscribeByIdRequest::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.UnsubscribeParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq)]
    pub enum UnsubscribeParameters {
        UnsubscribeByAttributesRequest(UnsubscribeByAttributesRequest),
        UnsubscribeByIdRequest(UnsubscribeByIdRequest),
    }

    impl serde::Serialize for UnsubscribeParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::UnsubscribeByAttributesRequest(value) => value.serialize(serializer),
                Self::UnsubscribeByIdRequest(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for UnsubscribeParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            if value.get("events").is_some() {
                return serde_json::from_value(value).map(Self::UnsubscribeByAttributesRequest).map_err(serde::de::Error::custom);
            }
            if value.get("subscriptions").is_some() {
                return serde_json::from_value(value).map(Self::UnsubscribeByIdRequest).map_err(serde::de::Error::custom);
            }
            Err(serde::de::Error::custom(format!("UnsubscribeParameters needs one of events, subscriptions: {value}")))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.UnsubscribeResult`
    pub type UnsubscribeResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.UserPromptHandler`
    #[derive(Clone, Debug, Default, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct UserPromptHandler {
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub alert: Option<UserPromptHandlerType>,
        #[serde(rename = "beforeUnload", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub before_unload: Option<UserPromptHandlerType>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub confirm: Option<UserPromptHandlerType>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub default: Option<UserPromptHandlerType>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub file: Option<UserPromptHandlerType>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub prompt: Option<UserPromptHandlerType>,
    }

    impl serde::Serialize for UserPromptHandler {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            UserPromptHandler::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for UserPromptHandler {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            UserPromptHandler::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.UserPromptHandlerType`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum UserPromptHandlerType {
        #[serde(rename = "accept")]
        Accept,
        #[serde(rename = "dismiss")]
        Dismiss,
        #[serde(rename = "ignore")]
        Ignore,
    }

    impl UserPromptHandlerType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Accept => "accept",
                Self::Dismiss => "dismiss",
                Self::Ignore => "ignore",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.end`
    #[derive(Clone, Copy, Debug)]
    pub struct End;

    impl crate::Method for End {
        const NAME: &'static str = "session.end";
        type Params = crate::EmptyParams;
        type Result = EndResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.new`
    #[derive(Clone, Copy, Debug)]
    pub struct New;

    impl crate::Method for New {
        const NAME: &'static str = "session.new";
        type Params = NewParameters;
        type Result = NewResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.status`
    #[derive(Clone, Copy, Debug)]
    pub struct Status;

    impl crate::Method for Status {
        const NAME: &'static str = "session.status";
        type Params = crate::EmptyParams;
        type Result = StatusResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.subscribe`
    #[derive(Clone, Copy, Debug)]
    pub struct Subscribe;

    impl crate::Method for Subscribe {
        const NAME: &'static str = "session.subscribe";
        type Params = SubscribeParameters;
        type Result = SubscribeResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.unsubscribe`
    #[derive(Clone, Copy, Debug)]
    pub struct Unsubscribe;

    impl crate::Method for Unsubscribe {
        const NAME: &'static str = "session.unsubscribe";
        type Params = UnsubscribeParameters;
        type Result = UnsubscribeResult;
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.end`
        End(crate::EmptyParams),
        /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.new`
        New(NewParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.status`
        Status(crate::EmptyParams),
        /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.subscribe`
        Subscribe(SubscribeParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-session> — `session.unsubscribe`
        Unsubscribe(UnsubscribeParameters),
    }

    impl Command {
        pub(crate) fn parse(method: &str, params: serde_json::Value) -> core::result::Result<Self, crate::CommandError> {
            match method {
                "session.end" => serde_json::from_value(params).map(Self::End).map_err(crate::CommandError::InvalidParams),
                "session.new" => serde_json::from_value(params).map(Self::New).map_err(crate::CommandError::InvalidParams),
                "session.status" => serde_json::from_value(params).map(Self::Status).map_err(crate::CommandError::InvalidParams),
                "session.subscribe" => serde_json::from_value(params).map(Self::Subscribe).map_err(crate::CommandError::InvalidParams),
                "session.unsubscribe" => serde_json::from_value(params).map(Self::Unsubscribe).map_err(crate::CommandError::InvalidParams),
                _ => Err(crate::CommandError::UnknownCommand),
            }
        }
    }
}

#[rustfmt::skip]
pub mod storage {
    /// <https://w3c.github.io/webdriver-bidi/#module-storage> — `storage.BrowsingContextPartitionDescriptor`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct BrowsingContextPartitionDescriptor {
        pub r#type: BrowsingContextPartitionDescriptorType,
        pub context: crate::browsing_context::BrowsingContext,
    }

    impl serde::Serialize for BrowsingContextPartitionDescriptor {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            BrowsingContextPartitionDescriptor::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for BrowsingContextPartitionDescriptor {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            BrowsingContextPartitionDescriptor::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-storage> — `storage.BrowsingContextPartitionDescriptor#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum BrowsingContextPartitionDescriptorType {
        #[serde(rename = "context")]
        Context,
    }

    impl BrowsingContextPartitionDescriptorType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Context => "context",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-storage> — `storage.CookieFilter`
    #[derive(Clone, Debug, Default, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct CookieFilter {
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub value: Option<crate::network::BytesValue>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub domain: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub path: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub size: Option<crate::JsUint>,
        #[serde(rename = "httpOnly", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub http_only: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub secure: Option<bool>,
        #[serde(rename = "sameSite", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub same_site: Option<crate::network::SameSite>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub expiry: Option<crate::JsUint>,
        #[serde(flatten)]
        pub extensible: serde_json::Map<String, serde_json::Value>,
    }

    impl serde::Serialize for CookieFilter {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            CookieFilter::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for CookieFilter {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            CookieFilter::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-storage> — `storage.DeleteCookiesParameters`
    #[derive(Clone, Debug, Default, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct DeleteCookiesParameters {
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub filter: Option<CookieFilter>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub partition: Option<PartitionDescriptor>,
    }

    impl serde::Serialize for DeleteCookiesParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            DeleteCookiesParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for DeleteCookiesParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            DeleteCookiesParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-storage> — `storage.DeleteCookiesResult`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct DeleteCookiesResult {
        #[serde(rename = "partitionKey")]
        pub partition_key: PartitionKey,
    }

    impl serde::Serialize for DeleteCookiesResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            DeleteCookiesResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for DeleteCookiesResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            DeleteCookiesResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-storage> — `storage.GetCookiesParameters`
    #[derive(Clone, Debug, Default, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct GetCookiesParameters {
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub filter: Option<CookieFilter>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub partition: Option<PartitionDescriptor>,
    }

    impl serde::Serialize for GetCookiesParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            GetCookiesParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for GetCookiesParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            GetCookiesParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-storage> — `storage.GetCookiesResult`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct GetCookiesResult {
        pub cookies: Vec<crate::network::Cookie>,
        #[serde(rename = "partitionKey")]
        pub partition_key: PartitionKey,
    }

    impl serde::Serialize for GetCookiesResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            GetCookiesResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for GetCookiesResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            GetCookiesResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-storage> — `storage.PartialCookie`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct PartialCookie {
        pub name: String,
        pub value: crate::network::BytesValue,
        pub domain: String,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub path: Option<String>,
        #[serde(rename = "httpOnly", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub http_only: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub secure: Option<bool>,
        #[serde(rename = "sameSite", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub same_site: Option<crate::network::SameSite>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub expiry: Option<crate::JsUint>,
        #[serde(flatten)]
        pub extensible: serde_json::Map<String, serde_json::Value>,
    }

    impl serde::Serialize for PartialCookie {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            PartialCookie::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PartialCookie {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            PartialCookie::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-storage> — `storage.PartitionDescriptor`
    #[derive(Clone, Debug, PartialEq)]
    pub enum PartitionDescriptor {
        BrowsingContextPartitionDescriptor(BrowsingContextPartitionDescriptor),
        StorageKeyPartitionDescriptor(StorageKeyPartitionDescriptor),
    }

    impl serde::Serialize for PartitionDescriptor {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::BrowsingContextPartitionDescriptor(value) => value.serialize(serializer),
                Self::StorageKeyPartitionDescriptor(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for PartitionDescriptor {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            match value.get("type").and_then(serde_json::Value::as_str) {
                Some("context") => serde_json::from_value(value).map(Self::BrowsingContextPartitionDescriptor).map_err(serde::de::Error::custom),
                Some("storageKey") => serde_json::from_value(value).map(Self::StorageKeyPartitionDescriptor).map_err(serde::de::Error::custom),
                _ => Err(serde::de::Error::custom(format!("PartitionDescriptor has no variant for {}: {value}", "type"))),
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-storage> — `storage.PartitionKey`
    #[derive(Clone, Debug, Default, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct PartitionKey {
        #[serde(rename = "userContext", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_context: Option<String>,
        #[serde(rename = "sourceOrigin", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub source_origin: Option<String>,
        #[serde(flatten)]
        pub extensible: serde_json::Map<String, serde_json::Value>,
    }

    impl serde::Serialize for PartitionKey {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            PartitionKey::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for PartitionKey {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            PartitionKey::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-storage> — `storage.SetCookieParameters`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetCookieParameters {
        pub cookie: PartialCookie,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub partition: Option<PartitionDescriptor>,
    }

    impl serde::Serialize for SetCookieParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetCookieParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetCookieParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetCookieParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-storage> — `storage.SetCookieResult`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SetCookieResult {
        #[serde(rename = "partitionKey")]
        pub partition_key: PartitionKey,
    }

    impl serde::Serialize for SetCookieResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SetCookieResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SetCookieResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SetCookieResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-storage> — `storage.StorageKeyPartitionDescriptor`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct StorageKeyPartitionDescriptor {
        pub r#type: StorageKeyPartitionDescriptorType,
        #[serde(rename = "userContext", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub user_context: Option<String>,
        #[serde(rename = "sourceOrigin", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub source_origin: Option<String>,
        #[serde(flatten)]
        pub extensible: serde_json::Map<String, serde_json::Value>,
    }

    impl serde::Serialize for StorageKeyPartitionDescriptor {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            StorageKeyPartitionDescriptor::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for StorageKeyPartitionDescriptor {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            StorageKeyPartitionDescriptor::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-storage> — `storage.StorageKeyPartitionDescriptor#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum StorageKeyPartitionDescriptorType {
        #[serde(rename = "storageKey")]
        StorageKey,
    }

    impl StorageKeyPartitionDescriptorType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::StorageKey => "storageKey",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-storage> — `storage.deleteCookies`
    #[derive(Clone, Copy, Debug)]
    pub struct DeleteCookies;

    impl crate::Method for DeleteCookies {
        const NAME: &'static str = "storage.deleteCookies";
        type Params = DeleteCookiesParameters;
        type Result = DeleteCookiesResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-storage> — `storage.getCookies`
    #[derive(Clone, Copy, Debug)]
    pub struct GetCookies;

    impl crate::Method for GetCookies {
        const NAME: &'static str = "storage.getCookies";
        type Params = GetCookiesParameters;
        type Result = GetCookiesResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-storage> — `storage.setCookie`
    #[derive(Clone, Copy, Debug)]
    pub struct SetCookie;

    impl crate::Method for SetCookie {
        const NAME: &'static str = "storage.setCookie";
        type Params = SetCookieParameters;
        type Result = SetCookieResult;
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://w3c.github.io/webdriver-bidi/#module-storage> — `storage.deleteCookies`
        DeleteCookies(DeleteCookiesParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-storage> — `storage.getCookies`
        GetCookies(GetCookiesParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-storage> — `storage.setCookie`
        SetCookie(SetCookieParameters),
    }

    impl Command {
        pub(crate) fn parse(method: &str, params: serde_json::Value) -> core::result::Result<Self, crate::CommandError> {
            match method {
                "storage.deleteCookies" => serde_json::from_value(params).map(Self::DeleteCookies).map_err(crate::CommandError::InvalidParams),
                "storage.getCookies" => serde_json::from_value(params).map(Self::GetCookies).map_err(crate::CommandError::InvalidParams),
                "storage.setCookie" => serde_json::from_value(params).map(Self::SetCookie).map_err(crate::CommandError::InvalidParams),
                _ => Err(crate::CommandError::UnknownCommand),
            }
        }
    }
}

#[rustfmt::skip]
pub mod tinybrowser_extension_test {
    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.extensionTest.ConfigureParameters`
    #[derive(Clone, Debug, Default, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ConfigureParameters {
        #[serde(rename = "customArg", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub custom_arg: Option<String>,
        #[serde(rename = "testServerPort", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub test_server_port: Option<crate::JsUint>,
        #[serde(rename = "testDataDirectory", default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub test_data_directory: Option<String>,
    }

    impl serde::Serialize for ConfigureParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ConfigureParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ConfigureParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ConfigureParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.extensionTest.ConfigureResult`
    pub type ConfigureResult = crate::EmptyResult;

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.extensionTest.FinishedParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct FinishedParameters {
        #[serde(rename = "testName")]
        pub test_name: String,
        pub passed: bool,
        #[serde(rename = "remainingTests")]
        pub remaining_tests: crate::JsUint,
        #[serde(rename = "assertionDescription")]
        pub assertion_description: String,
        #[serde(deserialize_with = "crate::required")]
        pub message: crate::Nullable<String>,
    }

    impl serde::Serialize for FinishedParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            FinishedParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for FinishedParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            FinishedParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.extensionTest.LogParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct LogParameters {
        pub message: String,
    }

    impl serde::Serialize for LogParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            LogParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for LogParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            LogParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.extensionTest.MessageParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct MessageParameters {
        pub id: crate::JsUint,
        pub message: String,
    }

    impl serde::Serialize for MessageParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            MessageParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for MessageParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            MessageParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.extensionTest.ReplyMessageParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ReplyMessageParameters {
        pub id: crate::JsUint,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub response: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub error: Option<String>,
    }

    impl serde::Serialize for ReplyMessageParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ReplyMessageParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ReplyMessageParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ReplyMessageParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.extensionTest.ReplyMessageResult`
    pub type ReplyMessageResult = crate::EmptyResult;

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.extensionTest.ResultParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ResultParameters {
        pub passed: bool,
        #[serde(deserialize_with = "crate::required")]
        pub message: crate::Nullable<String>,
    }

    impl serde::Serialize for ResultParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ResultParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ResultParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ResultParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.extensionTest.ScriptResultParameters`
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ScriptResultParameters {
        pub result: serde_json::Value,
    }

    impl serde::Serialize for ScriptResultParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ScriptResultParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ScriptResultParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ScriptResultParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.extensionTest.SendMessageParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct SendMessageParameters {
        pub extension: String,
        pub message: String,
        #[serde(rename = "lastMessage")]
        pub last_message: bool,
    }

    impl serde::Serialize for SendMessageParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            SendMessageParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for SendMessageParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            SendMessageParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.extensionTest.SendMessageResult`
    pub type SendMessageResult = crate::EmptyResult;

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.extensionTest.StartedParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct StartedParameters {
        #[serde(rename = "testName")]
        pub test_name: String,
    }

    impl serde::Serialize for StartedParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            StartedParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for StartedParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            StartedParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser:extensionTest.configure`
    #[derive(Clone, Copy, Debug)]
    pub struct Configure;

    impl crate::Method for Configure {
        const NAME: &'static str = "tinybrowser:extensionTest.configure";
        type Params = ConfigureParameters;
        type Result = ConfigureResult;
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser:extensionTest.replyMessage`
    #[derive(Clone, Copy, Debug)]
    pub struct ReplyMessage;

    impl crate::Method for ReplyMessage {
        const NAME: &'static str = "tinybrowser:extensionTest.replyMessage";
        type Params = ReplyMessageParameters;
        type Result = ReplyMessageResult;
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser:extensionTest.sendMessage`
    #[derive(Clone, Copy, Debug)]
    pub struct SendMessage;

    impl crate::Method for SendMessage {
        const NAME: &'static str = "tinybrowser:extensionTest.sendMessage";
        type Params = SendMessageParameters;
        type Result = SendMessageResult;
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser:extensionTest.finished`
    #[derive(Clone, Copy, Debug)]
    pub struct Finished;

    impl crate::EventMethod for Finished {
        const METHOD: &'static str = "tinybrowser:extensionTest.finished";
        type Params = FinishedParameters;
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser:extensionTest.log`
    #[derive(Clone, Copy, Debug)]
    pub struct Log;

    impl crate::EventMethod for Log {
        const METHOD: &'static str = "tinybrowser:extensionTest.log";
        type Params = LogParameters;
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser:extensionTest.message`
    #[derive(Clone, Copy, Debug)]
    pub struct Message;

    impl crate::EventMethod for Message {
        const METHOD: &'static str = "tinybrowser:extensionTest.message";
        type Params = MessageParameters;
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser:extensionTest.result`
    #[derive(Clone, Copy, Debug)]
    pub struct Result;

    impl crate::EventMethod for Result {
        const METHOD: &'static str = "tinybrowser:extensionTest.result";
        type Params = ResultParameters;
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser:extensionTest.scriptResult`
    #[derive(Clone, Copy, Debug)]
    pub struct ScriptResult;

    impl crate::EventMethod for ScriptResult {
        const METHOD: &'static str = "tinybrowser:extensionTest.scriptResult";
        type Params = ScriptResultParameters;
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser:extensionTest.started`
    #[derive(Clone, Copy, Debug)]
    pub struct Started;

    impl crate::EventMethod for Started {
        const METHOD: &'static str = "tinybrowser:extensionTest.started";
        type Params = StartedParameters;
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser:extensionTest.configure`
        Configure(ConfigureParameters),
        /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser:extensionTest.replyMessage`
        ReplyMessage(ReplyMessageParameters),
        /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser:extensionTest.sendMessage`
        SendMessage(SendMessageParameters),
    }

    impl Command {
        pub(crate) fn parse(method: &str, params: serde_json::Value) -> core::result::Result<Self, crate::CommandError> {
            match method {
                "tinybrowser:extensionTest.configure" => serde_json::from_value(params).map(Self::Configure).map_err(crate::CommandError::InvalidParams),
                "tinybrowser:extensionTest.replyMessage" => serde_json::from_value(params).map(Self::ReplyMessage).map_err(crate::CommandError::InvalidParams),
                "tinybrowser:extensionTest.sendMessage" => serde_json::from_value(params).map(Self::SendMessage).map_err(crate::CommandError::InvalidParams),
                _ => Err(crate::CommandError::UnknownCommand),
            }
        }
    }
}

#[rustfmt::skip]
pub mod tinybrowser_web_extension {
    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.webExtension.ActionStateParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ActionStateParameters {
        pub extension: String,
        #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
        pub tab: Option<crate::JsUint>,
    }

    impl serde::Serialize for ActionStateParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ActionStateParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ActionStateParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ActionStateParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.webExtension.ActionStateResult`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ActionStateResult {
        pub extension: String,
        #[serde(deserialize_with = "crate::required")]
        pub tab: crate::Nullable<crate::JsUint>,
        #[serde(rename = "badgeText")]
        pub badge_text: String,
        #[serde(rename = "badgeBackgroundColor", deserialize_with = "crate::required")]
        pub badge_background_color: crate::Nullable<(crate::JsUint, crate::JsUint, crate::JsUint, crate::JsUint)>,
        #[serde(rename = "badgeTextColor", deserialize_with = "crate::required")]
        pub badge_text_color: crate::Nullable<(crate::JsUint, crate::JsUint, crate::JsUint, crate::JsUint)>,
        #[serde(deserialize_with = "crate::required")]
        pub title: crate::Nullable<String>,
        #[serde(deserialize_with = "crate::required")]
        pub popup: crate::Nullable<String>,
        pub enabled: bool,
    }

    impl serde::Serialize for ActionStateResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ActionStateResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ActionStateResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ActionStateResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.webExtension.ExtensionArchivePath`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ExtensionArchivePath {
        pub r#type: ExtensionArchivePathType,
        pub path: String,
    }

    impl serde::Serialize for ExtensionArchivePath {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ExtensionArchivePath::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ExtensionArchivePath {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ExtensionArchivePath::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.webExtension.ExtensionArchivePath#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ExtensionArchivePathType {
        #[serde(rename = "archivePath")]
        ArchivePath,
    }

    impl ExtensionArchivePathType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::ArchivePath => "archivePath",
            }
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.webExtension.ExtensionBase64`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ExtensionBase64 {
        pub r#type: ExtensionBase64Type,
        pub value: String,
    }

    impl serde::Serialize for ExtensionBase64 {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ExtensionBase64::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ExtensionBase64 {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ExtensionBase64::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.webExtension.ExtensionBase64#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ExtensionBase64Type {
        #[serde(rename = "base64")]
        Base64,
    }

    impl ExtensionBase64Type {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Base64 => "base64",
            }
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.webExtension.ExtensionData`
    #[derive(Clone, Debug, Eq, Hash, PartialEq)]
    pub enum ExtensionData {
        ExtensionPath(ExtensionPath),
        ExtensionArchivePath(ExtensionArchivePath),
        ExtensionBase64(ExtensionBase64),
        ExtensionWebStore(ExtensionWebStore),
    }

    impl serde::Serialize for ExtensionData {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::ExtensionPath(value) => value.serialize(serializer),
                Self::ExtensionArchivePath(value) => value.serialize(serializer),
                Self::ExtensionBase64(value) => value.serialize(serializer),
                Self::ExtensionWebStore(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for ExtensionData {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            match value.get("type").and_then(serde_json::Value::as_str) {
                Some("path") => serde_json::from_value(value).map(Self::ExtensionPath).map_err(serde::de::Error::custom),
                Some("archivePath") => serde_json::from_value(value).map(Self::ExtensionArchivePath).map_err(serde::de::Error::custom),
                Some("base64") => serde_json::from_value(value).map(Self::ExtensionBase64).map_err(serde::de::Error::custom),
                Some("webStore") => serde_json::from_value(value).map(Self::ExtensionWebStore).map_err(serde::de::Error::custom),
                _ => Err(serde::de::Error::custom(format!("ExtensionData has no variant for {}: {value}", "type"))),
            }
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.webExtension.ExtensionInfo`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ExtensionInfo {
        pub id: String,
        pub name: String,
        pub version: String,
        pub lifetime: ExtensionInfoLifetime,
        pub source: ExtensionInfoSource,
    }

    impl serde::Serialize for ExtensionInfo {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ExtensionInfo::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ExtensionInfo {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ExtensionInfo::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.webExtension.ExtensionInfo#Lifetime`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ExtensionInfoLifetime {
        #[serde(rename = "persistent")]
        Persistent,
        #[serde(rename = "session")]
        Session,
    }

    impl ExtensionInfoLifetime {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Persistent => "persistent",
                Self::Session => "session",
            }
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.webExtension.ExtensionInfo#Source`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ExtensionInfoSource {
        #[serde(rename = "unpacked")]
        Unpacked,
        #[serde(rename = "archive")]
        Archive,
        #[serde(rename = "webStore")]
        WebStore,
    }

    impl ExtensionInfoSource {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Unpacked => "unpacked",
                Self::Archive => "archive",
                Self::WebStore => "webStore",
            }
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.webExtension.ExtensionPath`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ExtensionPath {
        pub r#type: ExtensionPathType,
        pub path: String,
    }

    impl serde::Serialize for ExtensionPath {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ExtensionPath::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ExtensionPath {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ExtensionPath::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.webExtension.ExtensionPath#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ExtensionPathType {
        #[serde(rename = "path")]
        Path,
    }

    impl ExtensionPathType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Path => "path",
            }
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.webExtension.ExtensionWebStore`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ExtensionWebStore {
        pub r#type: ExtensionWebStoreType,
        pub id: String,
    }

    impl serde::Serialize for ExtensionWebStore {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ExtensionWebStore::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ExtensionWebStore {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ExtensionWebStore::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.webExtension.ExtensionWebStore#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ExtensionWebStoreType {
        #[serde(rename = "webStore")]
        WebStore,
    }

    impl ExtensionWebStoreType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::WebStore => "webStore",
            }
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.webExtension.GetExtensionsResult`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct GetExtensionsResult {
        pub extensions: Vec<ExtensionInfo>,
    }

    impl serde::Serialize for GetExtensionsResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            GetExtensionsResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for GetExtensionsResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            GetExtensionsResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.webExtension.Grant`
    #[derive(Clone, Debug, Eq, Hash, PartialEq)]
    pub enum Grant {
        Declared,
        ListedGrant(ListedGrant),
    }

    impl serde::Serialize for Grant {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::Declared => serializer.serialize_str("declared"),
                Self::ListedGrant(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for Grant {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            if value == serde_json::json!("declared") {
                return Ok(Self::Declared);
            }
            if let Ok(parsed) = serde_json::from_value(value.clone()) {
                return Ok(Self::ListedGrant(parsed));
            }
            Err(serde::de::Error::custom(format!("Grant matches none of its variants: {value}")))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.webExtension.InstallParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct InstallParameters {
        #[serde(rename = "extensionData")]
        pub extension_data: ExtensionData,
        pub grant: Grant,
    }

    impl serde::Serialize for InstallParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            InstallParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for InstallParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            InstallParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.webExtension.InstallResult`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct InstallResult {
        pub extension: String,
    }

    impl serde::Serialize for InstallResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            InstallResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for InstallResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            InstallResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.webExtension.ListedGrant`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ListedGrant {
        pub permissions: Vec<String>,
        #[serde(rename = "hostPermissions")]
        pub host_permissions: Vec<String>,
    }

    impl serde::Serialize for ListedGrant {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ListedGrant::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ListedGrant {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ListedGrant::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.webExtension.TriggerActionParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct TriggerActionParameters {
        pub extension: String,
        pub context: String,
    }

    impl serde::Serialize for TriggerActionParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            TriggerActionParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for TriggerActionParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            TriggerActionParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser.webExtension.TriggerActionResult`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct TriggerActionResult {
        #[serde(deserialize_with = "crate::required")]
        pub context: crate::Nullable<String>,
    }

    impl serde::Serialize for TriggerActionResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            TriggerActionResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for TriggerActionResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            TriggerActionResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser:webExtension.actionState`
    #[derive(Clone, Copy, Debug)]
    pub struct ActionState;

    impl crate::Method for ActionState {
        const NAME: &'static str = "tinybrowser:webExtension.actionState";
        type Params = ActionStateParameters;
        type Result = ActionStateResult;
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser:webExtension.getExtensions`
    #[derive(Clone, Copy, Debug)]
    pub struct GetExtensions;

    impl crate::Method for GetExtensions {
        const NAME: &'static str = "tinybrowser:webExtension.getExtensions";
        type Params = crate::EmptyParams;
        type Result = GetExtensionsResult;
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser:webExtension.install`
    #[derive(Clone, Copy, Debug)]
    pub struct Install;

    impl crate::Method for Install {
        const NAME: &'static str = "tinybrowser:webExtension.install";
        type Params = InstallParameters;
        type Result = InstallResult;
    }

    /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser:webExtension.triggerAction`
    #[derive(Clone, Copy, Debug)]
    pub struct TriggerAction;

    impl crate::Method for TriggerAction {
        const NAME: &'static str = "tinybrowser:webExtension.triggerAction";
        type Params = TriggerActionParameters;
        type Result = TriggerActionResult;
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser:webExtension.actionState`
        ActionState(ActionStateParameters),
        /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser:webExtension.getExtensions`
        GetExtensions(crate::EmptyParams),
        /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser:webExtension.install`
        Install(InstallParameters),
        /// <https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl> — `tinybrowser:webExtension.triggerAction`
        TriggerAction(TriggerActionParameters),
    }

    impl Command {
        pub(crate) fn parse(method: &str, params: serde_json::Value) -> core::result::Result<Self, crate::CommandError> {
            match method {
                "tinybrowser:webExtension.actionState" => serde_json::from_value(params).map(Self::ActionState).map_err(crate::CommandError::InvalidParams),
                "tinybrowser:webExtension.getExtensions" => serde_json::from_value(params).map(Self::GetExtensions).map_err(crate::CommandError::InvalidParams),
                "tinybrowser:webExtension.install" => serde_json::from_value(params).map(Self::Install).map_err(crate::CommandError::InvalidParams),
                "tinybrowser:webExtension.triggerAction" => serde_json::from_value(params).map(Self::TriggerAction).map_err(crate::CommandError::InvalidParams),
                _ => Err(crate::CommandError::UnknownCommand),
            }
        }
    }
}

#[rustfmt::skip]
pub mod web_extension {
    /// <https://w3c.github.io/webdriver-bidi/#module-webExtension> — `webExtension.Extension`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct Extension(pub String);

    /// <https://w3c.github.io/webdriver-bidi/#module-webExtension> — `webExtension.ExtensionArchivePath`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ExtensionArchivePath {
        pub r#type: ExtensionArchivePathType,
        pub path: String,
    }

    impl serde::Serialize for ExtensionArchivePath {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ExtensionArchivePath::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ExtensionArchivePath {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ExtensionArchivePath::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-webExtension> — `webExtension.ExtensionArchivePath#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ExtensionArchivePathType {
        #[serde(rename = "archivePath")]
        ArchivePath,
    }

    impl ExtensionArchivePathType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::ArchivePath => "archivePath",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-webExtension> — `webExtension.ExtensionBase64Encoded`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ExtensionBase64Encoded {
        pub r#type: ExtensionBase64EncodedType,
        pub value: String,
    }

    impl serde::Serialize for ExtensionBase64Encoded {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ExtensionBase64Encoded::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ExtensionBase64Encoded {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ExtensionBase64Encoded::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-webExtension> — `webExtension.ExtensionBase64Encoded#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ExtensionBase64EncodedType {
        #[serde(rename = "base64")]
        Base64,
    }

    impl ExtensionBase64EncodedType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Base64 => "base64",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-webExtension> — `webExtension.ExtensionData`
    #[derive(Clone, Debug, Eq, Hash, PartialEq)]
    pub enum ExtensionData {
        ExtensionArchivePath(ExtensionArchivePath),
        ExtensionBase64Encoded(ExtensionBase64Encoded),
        ExtensionPath(ExtensionPath),
    }

    impl serde::Serialize for ExtensionData {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            match self {
                Self::ExtensionArchivePath(value) => value.serialize(serializer),
                Self::ExtensionBase64Encoded(value) => value.serialize(serializer),
                Self::ExtensionPath(value) => value.serialize(serializer),
            }
        }
    }

    impl<'de> serde::Deserialize<'de> for ExtensionData {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
            match value.get("type").and_then(serde_json::Value::as_str) {
                Some("archivePath") => serde_json::from_value(value).map(Self::ExtensionArchivePath).map_err(serde::de::Error::custom),
                Some("base64") => serde_json::from_value(value).map(Self::ExtensionBase64Encoded).map_err(serde::de::Error::custom),
                Some("path") => serde_json::from_value(value).map(Self::ExtensionPath).map_err(serde::de::Error::custom),
                _ => Err(serde::de::Error::custom(format!("ExtensionData has no variant for {}: {value}", "type"))),
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-webExtension> — `webExtension.ExtensionPath`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct ExtensionPath {
        pub r#type: ExtensionPathType,
        pub path: String,
    }

    impl serde::Serialize for ExtensionPath {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            ExtensionPath::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for ExtensionPath {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            ExtensionPath::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-webExtension> — `webExtension.ExtensionPath#Type`
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ExtensionPathType {
        #[serde(rename = "path")]
        Path,
    }

    impl ExtensionPathType {
        #[must_use]
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Path => "path",
            }
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-webExtension> — `webExtension.InstallParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct InstallParameters {
        #[serde(rename = "extensionData")]
        pub extension_data: ExtensionData,
    }

    impl serde::Serialize for InstallParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            InstallParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for InstallParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            InstallParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-webExtension> — `webExtension.InstallResult`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct InstallResult {
        pub extension: Extension,
    }

    impl serde::Serialize for InstallResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            InstallResult::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for InstallResult {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            InstallResult::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-webExtension> — `webExtension.UninstallParameters`
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(remote = "Self")]
    pub struct UninstallParameters {
        pub extension: Extension,
    }

    impl serde::Serialize for UninstallParameters {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
            UninstallParameters::serialize(self, serializer)
        }
    }

    impl<'de> serde::Deserialize<'de> for UninstallParameters {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
            UninstallParameters::deserialize(crate::MapOnly(deserializer))
        }
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-webExtension> — `webExtension.UninstallResult`
    pub type UninstallResult = crate::EmptyResult;

    /// <https://w3c.github.io/webdriver-bidi/#module-webExtension> — `webExtension.install`
    #[derive(Clone, Copy, Debug)]
    pub struct Install;

    impl crate::Method for Install {
        const NAME: &'static str = "webExtension.install";
        type Params = InstallParameters;
        type Result = InstallResult;
    }

    /// <https://w3c.github.io/webdriver-bidi/#module-webExtension> — `webExtension.uninstall`
    #[derive(Clone, Copy, Debug)]
    pub struct Uninstall;

    impl crate::Method for Uninstall {
        const NAME: &'static str = "webExtension.uninstall";
        type Params = UninstallParameters;
        type Result = UninstallResult;
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://w3c.github.io/webdriver-bidi/#module-webExtension> — `webExtension.install`
        Install(InstallParameters),
        /// <https://w3c.github.io/webdriver-bidi/#module-webExtension> — `webExtension.uninstall`
        Uninstall(UninstallParameters),
    }

    impl Command {
        pub(crate) fn parse(method: &str, params: serde_json::Value) -> core::result::Result<Self, crate::CommandError> {
            match method {
                "webExtension.install" => serde_json::from_value(params).map(Self::Install).map_err(crate::CommandError::InvalidParams),
                "webExtension.uninstall" => serde_json::from_value(params).map(Self::Uninstall).map_err(crate::CommandError::InvalidParams),
                _ => Err(crate::CommandError::UnknownCommand),
            }
        }
    }
}

#[rustfmt::skip]
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Browser(browser::Command),
    BrowsingContext(browsing_context::Command),
    Emulation(emulation::Command),
    Input(input::Command),
    Network(network::Command),
    Permissions(permissions::Command),
    Script(script::Command),
    Session(session::Command),
    Storage(storage::Command),
    TinybrowserExtensionTest(tinybrowser_extension_test::Command),
    TinybrowserWebExtension(tinybrowser_web_extension::Command),
    WebExtension(web_extension::Command),
}

#[rustfmt::skip]
impl Command {
    /// <https://w3c.github.io/webdriver-bidi/#handle-an-incoming-message>
    pub fn parse(method: &str, params: serde_json::Value) -> Result<Self, CommandError> {
        match method.rsplit_once('.').map(|(module, _)| module) {
            Some("browser") => browser::Command::parse(method, params).map(Self::Browser),
            Some("browsingContext") => browsing_context::Command::parse(method, params).map(Self::BrowsingContext),
            Some("emulation") => emulation::Command::parse(method, params).map(Self::Emulation),
            Some("input") => input::Command::parse(method, params).map(Self::Input),
            Some("network") => network::Command::parse(method, params).map(Self::Network),
            Some("permissions") => permissions::Command::parse(method, params).map(Self::Permissions),
            Some("script") => script::Command::parse(method, params).map(Self::Script),
            Some("session") => session::Command::parse(method, params).map(Self::Session),
            Some("storage") => storage::Command::parse(method, params).map(Self::Storage),
            Some("tinybrowser:extensionTest") => tinybrowser_extension_test::Command::parse(method, params).map(Self::TinybrowserExtensionTest),
            Some("tinybrowser:webExtension") => tinybrowser_web_extension::Command::parse(method, params).map(Self::TinybrowserWebExtension),
            Some("webExtension") => web_extension::Command::parse(method, params).map(Self::WebExtension),
            _ => Err(CommandError::UnknownCommand),
        }
    }
}

#[rustfmt::skip]
/// <https://w3c.github.io/webdriver-bidi/#protocol> — `CommandResponse`
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct CommandResponse<R> {
    #[serde(rename = "type")]
    pub r#type: CommandResponseType,
    pub id: JsUint,
    pub result: R,
    #[serde(flatten)]
    pub extensible: serde_json::Map<String, serde_json::Value>,
}

#[rustfmt::skip]
/// <https://w3c.github.io/webdriver-bidi/#protocol> — `CommandResponse.type`
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
pub enum CommandResponseType {
    #[serde(rename = "success")]
    Success,
}

#[rustfmt::skip]
impl CommandResponseType {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Success => "success",
        }
    }
}

#[rustfmt::skip]
/// <https://w3c.github.io/webdriver-bidi/#protocol> — `ErrorResponse`
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct ErrorResponse {
    #[serde(rename = "type")]
    pub r#type: ErrorResponseType,
    #[serde(deserialize_with = "crate::required")]
    pub id: Nullable<JsUint>,
    pub error: ErrorCode,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]
    pub stacktrace: Option<String>,
    #[serde(flatten)]
    pub extensible: serde_json::Map<String, serde_json::Value>,
}

#[rustfmt::skip]
/// <https://w3c.github.io/webdriver-bidi/#protocol> — `ErrorResponse.type`
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
pub enum ErrorResponseType {
    #[serde(rename = "error")]
    Error,
}

#[rustfmt::skip]
impl ErrorResponseType {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
        }
    }
}

#[rustfmt::skip]
/// <https://w3c.github.io/webdriver-bidi/#protocol> — `Event`
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct Event<P> {
    #[serde(rename = "type")]
    pub r#type: EventType,
    pub method: String,
    pub params: P,
    #[serde(flatten)]
    pub extensible: serde_json::Map<String, serde_json::Value>,
}

#[rustfmt::skip]
/// <https://w3c.github.io/webdriver-bidi/#protocol> — `Event.type`
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
pub enum EventType {
    #[serde(rename = "event")]
    Event,
}

#[rustfmt::skip]
impl EventType {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Event => "event",
        }
    }
}

/// <https://w3c.github.io/webdriver-bidi/#commands>
pub trait Method {
    const NAME: &'static str;
    type Params: serde::de::DeserializeOwned;
    type Result: serde::Serialize;
}

/// <https://w3c.github.io/webdriver-bidi/#events>
pub trait EventMethod {
    const METHOD: &'static str;
    type Params: serde::Serialize;
}

/// <https://w3c.github.io/webdriver-bidi/#handle-an-incoming-message>
#[derive(Debug)]
pub enum CommandError {
    UnknownCommand,
    InvalidParams(serde_json::Error),
}

/// <https://www.rfc-editor.org/rfc/rfc8610#section-2.2.2> — `T / null`: a present null, distinct from a missing field
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Nullable<T> {
    Null,
    Value(T),
}

impl<T: serde::Serialize> serde::Serialize for Nullable<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Null => serializer.serialize_none(),
            Self::Value(value) => value.serialize(serializer),
        }
    }
}

impl<'de, T: serde::Deserialize<'de>> serde::Deserialize<'de> for Nullable<T> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match Option::<T>::deserialize(deserializer)? {
            Some(value) => Self::Value(value),
            None => Self::Null,
        })
    }
}

/// <https://www.rfc-editor.org/rfc/rfc8610#section-3.2> — `[+T]`: one or more
#[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Serialize)]
#[serde(transparent)]
pub struct NonEmpty<T>(Vec<T>);

impl<T> NonEmpty<T> {
    #[must_use]
    pub fn new(items: Vec<T>) -> Option<Self> {
        if items.is_empty() {
            None
        } else {
            Some(Self(items))
        }
    }

    #[must_use]
    pub fn as_slice(&self) -> &[T] {
        &self.0
    }

    #[must_use]
    pub fn into_vec(self) -> Vec<T> {
        self.0
    }
}

impl<'de, T: serde::Deserialize<'de>> serde::Deserialize<'de> for NonEmpty<T> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let items = Vec::<T>::deserialize(deserializer)?;
        Self::new(items).ok_or_else(|| serde::de::Error::invalid_length(0, &"at least one element"))
    }
}

/// <https://w3c.github.io/webdriver-bidi/#transport>
/// <https://tc39.es/ecma262/#sec-numeric-types-number-tostring> — an integral Number serializes without a fraction, as JSON.stringify writes it
pub fn to_json<T: serde::Serialize>(value: &T) -> serde_json::Result<String> {
    let mut out = Vec::new();
    let mut serializer = serde_json::Serializer::with_formatter(&mut out, JsNumberFormatter);
    value.serialize(&mut serializer)?;
    String::from_utf8(out).map_err(<serde_json::Error as serde::ser::Error>::custom)
}

struct JsNumberFormatter;

impl serde_json::ser::Formatter for JsNumberFormatter {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "an f64 with no fraction and a magnitude below 2^53 is an exact integer"
    )]
    fn write_f64<W: ?Sized + std::io::Write>(
        &mut self,
        writer: &mut W,
        value: f64,
    ) -> std::io::Result<()> {
        if value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 {
            serde_json::ser::CompactFormatter.write_i64(writer, value as i64)
        } else {
            serde_json::ser::CompactFormatter.write_f64(writer, value)
        }
    }
}

/// <https://www.rfc-editor.org/rfc/rfc8610#section-3.2> — an optional field that is present must match its type, so null only where the type allows null
fn present<'de, D: serde::Deserializer<'de>, T: serde::Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

/// <https://www.rfc-editor.org/rfc/rfc8610#section-2.2.2> — a required `T / null` field must be present, even when its value is null
fn required<'de, D: serde::Deserializer<'de>, T: serde::Deserialize<'de>>(
    deserializer: D,
) -> Result<T, D::Error> {
    T::deserialize(deserializer)
}

/// <https://www.rfc-editor.org/rfc/rfc8610#section-3.5.1> — a CDDL map matches a JSON object, never an array
struct MapOnly<D>(D);

impl<'de, D: serde::Deserializer<'de>> serde::Deserializer<'de> for MapOnly<D> {
    type Error = D::Error;

    fn deserialize_any<V: serde::de::Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.0.deserialize_any(visitor)
    }

    fn deserialize_struct<V: serde::de::Visitor<'de>>(
        self,
        _name: &'static str,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, D::Error> {
        self.0.deserialize_map(visitor)
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option unit
        unit_struct newtype_struct seq tuple tuple_struct map enum identifier ignored_any
    }
}

/// <https://www.rfc-editor.org/rfc/rfc8610#section-3.8.1> — an integer range matches a JSON number with no fraction, as Chromium and Firefox read `640.0`
fn integer<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<i128, D::Error> {
    struct Integer;

    impl serde::de::Visitor<'_> for Integer {
        type Value = i128;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            formatter.write_str("an integer")
        }

        fn visit_i64<E: serde::de::Error>(self, value: i64) -> Result<i128, E> {
            Ok(i128::from(value))
        }

        fn visit_u64<E: serde::de::Error>(self, value: u64) -> Result<i128, E> {
            Ok(i128::from(value))
        }

        #[expect(
            clippy::cast_possible_truncation,
            reason = "an f64 with no fraction and a magnitude below 2^53 is an exact integer"
        )]
        fn visit_f64<E: serde::de::Error>(self, value: f64) -> Result<i128, E> {
            if value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 {
                Ok(value as i128)
            } else {
                Err(E::invalid_type(serde::de::Unexpected::Float(value), &self))
            }
        }
    }

    deserializer.deserialize_any(Integer)
}
