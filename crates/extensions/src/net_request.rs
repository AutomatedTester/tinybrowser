// https://developer.chrome.com/docs/extensions/reference/api/declarativeNetRequest

use serde::{Deserialize, Serialize};

// https://developer.chrome.com/docs/extensions/reference/api/declarativeNetRequest#type-ResourceType
wire_enum! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
    #[repr(u16)]
    pub enum ResourceType all = 15 preserve_serde_names {
        MainFrame => "main_frame",
        SubFrame => "sub_frame",
        Stylesheet => "stylesheet",
        Script => "script",
        Image => "image",
        Font => "font",
        Object => "object",
        XmlHttpRequest => "xmlhttprequest",
        Ping => "ping",
        CspReport => "csp_report",
        Media => "media",
        WebSocket => "websocket",
        WebTransport => "webtransport",
        WebBundle => "webbundle",
        Other => "other",
    }
}

impl ResourceType {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        self.name()
    }
}

// https://developer.chrome.com/docs/extensions/reference/api/declarativeNetRequest#type-RequestMethod
wire_enum! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
    #[repr(u16)]
    pub enum Method all = 10 skip_parse = NonHttp preserve_serde_names {
        // https://developer.chrome.com/docs/extensions/reference/api/declarativeNetRequest#type-RequestMethod — non-http is an engine-internal value for requests with no HTTP method; the API never accepts it
        NonHttp => "non-http",
        Connect => "connect",
        Delete => "delete",
        Get => "get",
        Head => "head",
        Options => "options",
        Patch => "patch",
        Post => "post",
        Put => "put",
        Other => "other",
    }
}

impl Method {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        self.name()
    }
}
