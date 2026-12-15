// https://chromedevtools.github.io/devtools-protocol/tot/

pub mod accessibility {
    /// <https://chromedevtools.github.io/devtools-protocol/tot/Accessibility/#method-disable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisableParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Accessibility/#method-disable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisableResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Accessibility/#method-enable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EnableParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Accessibility/#method-enable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EnableResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Accessibility/#method-getFullAXTree>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetFullAxTreeParams {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub depth: Option<i64>,
        #[serde(rename = "frameId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub frame_id: Option<super::page::FrameId>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Accessibility/#method-getFullAXTree>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetFullAxTreeResult {
        pub nodes: Vec<AxNode>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Accessibility/#type-AXNode>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct AxNode {
        #[serde(rename = "nodeId")]
        pub node_id: AxNodeId,
        pub ignored: bool,
        #[serde(rename = "ignoredReasons")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub ignored_reasons: Option<Vec<AxProperty>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub role: Option<AxValue>,
        #[serde(rename = "chromeRole")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub chrome_role: Option<AxValue>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub name: Option<AxValue>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub description: Option<AxValue>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub value: Option<AxValue>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub properties: Option<Vec<AxProperty>>,
        #[serde(rename = "parentId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub parent_id: Option<AxNodeId>,
        #[serde(rename = "childIds")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub child_ids: Option<Vec<AxNodeId>>,
        #[serde(rename = "backendDOMNodeId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub backend_dom_node_id: Option<super::dom::BackendNodeId>,
        #[serde(rename = "frameId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub frame_id: Option<super::page::FrameId>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Accessibility/#type-AXNodeId>
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct AxNodeId(pub String);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Accessibility/#type-AXProperty>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct AxProperty {
        pub name: AxPropertyName,
        pub value: AxValue,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Accessibility/#type-AXPropertyName>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum AxPropertyName {
        #[serde(rename = "actions")]
        Actions,
        #[serde(rename = "busy")]
        Busy,
        #[serde(rename = "disabled")]
        Disabled,
        #[serde(rename = "editable")]
        Editable,
        #[serde(rename = "focusable")]
        Focusable,
        #[serde(rename = "focused")]
        Focused,
        #[serde(rename = "hidden")]
        Hidden,
        #[serde(rename = "hiddenRoot")]
        HiddenRoot,
        #[serde(rename = "invalid")]
        Invalid,
        #[serde(rename = "keyshortcuts")]
        Keyshortcuts,
        #[serde(rename = "settable")]
        Settable,
        #[serde(rename = "roledescription")]
        Roledescription,
        #[serde(rename = "live")]
        Live,
        #[serde(rename = "atomic")]
        Atomic,
        #[serde(rename = "relevant")]
        Relevant,
        #[serde(rename = "root")]
        Root,
        #[serde(rename = "autocomplete")]
        Autocomplete,
        #[serde(rename = "hasPopup")]
        HasPopup,
        #[serde(rename = "level")]
        Level,
        #[serde(rename = "multiselectable")]
        Multiselectable,
        #[serde(rename = "orientation")]
        Orientation,
        #[serde(rename = "multiline")]
        Multiline,
        #[serde(rename = "readonly")]
        Readonly,
        #[serde(rename = "required")]
        Required,
        #[serde(rename = "valuemin")]
        Valuemin,
        #[serde(rename = "valuemax")]
        Valuemax,
        #[serde(rename = "valuetext")]
        Valuetext,
        #[serde(rename = "checked")]
        Checked,
        #[serde(rename = "expanded")]
        Expanded,
        #[serde(rename = "modal")]
        Modal,
        #[serde(rename = "pressed")]
        Pressed,
        #[serde(rename = "selected")]
        Selected,
        #[serde(rename = "activedescendant")]
        Activedescendant,
        #[serde(rename = "controls")]
        Controls,
        #[serde(rename = "describedby")]
        Describedby,
        #[serde(rename = "details")]
        Details,
        #[serde(rename = "errormessage")]
        Errormessage,
        #[serde(rename = "flowto")]
        Flowto,
        #[serde(rename = "labelledby")]
        Labelledby,
        #[serde(rename = "owns")]
        Owns,
        #[serde(rename = "url")]
        Url,
        #[serde(rename = "activeFullscreenElement")]
        ActiveFullscreenElement,
        #[serde(rename = "activeModalDialog")]
        ActiveModalDialog,
        #[serde(rename = "activeAriaModalDialog")]
        ActiveAriaModalDialog,
        #[serde(rename = "ariaHiddenElement")]
        AriaHiddenElement,
        #[serde(rename = "ariaHiddenSubtree")]
        AriaHiddenSubtree,
        #[serde(rename = "emptyAlt")]
        EmptyAlt,
        #[serde(rename = "emptyText")]
        EmptyText,
        #[serde(rename = "inertElement")]
        InertElement,
        #[serde(rename = "inertSubtree")]
        InertSubtree,
        #[serde(rename = "labelContainer")]
        LabelContainer,
        #[serde(rename = "labelFor")]
        LabelFor,
        #[serde(rename = "notRendered")]
        NotRendered,
        #[serde(rename = "notVisible")]
        NotVisible,
        #[serde(rename = "presentationalRole")]
        PresentationalRole,
        #[serde(rename = "probablyPresentational")]
        ProbablyPresentational,
        #[serde(rename = "inactiveCarouselTabContent")]
        InactiveCarouselTabContent,
        #[serde(rename = "uninteresting")]
        Uninteresting,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Accessibility/#type-AXValue>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct AxValue {
        pub r#type: AxValueType,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[serde(deserialize_with = "crate::present")]
        pub value: Option<serde_json::Value>,
        #[serde(rename = "relatedNodes")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub related_nodes: Option<Vec<AxRelatedNode>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub sources: Option<Vec<AxValueSource>>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Accessibility/#type-AXValueType>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum AxValueType {
        #[serde(rename = "boolean")]
        Boolean,
        #[serde(rename = "tristate")]
        Tristate,
        #[serde(rename = "booleanOrUndefined")]
        BooleanOrUndefined,
        #[serde(rename = "idref")]
        Idref,
        #[serde(rename = "idrefList")]
        IdrefList,
        #[serde(rename = "integer")]
        Integer,
        #[serde(rename = "node")]
        Node,
        #[serde(rename = "nodeList")]
        NodeList,
        #[serde(rename = "number")]
        Number,
        #[serde(rename = "string")]
        String,
        #[serde(rename = "computedString")]
        ComputedString,
        #[serde(rename = "token")]
        Token,
        #[serde(rename = "tokenList")]
        TokenList,
        #[serde(rename = "domRelation")]
        DomRelation,
        #[serde(rename = "role")]
        Role,
        #[serde(rename = "internalRole")]
        InternalRole,
        #[serde(rename = "valueUndefined")]
        ValueUndefined,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Accessibility/#type-AXRelatedNode>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct AxRelatedNode {
        #[serde(rename = "backendDOMNodeId")]
        pub backend_dom_node_id: super::dom::BackendNodeId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub idref: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub text: Option<String>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Accessibility/#type-AXValueSource>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct AxValueSource {
        pub r#type: AxValueSourceType,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub value: Option<AxValue>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub attribute: Option<String>,
        #[serde(rename = "attributeValue")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub attribute_value: Option<AxValue>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub superseded: Option<bool>,
        #[serde(rename = "nativeSource")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub native_source: Option<AxValueNativeSourceType>,
        #[serde(rename = "nativeSourceValue")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub native_source_value: Option<AxValue>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub invalid: Option<bool>,
        #[serde(rename = "invalidReason")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub invalid_reason: Option<String>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Accessibility/#type-AXValueSourceType>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum AxValueSourceType {
        #[serde(rename = "attribute")]
        Attribute,
        #[serde(rename = "implicit")]
        Implicit,
        #[serde(rename = "style")]
        Style,
        #[serde(rename = "contents")]
        Contents,
        #[serde(rename = "placeholder")]
        Placeholder,
        #[serde(rename = "relatedElement")]
        RelatedElement,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Accessibility/#type-AXValueNativeSourceType>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum AxValueNativeSourceType {
        #[serde(rename = "description")]
        Description,
        #[serde(rename = "figcaption")]
        Figcaption,
        #[serde(rename = "label")]
        Label,
        #[serde(rename = "labelfor")]
        Labelfor,
        #[serde(rename = "labelwrapped")]
        Labelwrapped,
        #[serde(rename = "legend")]
        Legend,
        #[serde(rename = "rubyannotation")]
        Rubyannotation,
        #[serde(rename = "tablecaption")]
        Tablecaption,
        #[serde(rename = "title")]
        Title,
        #[serde(rename = "other")]
        Other,
    }

    use super::{CommandError, params_of};

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Accessibility/#method-disable>
        Disable(DisableParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Accessibility/#method-enable>
        Enable(EnableParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Accessibility/#method-getFullAXTree>
        GetFullAxTree(GetFullAxTreeParams),
    }

    impl Command {
        pub(super) fn parse(
            name: &str,
            params: Option<&serde_json::Value>,
        ) -> Result<Self, CommandError> {
            match name {
                "disable" => params_of(params).map(Self::Disable),
                "enable" => params_of(params).map(Self::Enable),
                "getFullAXTree" => params_of(params).map(Self::GetFullAxTree),
                _ => Err(CommandError::MethodNotFound),
            }
        }
    }
}

pub mod browser {
    /// <https://chromedevtools.github.io/devtools-protocol/tot/Browser/#method-close>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CloseParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Browser/#method-close>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CloseResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Browser/#method-getVersion>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetVersionParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Browser/#method-getVersion>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetVersionResult {
        #[serde(rename = "protocolVersion")]
        pub protocol_version: String,
        pub product: String,
        pub revision: String,
        #[serde(rename = "userAgent")]
        pub user_agent: String,
        #[serde(rename = "jsVersion")]
        pub js_version: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Browser/#method-setDownloadBehavior>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetDownloadBehaviorParams {
        pub behavior: SetDownloadBehaviorBehavior,
        #[serde(rename = "browserContextId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub browser_context_id: Option<BrowserContextId>,
        #[serde(rename = "downloadPath")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub download_path: Option<String>,
        #[serde(rename = "eventsEnabled")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub events_enabled: Option<bool>,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum SetDownloadBehaviorBehavior {
        #[serde(rename = "deny")]
        Deny,
        #[serde(rename = "allow")]
        Allow,
        #[serde(rename = "allowAndName")]
        AllowAndName,
        #[serde(rename = "default")]
        Default,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Browser/#type-BrowserContextID>
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct BrowserContextId(pub String);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Browser/#method-setDownloadBehavior>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetDownloadBehaviorResult {}

    use super::{CommandError, params_of};

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Browser/#method-close>
        Close(CloseParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Browser/#method-getVersion>
        GetVersion(GetVersionParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Browser/#method-setDownloadBehavior>
        SetDownloadBehavior(SetDownloadBehaviorParams),
    }

    impl Command {
        pub(super) fn parse(
            name: &str,
            params: Option<&serde_json::Value>,
        ) -> Result<Self, CommandError> {
            match name {
                "close" => params_of(params).map(Self::Close),
                "getVersion" => params_of(params).map(Self::GetVersion),
                "setDownloadBehavior" => params_of(params).map(Self::SetDownloadBehavior),
                _ => Err(CommandError::MethodNotFound),
            }
        }
    }
}

pub mod css {
    /// <https://chromedevtools.github.io/devtools-protocol/tot/CSS/#method-disable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisableParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/CSS/#method-disable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisableResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/CSS/#method-enable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EnableParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/CSS/#method-enable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EnableResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/CSS/#method-getComputedStyleForNode>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetComputedStyleForNodeParams {
        #[serde(rename = "nodeId")]
        pub node_id: super::dom::NodeId,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/CSS/#method-getComputedStyleForNode>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetComputedStyleForNodeResult {
        #[serde(rename = "computedStyle")]
        pub computed_style: Vec<CssComputedStyleProperty>,
        #[serde(rename = "extraFields")]
        pub extra_fields: ComputedStyleExtraFields,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/CSS/#type-CSSComputedStyleProperty>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CssComputedStyleProperty {
        pub name: String,
        pub value: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/CSS/#type-ComputedStyleExtraFields>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ComputedStyleExtraFields {
        #[serde(rename = "isAppearanceBase")]
        pub is_appearance_base: bool,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/CSS/#event-styleSheetAdded>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct StyleSheetAddedEvent {
        pub header: CssStyleSheetHeader,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/CSS/#type-CSSStyleSheetHeader>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CssStyleSheetHeader {
        #[serde(rename = "styleSheetId")]
        pub style_sheet_id: super::dom::StyleSheetId,
        #[serde(rename = "frameId")]
        pub frame_id: super::page::FrameId,
        #[serde(rename = "sourceURL")]
        pub source_url: String,
        #[serde(rename = "sourceMapURL")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub source_map_url: Option<String>,
        pub origin: StyleSheetOrigin,
        pub title: String,
        #[serde(rename = "ownerNode")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub owner_node: Option<super::dom::BackendNodeId>,
        pub disabled: bool,
        #[serde(rename = "hasSourceURL")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub has_source_url: Option<bool>,
        #[serde(rename = "isInline")]
        pub is_inline: bool,
        #[serde(rename = "isMutable")]
        pub is_mutable: bool,
        #[serde(rename = "isConstructed")]
        pub is_constructed: bool,
        #[serde(rename = "startLine")]
        pub start_line: f64,
        #[serde(rename = "startColumn")]
        pub start_column: f64,
        pub length: f64,
        #[serde(rename = "endLine")]
        pub end_line: f64,
        #[serde(rename = "endColumn")]
        pub end_column: f64,
        #[serde(rename = "loadingFailed")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub loading_failed: Option<bool>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/CSS/#type-StyleSheetOrigin>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum StyleSheetOrigin {
        #[serde(rename = "injected")]
        Injected,
        #[serde(rename = "user-agent")]
        UserAgent,
        #[serde(rename = "inspector")]
        Inspector,
        #[serde(rename = "regular")]
        Regular,
    }

    use super::{CommandError, params_of};

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://chromedevtools.github.io/devtools-protocol/tot/CSS/#method-disable>
        Disable(DisableParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/CSS/#method-enable>
        Enable(EnableParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/CSS/#method-getComputedStyleForNode>
        GetComputedStyleForNode(GetComputedStyleForNodeParams),
    }

    impl Command {
        pub(super) fn parse(
            name: &str,
            params: Option<&serde_json::Value>,
        ) -> Result<Self, CommandError> {
            match name {
                "disable" => params_of(params).map(Self::Disable),
                "enable" => params_of(params).map(Self::Enable),
                "getComputedStyleForNode" => params_of(params).map(Self::GetComputedStyleForNode),
                _ => Err(CommandError::MethodNotFound),
            }
        }
    }
}

pub mod dom {
    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#type-BackendNodeId>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct BackendNodeId(pub i64);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#type-NodeId>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct NodeId(pub i64);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-describeNode>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DescribeNodeParams {
        #[serde(rename = "nodeId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub node_id: Option<NodeId>,
        #[serde(rename = "backendNodeId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub backend_node_id: Option<BackendNodeId>,
        #[serde(rename = "objectId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub object_id: Option<super::runtime::RemoteObjectId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub depth: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub pierce: Option<bool>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-describeNode>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DescribeNodeResult {
        pub node: Node,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#type-Node>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct Node {
        #[serde(rename = "nodeId")]
        pub node_id: NodeId,
        #[serde(rename = "parentId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub parent_id: Option<NodeId>,
        #[serde(rename = "backendNodeId")]
        pub backend_node_id: BackendNodeId,
        #[serde(rename = "nodeType")]
        pub node_type: i64,
        #[serde(rename = "nodeName")]
        pub node_name: String,
        #[serde(rename = "localName")]
        pub local_name: String,
        #[serde(rename = "nodeValue")]
        pub node_value: String,
        #[serde(rename = "childNodeCount")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub child_node_count: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub children: Option<Vec<Node>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub attributes: Option<Vec<String>>,
        #[serde(rename = "documentURL")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub document_url: Option<String>,
        #[serde(rename = "baseURL")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub base_url: Option<String>,
        #[serde(rename = "publicId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub public_id: Option<String>,
        #[serde(rename = "systemId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub system_id: Option<String>,
        #[serde(rename = "internalSubset")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub internal_subset: Option<String>,
        #[serde(rename = "xmlVersion")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub xml_version: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub value: Option<String>,
        #[serde(rename = "pseudoType")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub pseudo_type: Option<PseudoType>,
        #[serde(rename = "pseudoIdentifier")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub pseudo_identifier: Option<String>,
        #[serde(rename = "shadowRootType")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub shadow_root_type: Option<ShadowRootType>,
        #[serde(rename = "frameId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub frame_id: Option<super::page::FrameId>,
        #[serde(rename = "contentDocument")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub content_document: Option<Box<Node>>,
        #[serde(rename = "shadowRoots")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub shadow_roots: Option<Vec<Node>>,
        #[serde(rename = "templateContent")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub template_content: Option<Box<Node>>,
        #[serde(rename = "pseudoElements")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub pseudo_elements: Option<Vec<Node>>,
        #[serde(rename = "importedDocument")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub imported_document: Option<Box<Node>>,
        #[serde(rename = "distributedNodes")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub distributed_nodes: Option<Vec<BackendNode>>,
        #[serde(rename = "isSVG")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub is_svg: Option<bool>,
        #[serde(rename = "compatibilityMode")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub compatibility_mode: Option<CompatibilityMode>,
        #[serde(rename = "assignedSlot")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub assigned_slot: Option<BackendNode>,
        #[serde(rename = "isScrollable")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub is_scrollable: Option<bool>,
        #[serde(rename = "affectedByStartingStyles")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub affected_by_starting_styles: Option<bool>,
        #[serde(rename = "adoptedStyleSheets")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub adopted_style_sheets: Option<Vec<StyleSheetId>>,
        #[serde(rename = "adProvenance")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub ad_provenance: Option<super::network::AdProvenance>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#type-PseudoType>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum PseudoType {
        #[serde(rename = "first-line")]
        FirstLine,
        #[serde(rename = "first-letter")]
        FirstLetter,
        #[serde(rename = "checkmark")]
        Checkmark,
        #[serde(rename = "before")]
        Before,
        #[serde(rename = "after")]
        After,
        #[serde(rename = "expand-icon")]
        ExpandIcon,
        #[serde(rename = "picker-icon")]
        PickerIcon,
        #[serde(rename = "interest-button")]
        InterestButton,
        #[serde(rename = "marker")]
        Marker,
        #[serde(rename = "backdrop")]
        Backdrop,
        #[serde(rename = "column")]
        Column,
        #[serde(rename = "selection")]
        Selection,
        #[serde(rename = "search-text")]
        SearchText,
        #[serde(rename = "target-text")]
        TargetText,
        #[serde(rename = "spelling-error")]
        SpellingError,
        #[serde(rename = "grammar-error")]
        GrammarError,
        #[serde(rename = "highlight")]
        Highlight,
        #[serde(rename = "first-line-inherited")]
        FirstLineInherited,
        #[serde(rename = "scroll-marker")]
        ScrollMarker,
        #[serde(rename = "scroll-marker-group")]
        ScrollMarkerGroup,
        #[serde(rename = "scroll-button")]
        ScrollButton,
        #[serde(rename = "scrollbar")]
        Scrollbar,
        #[serde(rename = "scrollbar-thumb")]
        ScrollbarThumb,
        #[serde(rename = "scrollbar-button")]
        ScrollbarButton,
        #[serde(rename = "scrollbar-track")]
        ScrollbarTrack,
        #[serde(rename = "scrollbar-track-piece")]
        ScrollbarTrackPiece,
        #[serde(rename = "scrollbar-corner")]
        ScrollbarCorner,
        #[serde(rename = "resizer")]
        Resizer,
        #[serde(rename = "input-list-button")]
        InputListButton,
        #[serde(rename = "view-transition")]
        ViewTransition,
        #[serde(rename = "view-transition-group")]
        ViewTransitionGroup,
        #[serde(rename = "view-transition-image-pair")]
        ViewTransitionImagePair,
        #[serde(rename = "view-transition-group-children")]
        ViewTransitionGroupChildren,
        #[serde(rename = "view-transition-old")]
        ViewTransitionOld,
        #[serde(rename = "view-transition-new")]
        ViewTransitionNew,
        #[serde(rename = "placeholder")]
        Placeholder,
        #[serde(rename = "file-selector-button")]
        FileSelectorButton,
        #[serde(rename = "details-content")]
        DetailsContent,
        #[serde(rename = "picker")]
        Picker,
        #[serde(rename = "select-listbox")]
        SelectListbox,
        #[serde(rename = "permission-icon")]
        PermissionIcon,
        #[serde(rename = "overscroll-area-parent")]
        OverscrollAreaParent,
        #[serde(rename = "skeleton")]
        Skeleton,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#type-ShadowRootType>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ShadowRootType {
        #[serde(rename = "user-agent")]
        UserAgent,
        #[serde(rename = "open")]
        Open,
        #[serde(rename = "closed")]
        Closed,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#type-BackendNode>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct BackendNode {
        #[serde(rename = "nodeType")]
        pub node_type: i64,
        #[serde(rename = "nodeName")]
        pub node_name: String,
        #[serde(rename = "backendNodeId")]
        pub backend_node_id: BackendNodeId,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#type-CompatibilityMode>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum CompatibilityMode {
        #[serde(rename = "QuirksMode")]
        QuirksMode,
        #[serde(rename = "LimitedQuirksMode")]
        LimitedQuirksMode,
        #[serde(rename = "NoQuirksMode")]
        NoQuirksMode,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#type-StyleSheetId>
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct StyleSheetId(pub String);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-disable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisableParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-disable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisableResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-enable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EnableParams {
        #[serde(rename = "includeWhitespace")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub include_whitespace: Option<EnableIncludeWhitespace>,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum EnableIncludeWhitespace {
        #[serde(rename = "none")]
        None,
        #[serde(rename = "all")]
        All,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-enable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EnableResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-focus>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct FocusParams {
        #[serde(rename = "nodeId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub node_id: Option<NodeId>,
        #[serde(rename = "backendNodeId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub backend_node_id: Option<BackendNodeId>,
        #[serde(rename = "objectId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub object_id: Option<super::runtime::RemoteObjectId>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-focus>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct FocusResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-getAttributes>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetAttributesParams {
        #[serde(rename = "nodeId")]
        pub node_id: NodeId,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-getAttributes>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetAttributesResult {
        pub attributes: Vec<String>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-getBoxModel>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetBoxModelParams {
        #[serde(rename = "nodeId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub node_id: Option<NodeId>,
        #[serde(rename = "backendNodeId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub backend_node_id: Option<BackendNodeId>,
        #[serde(rename = "objectId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub object_id: Option<super::runtime::RemoteObjectId>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-getBoxModel>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetBoxModelResult {
        pub model: BoxModel,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#type-BoxModel>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct BoxModel {
        pub content: Quad,
        pub padding: Quad,
        pub border: Quad,
        pub margin: Quad,
        pub width: i64,
        pub height: i64,
        #[serde(rename = "shapeOutside")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub shape_outside: Option<ShapeOutsideInfo>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#type-Quad>
    pub type Quad = Vec<f64>;

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#type-ShapeOutsideInfo>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ShapeOutsideInfo {
        pub bounds: Quad,
        pub shape: Vec<serde_json::Value>,
        #[serde(rename = "marginShape")]
        pub margin_shape: Vec<serde_json::Value>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-getContentQuads>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetContentQuadsParams {
        #[serde(rename = "nodeId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub node_id: Option<NodeId>,
        #[serde(rename = "backendNodeId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub backend_node_id: Option<BackendNodeId>,
        #[serde(rename = "objectId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub object_id: Option<super::runtime::RemoteObjectId>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-getContentQuads>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetContentQuadsResult {
        pub quads: Vec<Quad>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-getDocument>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetDocumentParams {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub depth: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub pierce: Option<bool>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-getDocument>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetDocumentResult {
        pub root: Node,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-getNodeForLocation>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetNodeForLocationParams {
        pub x: i64,
        pub y: i64,
        #[serde(rename = "includeUserAgentShadowDOM")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub include_user_agent_shadow_dom: Option<bool>,
        #[serde(rename = "ignorePointerEventsNone")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub ignore_pointer_events_none: Option<bool>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-getNodeForLocation>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetNodeForLocationResult {
        #[serde(rename = "backendNodeId")]
        pub backend_node_id: BackendNodeId,
        #[serde(rename = "frameId")]
        pub frame_id: super::page::FrameId,
        #[serde(rename = "nodeId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub node_id: Option<NodeId>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-getOuterHTML>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetOuterHtmlParams {
        #[serde(rename = "nodeId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub node_id: Option<NodeId>,
        #[serde(rename = "backendNodeId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub backend_node_id: Option<BackendNodeId>,
        #[serde(rename = "objectId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub object_id: Option<super::runtime::RemoteObjectId>,
        #[serde(rename = "includeShadowDOM")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub include_shadow_dom: Option<bool>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-getOuterHTML>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetOuterHtmlResult {
        #[serde(rename = "outerHTML")]
        pub outer_html: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-querySelector>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct QuerySelectorParams {
        #[serde(rename = "nodeId")]
        pub node_id: NodeId,
        pub selector: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-querySelector>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct QuerySelectorResult {
        #[serde(rename = "nodeId")]
        pub node_id: NodeId,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-querySelectorAll>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct QuerySelectorAllParams {
        #[serde(rename = "nodeId")]
        pub node_id: NodeId,
        pub selector: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-querySelectorAll>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct QuerySelectorAllResult {
        #[serde(rename = "nodeIds")]
        pub node_ids: Vec<NodeId>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-removeAttribute>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct RemoveAttributeParams {
        #[serde(rename = "nodeId")]
        pub node_id: NodeId,
        pub name: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-removeAttribute>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct RemoveAttributeResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-removeNode>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct RemoveNodeParams {
        #[serde(rename = "nodeId")]
        pub node_id: NodeId,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-removeNode>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct RemoveNodeResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-requestChildNodes>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct RequestChildNodesParams {
        #[serde(rename = "nodeId")]
        pub node_id: NodeId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub depth: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub pierce: Option<bool>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-requestChildNodes>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct RequestChildNodesResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-resolveNode>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ResolveNodeParams {
        #[serde(rename = "nodeId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub node_id: Option<NodeId>,
        #[serde(rename = "backendNodeId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub backend_node_id: Option<BackendNodeId>,
        #[serde(rename = "objectGroup")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub object_group: Option<String>,
        #[serde(rename = "executionContextId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub execution_context_id: Option<super::runtime::ExecutionContextId>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-resolveNode>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ResolveNodeResult {
        pub object: super::runtime::RemoteObject,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-scrollIntoViewIfNeeded>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ScrollIntoViewIfNeededParams {
        #[serde(rename = "nodeId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub node_id: Option<NodeId>,
        #[serde(rename = "backendNodeId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub backend_node_id: Option<BackendNodeId>,
        #[serde(rename = "objectId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub object_id: Option<super::runtime::RemoteObjectId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub rect: Option<Rect>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#type-Rect>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct Rect {
        pub x: f64,
        pub y: f64,
        pub width: f64,
        pub height: f64,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-scrollIntoViewIfNeeded>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ScrollIntoViewIfNeededResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-setAttributeValue>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetAttributeValueParams {
        #[serde(rename = "nodeId")]
        pub node_id: NodeId,
        pub name: String,
        pub value: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-setAttributeValue>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetAttributeValueResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-setFileInputFiles>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetFileInputFilesParams {
        pub files: Vec<String>,
        #[serde(rename = "nodeId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub node_id: Option<NodeId>,
        #[serde(rename = "backendNodeId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub backend_node_id: Option<BackendNodeId>,
        #[serde(rename = "objectId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub object_id: Option<super::runtime::RemoteObjectId>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-setFileInputFiles>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetFileInputFilesResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#type-RGBA>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct Rgba {
        pub r: i64,
        pub g: i64,
        pub b: i64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub a: Option<f64>,
    }

    use super::{CommandError, params_of};

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-describeNode>
        DescribeNode(DescribeNodeParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-disable>
        Disable(DisableParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-enable>
        Enable(EnableParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-focus>
        Focus(FocusParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-getAttributes>
        GetAttributes(GetAttributesParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-getBoxModel>
        GetBoxModel(GetBoxModelParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-getContentQuads>
        GetContentQuads(GetContentQuadsParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-getDocument>
        GetDocument(GetDocumentParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-getNodeForLocation>
        GetNodeForLocation(GetNodeForLocationParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-getOuterHTML>
        GetOuterHtml(GetOuterHtmlParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-querySelector>
        QuerySelector(QuerySelectorParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-querySelectorAll>
        QuerySelectorAll(QuerySelectorAllParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-removeAttribute>
        RemoveAttribute(RemoveAttributeParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-removeNode>
        RemoveNode(RemoveNodeParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-requestChildNodes>
        RequestChildNodes(RequestChildNodesParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-resolveNode>
        ResolveNode(ResolveNodeParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-scrollIntoViewIfNeeded>
        ScrollIntoViewIfNeeded(ScrollIntoViewIfNeededParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-setAttributeValue>
        SetAttributeValue(SetAttributeValueParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/DOM/#method-setFileInputFiles>
        SetFileInputFiles(SetFileInputFilesParams),
    }

    impl Command {
        pub(super) fn parse(
            name: &str,
            params: Option<&serde_json::Value>,
        ) -> Result<Self, CommandError> {
            match name {
                "describeNode" => params_of(params).map(Self::DescribeNode),
                "disable" => params_of(params).map(Self::Disable),
                "enable" => params_of(params).map(Self::Enable),
                "focus" => params_of(params).map(Self::Focus),
                "getAttributes" => params_of(params).map(Self::GetAttributes),
                "getBoxModel" => params_of(params).map(Self::GetBoxModel),
                "getContentQuads" => params_of(params).map(Self::GetContentQuads),
                "getDocument" => params_of(params).map(Self::GetDocument),
                "getNodeForLocation" => params_of(params).map(Self::GetNodeForLocation),
                "getOuterHTML" => params_of(params).map(Self::GetOuterHtml),
                "querySelector" => params_of(params).map(Self::QuerySelector),
                "querySelectorAll" => params_of(params).map(Self::QuerySelectorAll),
                "removeAttribute" => params_of(params).map(Self::RemoveAttribute),
                "removeNode" => params_of(params).map(Self::RemoveNode),
                "requestChildNodes" => params_of(params).map(Self::RequestChildNodes),
                "resolveNode" => params_of(params).map(Self::ResolveNode),
                "scrollIntoViewIfNeeded" => params_of(params).map(Self::ScrollIntoViewIfNeeded),
                "setAttributeValue" => params_of(params).map(Self::SetAttributeValue),
                "setFileInputFiles" => params_of(params).map(Self::SetFileInputFiles),
                _ => Err(CommandError::MethodNotFound),
            }
        }
    }
}

pub mod emulation {
    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-clearDeviceMetricsOverride>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ClearDeviceMetricsOverrideParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-clearDeviceMetricsOverride>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ClearDeviceMetricsOverrideResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-clearGeolocationOverride>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ClearGeolocationOverrideParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-clearGeolocationOverride>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ClearGeolocationOverrideResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setDefaultBackgroundColorOverride>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetDefaultBackgroundColorOverrideParams {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub color: Option<super::dom::Rgba>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setDefaultBackgroundColorOverride>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetDefaultBackgroundColorOverrideResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setDeviceMetricsOverride>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetDeviceMetricsOverrideParams {
        pub width: i64,
        pub height: i64,
        #[serde(rename = "deviceScaleFactor")]
        pub device_scale_factor: f64,
        pub mobile: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub scale: Option<f64>,
        #[serde(rename = "screenWidth")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub screen_width: Option<i64>,
        #[serde(rename = "screenHeight")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub screen_height: Option<i64>,
        #[serde(rename = "positionX")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub position_x: Option<i64>,
        #[serde(rename = "positionY")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub position_y: Option<i64>,
        #[serde(rename = "dontSetVisibleSize")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub dont_set_visible_size: Option<bool>,
        #[serde(rename = "screenOrientation")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub screen_orientation: Option<ScreenOrientation>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub viewport: Option<super::page::Viewport>,
        #[serde(rename = "displayFeature")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub display_feature: Option<DisplayFeature>,
        #[serde(rename = "devicePosture")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub device_posture: Option<DevicePosture>,
        #[serde(rename = "scrollbarType")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub scrollbar_type: Option<SetDeviceMetricsOverrideScrollbarType>,
        #[serde(rename = "screenOrientationLockEmulation")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub screen_orientation_lock_emulation: Option<bool>,
        #[serde(rename = "viewportMeta")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub viewport_meta: Option<SetDeviceMetricsOverrideViewportMeta>,
        #[serde(rename = "textLayoutMode")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub text_layout_mode: Option<SetDeviceMetricsOverrideTextLayoutMode>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#type-ScreenOrientation>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ScreenOrientation {
        pub r#type: ScreenOrientationType,
        pub angle: i64,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ScreenOrientationType {
        #[serde(rename = "portraitPrimary")]
        PortraitPrimary,
        #[serde(rename = "portraitSecondary")]
        PortraitSecondary,
        #[serde(rename = "landscapePrimary")]
        LandscapePrimary,
        #[serde(rename = "landscapeSecondary")]
        LandscapeSecondary,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#type-DisplayFeature>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisplayFeature {
        pub orientation: DisplayFeatureOrientation,
        pub offset: i64,
        #[serde(rename = "maskLength")]
        pub mask_length: i64,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum DisplayFeatureOrientation {
        #[serde(rename = "vertical")]
        Vertical,
        #[serde(rename = "horizontal")]
        Horizontal,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#type-DevicePosture>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DevicePosture {
        pub r#type: DevicePostureType,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum DevicePostureType {
        #[serde(rename = "continuous")]
        Continuous,
        #[serde(rename = "folded")]
        Folded,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum SetDeviceMetricsOverrideScrollbarType {
        #[serde(rename = "overlay")]
        Overlay,
        #[serde(rename = "classic")]
        Classic,
        #[serde(rename = "default")]
        Default,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum SetDeviceMetricsOverrideViewportMeta {
        #[serde(rename = "enable")]
        Enable,
        #[serde(rename = "default")]
        Default,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum SetDeviceMetricsOverrideTextLayoutMode {
        #[serde(rename = "mobile")]
        Mobile,
        #[serde(rename = "default")]
        Default,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setDeviceMetricsOverride>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetDeviceMetricsOverrideResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setEmulatedMedia>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetEmulatedMediaParams {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub media: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub features: Option<Vec<MediaFeature>>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#type-MediaFeature>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct MediaFeature {
        pub name: String,
        pub value: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setEmulatedMedia>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetEmulatedMediaResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setFocusEmulationEnabled>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetFocusEmulationEnabledParams {
        pub enabled: bool,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setFocusEmulationEnabled>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetFocusEmulationEnabledResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setGeolocationOverride>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetGeolocationOverrideParams {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub latitude: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub longitude: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub accuracy: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub altitude: Option<f64>,
        #[serde(rename = "altitudeAccuracy")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub altitude_accuracy: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub heading: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub speed: Option<f64>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setGeolocationOverride>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetGeolocationOverrideResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setLocaleOverride>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetLocaleOverrideParams {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub locale: Option<String>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setLocaleOverride>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetLocaleOverrideResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setTimezoneOverride>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetTimezoneOverrideParams {
        #[serde(rename = "timezoneId")]
        pub timezone_id: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setTimezoneOverride>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetTimezoneOverrideResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setUserAgentOverride>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetUserAgentOverrideParams {
        #[serde(rename = "userAgent")]
        pub user_agent: String,
        #[serde(rename = "acceptLanguage")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub accept_language: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub platform: Option<String>,
        #[serde(rename = "userAgentMetadata")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub user_agent_metadata: Option<UserAgentMetadata>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#type-UserAgentMetadata>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct UserAgentMetadata {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub brands: Option<Vec<UserAgentBrandVersion>>,
        #[serde(rename = "fullVersionList")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub full_version_list: Option<Vec<UserAgentBrandVersion>>,
        #[serde(rename = "fullVersion")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub full_version: Option<String>,
        pub platform: String,
        #[serde(rename = "platformVersion")]
        pub platform_version: String,
        pub architecture: String,
        pub model: String,
        pub mobile: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub bitness: Option<String>,
        #[serde(rename = "wow64")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub wow_64: Option<bool>,
        #[serde(rename = "formFactors")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub form_factors: Option<Vec<String>>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#type-UserAgentBrandVersion>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct UserAgentBrandVersion {
        pub brand: String,
        pub version: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setUserAgentOverride>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetUserAgentOverrideResult {}

    use super::{CommandError, params_of};

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-clearDeviceMetricsOverride>
        ClearDeviceMetricsOverride(ClearDeviceMetricsOverrideParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-clearGeolocationOverride>
        ClearGeolocationOverride(ClearGeolocationOverrideParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setDefaultBackgroundColorOverride>
        SetDefaultBackgroundColorOverride(SetDefaultBackgroundColorOverrideParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setDeviceMetricsOverride>
        SetDeviceMetricsOverride(SetDeviceMetricsOverrideParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setEmulatedMedia>
        SetEmulatedMedia(SetEmulatedMediaParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setFocusEmulationEnabled>
        SetFocusEmulationEnabled(SetFocusEmulationEnabledParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setGeolocationOverride>
        SetGeolocationOverride(SetGeolocationOverrideParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setLocaleOverride>
        SetLocaleOverride(SetLocaleOverrideParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setTimezoneOverride>
        SetTimezoneOverride(SetTimezoneOverrideParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setUserAgentOverride>
        SetUserAgentOverride(SetUserAgentOverrideParams),
    }

    impl Command {
        pub(super) fn parse(
            name: &str,
            params: Option<&serde_json::Value>,
        ) -> Result<Self, CommandError> {
            match name {
                "clearDeviceMetricsOverride" => {
                    params_of(params).map(Self::ClearDeviceMetricsOverride)
                }
                "clearGeolocationOverride" => params_of(params).map(Self::ClearGeolocationOverride),
                "setDefaultBackgroundColorOverride" => {
                    params_of(params).map(Self::SetDefaultBackgroundColorOverride)
                }
                "setDeviceMetricsOverride" => params_of(params).map(Self::SetDeviceMetricsOverride),
                "setEmulatedMedia" => params_of(params).map(Self::SetEmulatedMedia),
                "setFocusEmulationEnabled" => params_of(params).map(Self::SetFocusEmulationEnabled),
                "setGeolocationOverride" => params_of(params).map(Self::SetGeolocationOverride),
                "setLocaleOverride" => params_of(params).map(Self::SetLocaleOverride),
                "setTimezoneOverride" => params_of(params).map(Self::SetTimezoneOverride),
                "setUserAgentOverride" => params_of(params).map(Self::SetUserAgentOverride),
                _ => Err(CommandError::MethodNotFound),
            }
        }
    }
}

pub mod extensions {
    /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-clearStorageItems>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ClearStorageItemsParams {
        pub id: String,
        #[serde(rename = "storageArea")]
        pub storage_area: StorageArea,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#type-StorageArea>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum StorageArea {
        #[serde(rename = "session")]
        Session,
        #[serde(rename = "local")]
        Local,
        #[serde(rename = "sync")]
        Sync,
        #[serde(rename = "managed")]
        Managed,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-clearStorageItems>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ClearStorageItemsResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-getExtensions>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetExtensionsParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-getExtensions>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetExtensionsResult {
        pub extensions: Vec<ExtensionInfo>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#type-ExtensionInfo>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ExtensionInfo {
        pub id: String,
        pub name: String,
        pub version: String,
        pub path: String,
        pub enabled: bool,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-getStorageItems>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetStorageItemsParams {
        pub id: String,
        #[serde(rename = "storageArea")]
        pub storage_area: StorageArea,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub keys: Option<Vec<String>>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-getStorageItems>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetStorageItemsResult {
        pub data: serde_json::Map<String, serde_json::Value>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-loadUnpacked>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct LoadUnpackedParams {
        pub path: String,
        #[serde(rename = "enableInIncognito")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub enable_in_incognito: Option<bool>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-loadUnpacked>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct LoadUnpackedResult {
        pub id: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-removeStorageItems>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct RemoveStorageItemsParams {
        pub id: String,
        #[serde(rename = "storageArea")]
        pub storage_area: StorageArea,
        pub keys: Vec<String>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-removeStorageItems>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct RemoveStorageItemsResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-setStorageItems>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetStorageItemsParams {
        pub id: String,
        #[serde(rename = "storageArea")]
        pub storage_area: StorageArea,
        pub values: serde_json::Map<String, serde_json::Value>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-setStorageItems>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetStorageItemsResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-triggerAction>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct TriggerActionParams {
        pub id: String,
        #[serde(rename = "targetId")]
        pub target_id: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-triggerAction>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct TriggerActionResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-uninstall>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct UninstallParams {
        pub id: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-uninstall>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct UninstallResult {}

    use super::{CommandError, params_of};

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-clearStorageItems>
        ClearStorageItems(ClearStorageItemsParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-getExtensions>
        GetExtensions(GetExtensionsParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-getStorageItems>
        GetStorageItems(GetStorageItemsParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-loadUnpacked>
        LoadUnpacked(LoadUnpackedParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-removeStorageItems>
        RemoveStorageItems(RemoveStorageItemsParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-setStorageItems>
        SetStorageItems(SetStorageItemsParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-triggerAction>
        TriggerAction(TriggerActionParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Extensions/#method-uninstall>
        Uninstall(UninstallParams),
    }

    impl Command {
        pub(super) fn parse(
            name: &str,
            params: Option<&serde_json::Value>,
        ) -> Result<Self, CommandError> {
            match name {
                "clearStorageItems" => params_of(params).map(Self::ClearStorageItems),
                "getExtensions" => params_of(params).map(Self::GetExtensions),
                "getStorageItems" => params_of(params).map(Self::GetStorageItems),
                "loadUnpacked" => params_of(params).map(Self::LoadUnpacked),
                "removeStorageItems" => params_of(params).map(Self::RemoveStorageItems),
                "setStorageItems" => params_of(params).map(Self::SetStorageItems),
                "triggerAction" => params_of(params).map(Self::TriggerAction),
                "uninstall" => params_of(params).map(Self::Uninstall),
                _ => Err(CommandError::MethodNotFound),
            }
        }
    }
}

pub mod fetch {
    /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-continueRequest>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ContinueRequestParams {
        #[serde(rename = "requestId")]
        pub request_id: RequestId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub url: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub method: Option<String>,
        #[serde(rename = "postData")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub post_data: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub headers: Option<Vec<HeaderEntry>>,
        #[serde(rename = "interceptResponse")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub intercept_response: Option<bool>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#type-RequestId>
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct RequestId(pub String);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#type-HeaderEntry>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct HeaderEntry {
        pub name: String,
        pub value: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-continueRequest>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ContinueRequestResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-continueResponse>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ContinueResponseParams {
        #[serde(rename = "requestId")]
        pub request_id: RequestId,
        #[serde(rename = "responseCode")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub response_code: Option<i64>,
        #[serde(rename = "responsePhrase")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub response_phrase: Option<String>,
        #[serde(rename = "responseHeaders")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub response_headers: Option<Vec<HeaderEntry>>,
        #[serde(rename = "binaryResponseHeaders")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub binary_response_headers: Option<String>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-continueResponse>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ContinueResponseResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-disable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisableParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-disable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisableResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-enable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EnableParams {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub patterns: Option<Vec<RequestPattern>>,
        #[serde(rename = "handleAuthRequests")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub handle_auth_requests: Option<bool>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#type-RequestPattern>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct RequestPattern {
        #[serde(rename = "urlPattern")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub url_pattern: Option<String>,
        #[serde(rename = "resourceType")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub resource_type: Option<super::network::ResourceType>,
        #[serde(rename = "requestStage")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub request_stage: Option<RequestStage>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#type-RequestStage>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum RequestStage {
        #[serde(rename = "Request")]
        Request,
        #[serde(rename = "Response")]
        Response,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-enable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EnableResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-failRequest>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct FailRequestParams {
        #[serde(rename = "requestId")]
        pub request_id: RequestId,
        #[serde(rename = "errorReason")]
        pub error_reason: super::network::ErrorReason,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-failRequest>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct FailRequestResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-fulfillRequest>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct FulfillRequestParams {
        #[serde(rename = "requestId")]
        pub request_id: RequestId,
        #[serde(rename = "responseCode")]
        pub response_code: i64,
        #[serde(rename = "responseHeaders")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub response_headers: Option<Vec<HeaderEntry>>,
        #[serde(rename = "binaryResponseHeaders")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub binary_response_headers: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub body: Option<String>,
        #[serde(rename = "responsePhrase")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub response_phrase: Option<String>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-fulfillRequest>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct FulfillRequestResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#event-requestPaused>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct RequestPausedEvent {
        #[serde(rename = "requestId")]
        pub request_id: RequestId,
        pub request: super::network::Request,
        #[serde(rename = "frameId")]
        pub frame_id: super::page::FrameId,
        #[serde(rename = "resourceType")]
        pub resource_type: super::network::ResourceType,
        #[serde(rename = "responseErrorReason")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub response_error_reason: Option<super::network::ErrorReason>,
        #[serde(rename = "responseStatusCode")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub response_status_code: Option<i64>,
        #[serde(rename = "responseStatusText")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub response_status_text: Option<String>,
        #[serde(rename = "responseHeaders")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub response_headers: Option<Vec<HeaderEntry>>,
        #[serde(rename = "networkId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub network_id: Option<super::network::RequestId>,
        #[serde(rename = "redirectedRequestId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub redirected_request_id: Option<RequestId>,
    }

    use super::{CommandError, params_of};

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-continueRequest>
        ContinueRequest(ContinueRequestParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-continueResponse>
        ContinueResponse(ContinueResponseParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-disable>
        Disable(DisableParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-enable>
        Enable(EnableParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-failRequest>
        FailRequest(FailRequestParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Fetch/#method-fulfillRequest>
        FulfillRequest(FulfillRequestParams),
    }

    impl Command {
        pub(super) fn parse(
            name: &str,
            params: Option<&serde_json::Value>,
        ) -> Result<Self, CommandError> {
            match name {
                "continueRequest" => params_of(params).map(Self::ContinueRequest),
                "continueResponse" => params_of(params).map(Self::ContinueResponse),
                "disable" => params_of(params).map(Self::Disable),
                "enable" => params_of(params).map(Self::Enable),
                "failRequest" => params_of(params).map(Self::FailRequest),
                "fulfillRequest" => params_of(params).map(Self::FulfillRequest),
                _ => Err(CommandError::MethodNotFound),
            }
        }
    }
}

pub mod input {
    /// <https://chromedevtools.github.io/devtools-protocol/tot/Input/#method-dispatchKeyEvent>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DispatchKeyEventParams {
        pub r#type: DispatchKeyEventType,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub modifiers: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub timestamp: Option<TimeSinceEpoch>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub text: Option<String>,
        #[serde(rename = "unmodifiedText")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub unmodified_text: Option<String>,
        #[serde(rename = "keyIdentifier")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub key_identifier: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub code: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub key: Option<String>,
        #[serde(rename = "windowsVirtualKeyCode")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub windows_virtual_key_code: Option<i64>,
        #[serde(rename = "nativeVirtualKeyCode")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub native_virtual_key_code: Option<i64>,
        #[serde(rename = "autoRepeat")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub auto_repeat: Option<bool>,
        #[serde(rename = "isKeypad")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub is_keypad: Option<bool>,
        #[serde(rename = "isSystemKey")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub is_system_key: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub location: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub commands: Option<Vec<String>>,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum DispatchKeyEventType {
        #[serde(rename = "keyDown")]
        KeyDown,
        #[serde(rename = "keyUp")]
        KeyUp,
        #[serde(rename = "rawKeyDown")]
        RawKeyDown,
        #[serde(rename = "char")]
        Char,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Input/#type-TimeSinceEpoch>
    #[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct TimeSinceEpoch(pub f64);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Input/#method-dispatchKeyEvent>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DispatchKeyEventResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Input/#method-dispatchMouseEvent>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DispatchMouseEventParams {
        pub r#type: DispatchMouseEventType,
        pub x: f64,
        pub y: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub modifiers: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub timestamp: Option<TimeSinceEpoch>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub button: Option<MouseButton>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub buttons: Option<i64>,
        #[serde(rename = "clickCount")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub click_count: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub force: Option<f64>,
        #[serde(rename = "tangentialPressure")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub tangential_pressure: Option<f64>,
        #[serde(rename = "tiltX")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub tilt_x: Option<f64>,
        #[serde(rename = "tiltY")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub tilt_y: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub twist: Option<i64>,
        #[serde(rename = "deltaX")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub delta_x: Option<f64>,
        #[serde(rename = "deltaY")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub delta_y: Option<f64>,
        #[serde(rename = "pointerType")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub pointer_type: Option<DispatchMouseEventPointerType>,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum DispatchMouseEventType {
        #[serde(rename = "mousePressed")]
        MousePressed,
        #[serde(rename = "mouseReleased")]
        MouseReleased,
        #[serde(rename = "mouseMoved")]
        MouseMoved,
        #[serde(rename = "mouseWheel")]
        MouseWheel,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Input/#type-MouseButton>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MouseButton {
        #[serde(rename = "none")]
        None,
        #[serde(rename = "left")]
        Left,
        #[serde(rename = "middle")]
        Middle,
        #[serde(rename = "right")]
        Right,
        #[serde(rename = "back")]
        Back,
        #[serde(rename = "forward")]
        Forward,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum DispatchMouseEventPointerType {
        #[serde(rename = "mouse")]
        Mouse,
        #[serde(rename = "pen")]
        Pen,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Input/#method-dispatchMouseEvent>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DispatchMouseEventResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Input/#method-dispatchTouchEvent>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DispatchTouchEventParams {
        pub r#type: DispatchTouchEventType,
        #[serde(rename = "touchPoints")]
        pub touch_points: Vec<TouchPoint>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub modifiers: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub timestamp: Option<TimeSinceEpoch>,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum DispatchTouchEventType {
        #[serde(rename = "touchStart")]
        TouchStart,
        #[serde(rename = "touchEnd")]
        TouchEnd,
        #[serde(rename = "touchMove")]
        TouchMove,
        #[serde(rename = "touchCancel")]
        TouchCancel,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Input/#type-TouchPoint>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct TouchPoint {
        pub x: f64,
        pub y: f64,
        #[serde(rename = "radiusX")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub radius_x: Option<f64>,
        #[serde(rename = "radiusY")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub radius_y: Option<f64>,
        #[serde(rename = "rotationAngle")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub rotation_angle: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub force: Option<f64>,
        #[serde(rename = "tangentialPressure")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub tangential_pressure: Option<f64>,
        #[serde(rename = "tiltX")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub tilt_x: Option<f64>,
        #[serde(rename = "tiltY")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub tilt_y: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub twist: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub id: Option<f64>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Input/#method-dispatchTouchEvent>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DispatchTouchEventResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Input/#method-emulateTouchFromMouseEvent>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EmulateTouchFromMouseEventParams {
        pub r#type: EmulateTouchFromMouseEventType,
        pub x: i64,
        pub y: i64,
        pub button: MouseButton,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub timestamp: Option<TimeSinceEpoch>,
        #[serde(rename = "deltaX")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub delta_x: Option<f64>,
        #[serde(rename = "deltaY")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub delta_y: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub modifiers: Option<i64>,
        #[serde(rename = "clickCount")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub click_count: Option<i64>,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum EmulateTouchFromMouseEventType {
        #[serde(rename = "mousePressed")]
        MousePressed,
        #[serde(rename = "mouseReleased")]
        MouseReleased,
        #[serde(rename = "mouseMoved")]
        MouseMoved,
        #[serde(rename = "mouseWheel")]
        MouseWheel,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Input/#method-emulateTouchFromMouseEvent>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EmulateTouchFromMouseEventResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Input/#method-insertText>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct InsertTextParams {
        pub text: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Input/#method-insertText>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct InsertTextResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Input/#method-setInterceptDrags>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetInterceptDragsParams {
        pub enabled: bool,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Input/#method-setInterceptDrags>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetInterceptDragsResult {}

    use super::{CommandError, params_of};

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Input/#method-dispatchKeyEvent>
        DispatchKeyEvent(DispatchKeyEventParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Input/#method-dispatchMouseEvent>
        DispatchMouseEvent(DispatchMouseEventParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Input/#method-dispatchTouchEvent>
        DispatchTouchEvent(DispatchTouchEventParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Input/#method-emulateTouchFromMouseEvent>
        EmulateTouchFromMouseEvent(EmulateTouchFromMouseEventParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Input/#method-insertText>
        InsertText(InsertTextParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Input/#method-setInterceptDrags>
        SetInterceptDrags(SetInterceptDragsParams),
    }

    impl Command {
        pub(super) fn parse(
            name: &str,
            params: Option<&serde_json::Value>,
        ) -> Result<Self, CommandError> {
            match name {
                "dispatchKeyEvent" => params_of(params).map(Self::DispatchKeyEvent),
                "dispatchMouseEvent" => params_of(params).map(Self::DispatchMouseEvent),
                "dispatchTouchEvent" => params_of(params).map(Self::DispatchTouchEvent),
                "emulateTouchFromMouseEvent" => {
                    params_of(params).map(Self::EmulateTouchFromMouseEvent)
                }
                "insertText" => params_of(params).map(Self::InsertText),
                "setInterceptDrags" => params_of(params).map(Self::SetInterceptDrags),
                _ => Err(CommandError::MethodNotFound),
            }
        }
    }
}

pub mod inspector {
    /// <https://chromedevtools.github.io/devtools-protocol/tot/Inspector/#method-disable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisableParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Inspector/#method-disable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisableResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Inspector/#method-enable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EnableParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Inspector/#method-enable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EnableResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Inspector/#event-targetCrashed>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct TargetCrashedEvent {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Inspector/#event-targetReloadedAfterCrash>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct TargetReloadedAfterCrashEvent {}

    use super::{CommandError, params_of};

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Inspector/#method-disable>
        Disable(DisableParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Inspector/#method-enable>
        Enable(EnableParams),
    }

    impl Command {
        pub(super) fn parse(
            name: &str,
            params: Option<&serde_json::Value>,
        ) -> Result<Self, CommandError> {
            match name {
                "disable" => params_of(params).map(Self::Disable),
                "enable" => params_of(params).map(Self::Enable),
                _ => Err(CommandError::MethodNotFound),
            }
        }
    }
}

pub mod io {
    /// <https://chromedevtools.github.io/devtools-protocol/tot/IO/#type-StreamHandle>
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct StreamHandle(pub String);
}

pub mod log {
    /// <https://chromedevtools.github.io/devtools-protocol/tot/Log/#method-disable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisableParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Log/#method-disable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisableResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Log/#method-enable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EnableParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Log/#method-enable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EnableResult {}

    use super::{CommandError, params_of};

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Log/#method-disable>
        Disable(DisableParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Log/#method-enable>
        Enable(EnableParams),
    }

    impl Command {
        pub(super) fn parse(
            name: &str,
            params: Option<&serde_json::Value>,
        ) -> Result<Self, CommandError> {
            match name {
                "disable" => params_of(params).map(Self::Disable),
                "enable" => params_of(params).map(Self::Enable),
                _ => Err(CommandError::MethodNotFound),
            }
        }
    }
}

pub mod network {
    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-AdProvenance>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct AdProvenance {
        #[serde(rename = "filterlistRule")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub filterlist_rule: Option<String>,
        #[serde(rename = "adScriptAncestry")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub ad_script_ancestry: Option<AdAncestry>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-AdAncestry>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct AdAncestry {
        #[serde(rename = "ancestryChain")]
        pub ancestry_chain: Vec<AdScriptIdentifier>,
        #[serde(rename = "rootScriptFilterlistRule")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub root_script_filterlist_rule: Option<String>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-AdScriptIdentifier>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct AdScriptIdentifier {
        #[serde(rename = "scriptId")]
        pub script_id: super::runtime::ScriptId,
        #[serde(rename = "debuggerId")]
        pub debugger_id: super::runtime::UniqueDebuggerId,
        pub name: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-ResourceType>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ResourceType {
        #[serde(rename = "Document")]
        Document,
        #[serde(rename = "Stylesheet")]
        Stylesheet,
        #[serde(rename = "Image")]
        Image,
        #[serde(rename = "Media")]
        Media,
        #[serde(rename = "Font")]
        Font,
        #[serde(rename = "Script")]
        Script,
        #[serde(rename = "TextTrack")]
        TextTrack,
        #[serde(rename = "XHR")]
        Xhr,
        #[serde(rename = "Fetch")]
        Fetch,
        #[serde(rename = "Prefetch")]
        Prefetch,
        #[serde(rename = "EventSource")]
        EventSource,
        #[serde(rename = "WebSocket")]
        WebSocket,
        #[serde(rename = "Manifest")]
        Manifest,
        #[serde(rename = "SignedExchange")]
        SignedExchange,
        #[serde(rename = "Ping")]
        Ping,
        #[serde(rename = "CSPViolationReport")]
        CspViolationReport,
        #[serde(rename = "Preflight")]
        Preflight,
        #[serde(rename = "FedCM")]
        FedCm,
        #[serde(rename = "EmailVerification")]
        EmailVerification,
        #[serde(rename = "Other")]
        Other,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-ErrorReason>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ErrorReason {
        #[serde(rename = "Failed")]
        Failed,
        #[serde(rename = "Aborted")]
        Aborted,
        #[serde(rename = "TimedOut")]
        TimedOut,
        #[serde(rename = "AccessDenied")]
        AccessDenied,
        #[serde(rename = "ConnectionClosed")]
        ConnectionClosed,
        #[serde(rename = "ConnectionReset")]
        ConnectionReset,
        #[serde(rename = "ConnectionRefused")]
        ConnectionRefused,
        #[serde(rename = "ConnectionAborted")]
        ConnectionAborted,
        #[serde(rename = "ConnectionFailed")]
        ConnectionFailed,
        #[serde(rename = "NameNotResolved")]
        NameNotResolved,
        #[serde(rename = "InternetDisconnected")]
        InternetDisconnected,
        #[serde(rename = "AddressUnreachable")]
        AddressUnreachable,
        #[serde(rename = "BlockedByClient")]
        BlockedByClient,
        #[serde(rename = "BlockedByResponse")]
        BlockedByResponse,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-clearBrowserCache>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ClearBrowserCacheParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-clearBrowserCache>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ClearBrowserCacheResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-clearBrowserCookies>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ClearBrowserCookiesParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-clearBrowserCookies>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ClearBrowserCookiesResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-deleteCookies>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DeleteCookiesParams {
        pub name: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub url: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub domain: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub path: Option<String>,
        #[serde(rename = "partitionKey")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub partition_key: Option<CookiePartitionKey>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-CookiePartitionKey>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CookiePartitionKey {
        #[serde(rename = "topLevelSite")]
        pub top_level_site: String,
        #[serde(rename = "hasCrossSiteAncestor")]
        pub has_cross_site_ancestor: bool,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-deleteCookies>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DeleteCookiesResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-disable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisableParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-disable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisableResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-enable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EnableParams {
        #[serde(rename = "maxTotalBufferSize")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub max_total_buffer_size: Option<i64>,
        #[serde(rename = "maxResourceBufferSize")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub max_resource_buffer_size: Option<i64>,
        #[serde(rename = "maxPostDataSize")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub max_post_data_size: Option<i64>,
        #[serde(rename = "reportDirectSocketTraffic")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub report_direct_socket_traffic: Option<bool>,
        #[serde(rename = "enableDurableMessages")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub enable_durable_messages: Option<bool>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-enable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EnableResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-getAllCookies>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetAllCookiesParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-getAllCookies>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetAllCookiesResult {
        pub cookies: Vec<Cookie>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-Cookie>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct Cookie {
        pub name: String,
        pub value: String,
        pub domain: String,
        pub path: String,
        pub expires: f64,
        pub size: i64,
        #[serde(rename = "httpOnly")]
        pub http_only: bool,
        pub secure: bool,
        pub session: bool,
        #[serde(rename = "sameSite")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub same_site: Option<CookieSameSite>,
        pub priority: CookiePriority,
        #[serde(rename = "sourceScheme")]
        pub source_scheme: CookieSourceScheme,
        #[serde(rename = "sourcePort")]
        pub source_port: i64,
        #[serde(rename = "partitionKey")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub partition_key: Option<CookiePartitionKey>,
        #[serde(rename = "partitionKeyOpaque")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub partition_key_opaque: Option<bool>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-CookieSameSite>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum CookieSameSite {
        #[serde(rename = "Strict")]
        Strict,
        #[serde(rename = "Lax")]
        Lax,
        #[serde(rename = "None")]
        None,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-CookiePriority>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum CookiePriority {
        #[serde(rename = "Low")]
        Low,
        #[serde(rename = "Medium")]
        Medium,
        #[serde(rename = "High")]
        High,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-CookieSourceScheme>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum CookieSourceScheme {
        #[serde(rename = "Unset")]
        Unset,
        #[serde(rename = "NonSecure")]
        NonSecure,
        #[serde(rename = "Secure")]
        Secure,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-getCookies>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetCookiesParams {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub urls: Option<Vec<String>>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-getCookies>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetCookiesResult {
        pub cookies: Vec<Cookie>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-getResponseBody>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetResponseBodyParams {
        #[serde(rename = "requestId")]
        pub request_id: RequestId,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-RequestId>
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct RequestId(pub String);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-getResponseBody>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetResponseBodyResult {
        pub body: String,
        #[serde(rename = "base64Encoded")]
        pub base_64_encoded: bool,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-setBlockedURLs>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetBlockedUrLsParams {
        #[serde(rename = "urlPatterns")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub url_patterns: Option<Vec<BlockPattern>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub urls: Option<Vec<String>>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-BlockPattern>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct BlockPattern {
        #[serde(rename = "urlPattern")]
        pub url_pattern: String,
        pub block: bool,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-setBlockedURLs>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetBlockedUrLsResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-setBypassServiceWorker>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetBypassServiceWorkerParams {
        pub bypass: bool,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-setBypassServiceWorker>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetBypassServiceWorkerResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-setCacheDisabled>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetCacheDisabledParams {
        #[serde(rename = "cacheDisabled")]
        pub cache_disabled: bool,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-setCacheDisabled>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetCacheDisabledResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-setCookie>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetCookieParams {
        pub name: String,
        pub value: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub url: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub domain: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub path: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub secure: Option<bool>,
        #[serde(rename = "httpOnly")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub http_only: Option<bool>,
        #[serde(rename = "sameSite")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub same_site: Option<CookieSameSite>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub expires: Option<TimeSinceEpoch>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub priority: Option<CookiePriority>,
        #[serde(rename = "sourceScheme")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub source_scheme: Option<CookieSourceScheme>,
        #[serde(rename = "sourcePort")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub source_port: Option<i64>,
        #[serde(rename = "partitionKey")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub partition_key: Option<CookiePartitionKey>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-TimeSinceEpoch>
    #[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct TimeSinceEpoch(pub f64);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-setCookie>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetCookieResult {
        pub success: bool,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-setCookies>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetCookiesParams {
        pub cookies: Vec<CookieParam>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-CookieParam>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CookieParam {
        pub name: String,
        pub value: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub url: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub domain: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub path: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub secure: Option<bool>,
        #[serde(rename = "httpOnly")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub http_only: Option<bool>,
        #[serde(rename = "sameSite")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub same_site: Option<CookieSameSite>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub expires: Option<TimeSinceEpoch>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub priority: Option<CookiePriority>,
        #[serde(rename = "sourceScheme")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub source_scheme: Option<CookieSourceScheme>,
        #[serde(rename = "sourcePort")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub source_port: Option<i64>,
        #[serde(rename = "partitionKey")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub partition_key: Option<CookiePartitionKey>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-setCookies>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetCookiesResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-setExtraHTTPHeaders>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetExtraHttpHeadersParams {
        pub headers: Headers,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-Headers>
    pub type Headers = serde_json::Map<String, serde_json::Value>;

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-setExtraHTTPHeaders>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetExtraHttpHeadersResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-setUserAgentOverride>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetUserAgentOverrideParams {
        #[serde(rename = "userAgent")]
        pub user_agent: String,
        #[serde(rename = "acceptLanguage")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub accept_language: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub platform: Option<String>,
        #[serde(rename = "userAgentMetadata")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub user_agent_metadata: Option<super::emulation::UserAgentMetadata>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-setUserAgentOverride>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetUserAgentOverrideResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-LoaderId>
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct LoaderId(pub String);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-Request>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct Request {
        pub url: String,
        #[serde(rename = "urlFragment")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub url_fragment: Option<String>,
        pub method: String,
        pub headers: Headers,
        #[serde(rename = "postData")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub post_data: Option<String>,
        #[serde(rename = "hasPostData")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub has_post_data: Option<bool>,
        #[serde(rename = "postDataEntries")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub post_data_entries: Option<Vec<PostDataEntry>>,
        #[serde(rename = "mixedContentType")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub mixed_content_type: Option<super::security::MixedContentType>,
        #[serde(rename = "initialPriority")]
        pub initial_priority: ResourcePriority,
        #[serde(rename = "referrerPolicy")]
        pub referrer_policy: RequestReferrerPolicy,
        #[serde(rename = "isLinkPreload")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub is_link_preload: Option<bool>,
        #[serde(rename = "trustTokenParams")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub trust_token_params: Option<TrustTokenParams>,
        #[serde(rename = "isSameSite")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub is_same_site: Option<bool>,
        #[serde(rename = "isAdRelated")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub is_ad_related: Option<bool>,
        #[serde(rename = "adProvenance")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub ad_provenance: Option<AdProvenance>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-PostDataEntry>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct PostDataEntry {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub bytes: Option<String>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-ResourcePriority>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ResourcePriority {
        #[serde(rename = "VeryLow")]
        VeryLow,
        #[serde(rename = "Low")]
        Low,
        #[serde(rename = "Medium")]
        Medium,
        #[serde(rename = "High")]
        High,
        #[serde(rename = "VeryHigh")]
        VeryHigh,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum RequestReferrerPolicy {
        #[serde(rename = "unsafe-url")]
        UnsafeUrl,
        #[serde(rename = "no-referrer-when-downgrade")]
        NoReferrerWhenDowngrade,
        #[serde(rename = "no-referrer")]
        NoReferrer,
        #[serde(rename = "origin")]
        Origin,
        #[serde(rename = "origin-when-cross-origin")]
        OriginWhenCrossOrigin,
        #[serde(rename = "same-origin")]
        SameOrigin,
        #[serde(rename = "strict-origin")]
        StrictOrigin,
        #[serde(rename = "strict-origin-when-cross-origin")]
        StrictOriginWhenCrossOrigin,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-TrustTokenParams>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct TrustTokenParams {
        pub operation: TrustTokenOperationType,
        #[serde(rename = "refreshPolicy")]
        pub refresh_policy: TrustTokenParamsRefreshPolicy,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub issuers: Option<Vec<String>>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-TrustTokenOperationType>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum TrustTokenOperationType {
        #[serde(rename = "Issuance")]
        Issuance,
        #[serde(rename = "Redemption")]
        Redemption,
        #[serde(rename = "Signing")]
        Signing,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum TrustTokenParamsRefreshPolicy {
        #[serde(rename = "UseCached")]
        UseCached,
        #[serde(rename = "Refresh")]
        Refresh,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#event-loadingFailed>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct LoadingFailedEvent {
        #[serde(rename = "requestId")]
        pub request_id: RequestId,
        pub timestamp: MonotonicTime,
        pub r#type: ResourceType,
        #[serde(rename = "errorText")]
        pub error_text: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub canceled: Option<bool>,
        #[serde(rename = "blockedReason")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub blocked_reason: Option<BlockedReason>,
        #[serde(rename = "corsErrorStatus")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub cors_error_status: Option<CorsErrorStatus>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-MonotonicTime>
    #[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct MonotonicTime(pub f64);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-BlockedReason>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum BlockedReason {
        #[serde(rename = "other")]
        Other,
        #[serde(rename = "csp")]
        Csp,
        #[serde(rename = "mixed-content")]
        MixedContent,
        #[serde(rename = "origin")]
        Origin,
        #[serde(rename = "inspector")]
        Inspector,
        #[serde(rename = "integrity")]
        Integrity,
        #[serde(rename = "subresource-filter")]
        SubresourceFilter,
        #[serde(rename = "content-type")]
        ContentType,
        #[serde(rename = "coep-frame-resource-needs-coep-header")]
        CoepFrameResourceNeedsCoepHeader,
        #[serde(rename = "coop-sandboxed-iframe-cannot-navigate-to-coop-page")]
        CoopSandboxedIframeCannotNavigateToCoopPage,
        #[serde(rename = "corp-not-same-origin")]
        CorpNotSameOrigin,
        #[serde(rename = "corp-not-same-origin-after-defaulted-to-same-origin-by-coep")]
        CorpNotSameOriginAfterDefaultedToSameOriginByCoep,
        #[serde(rename = "corp-not-same-origin-after-defaulted-to-same-origin-by-dip")]
        CorpNotSameOriginAfterDefaultedToSameOriginByDip,
        #[serde(rename = "corp-not-same-origin-after-defaulted-to-same-origin-by-coep-and-dip")]
        CorpNotSameOriginAfterDefaultedToSameOriginByCoepAndDip,
        #[serde(rename = "corp-not-same-site")]
        CorpNotSameSite,
        #[serde(rename = "sri-message-signature-mismatch")]
        SriMessageSignatureMismatch,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-CorsErrorStatus>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CorsErrorStatus {
        #[serde(rename = "corsError")]
        pub cors_error: CorsError,
        #[serde(rename = "failedParameter")]
        pub failed_parameter: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-CorsError>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum CorsError {
        #[serde(rename = "DisallowedByMode")]
        DisallowedByMode,
        #[serde(rename = "InvalidResponse")]
        InvalidResponse,
        #[serde(rename = "WildcardOriginNotAllowed")]
        WildcardOriginNotAllowed,
        #[serde(rename = "MissingAllowOriginHeader")]
        MissingAllowOriginHeader,
        #[serde(rename = "MultipleAllowOriginValues")]
        MultipleAllowOriginValues,
        #[serde(rename = "InvalidAllowOriginValue")]
        InvalidAllowOriginValue,
        #[serde(rename = "AllowOriginMismatch")]
        AllowOriginMismatch,
        #[serde(rename = "InvalidAllowCredentials")]
        InvalidAllowCredentials,
        #[serde(rename = "CorsDisabledScheme")]
        CorsDisabledScheme,
        #[serde(rename = "PreflightInvalidStatus")]
        PreflightInvalidStatus,
        #[serde(rename = "PreflightDisallowedRedirect")]
        PreflightDisallowedRedirect,
        #[serde(rename = "PreflightWildcardOriginNotAllowed")]
        PreflightWildcardOriginNotAllowed,
        #[serde(rename = "PreflightMissingAllowOriginHeader")]
        PreflightMissingAllowOriginHeader,
        #[serde(rename = "PreflightMultipleAllowOriginValues")]
        PreflightMultipleAllowOriginValues,
        #[serde(rename = "PreflightInvalidAllowOriginValue")]
        PreflightInvalidAllowOriginValue,
        #[serde(rename = "PreflightAllowOriginMismatch")]
        PreflightAllowOriginMismatch,
        #[serde(rename = "PreflightInvalidAllowCredentials")]
        PreflightInvalidAllowCredentials,
        #[serde(rename = "PreflightMissingAllowExternal")]
        PreflightMissingAllowExternal,
        #[serde(rename = "PreflightInvalidAllowExternal")]
        PreflightInvalidAllowExternal,
        #[serde(rename = "InvalidAllowMethodsPreflightResponse")]
        InvalidAllowMethodsPreflightResponse,
        #[serde(rename = "InvalidAllowHeadersPreflightResponse")]
        InvalidAllowHeadersPreflightResponse,
        #[serde(rename = "MethodDisallowedByPreflightResponse")]
        MethodDisallowedByPreflightResponse,
        #[serde(rename = "HeaderDisallowedByPreflightResponse")]
        HeaderDisallowedByPreflightResponse,
        #[serde(rename = "RedirectContainsCredentials")]
        RedirectContainsCredentials,
        #[serde(rename = "InsecureLocalNetwork")]
        InsecureLocalNetwork,
        #[serde(rename = "InvalidLocalNetworkAccess")]
        InvalidLocalNetworkAccess,
        #[serde(rename = "NoCorsRedirectModeNotFollow")]
        NoCorsRedirectModeNotFollow,
        #[serde(rename = "LocalNetworkAccessPermissionDenied")]
        LocalNetworkAccessPermissionDenied,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#event-loadingFinished>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct LoadingFinishedEvent {
        #[serde(rename = "requestId")]
        pub request_id: RequestId,
        pub timestamp: MonotonicTime,
        #[serde(rename = "encodedDataLength")]
        pub encoded_data_length: f64,
        #[serde(rename = "encodedBodyLength")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub encoded_body_length: Option<f64>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#event-requestWillBeSent>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct RequestWillBeSentEvent {
        #[serde(rename = "requestId")]
        pub request_id: RequestId,
        #[serde(rename = "loaderId")]
        pub loader_id: LoaderId,
        #[serde(rename = "documentURL")]
        pub document_url: String,
        pub request: Request,
        pub timestamp: MonotonicTime,
        #[serde(rename = "wallTime")]
        pub wall_time: TimeSinceEpoch,
        pub initiator: Initiator,
        #[serde(rename = "redirectHasExtraInfo")]
        pub redirect_has_extra_info: bool,
        #[serde(rename = "redirectResponse")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub redirect_response: Option<Response>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub r#type: Option<ResourceType>,
        #[serde(rename = "frameId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub frame_id: Option<super::page::FrameId>,
        #[serde(rename = "hasUserGesture")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub has_user_gesture: Option<bool>,
        #[serde(rename = "renderBlockingBehavior")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub render_blocking_behavior: Option<RenderBlockingBehavior>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-Initiator>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct Initiator {
        pub r#type: InitiatorType,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub stack: Option<super::runtime::StackTrace>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub url: Option<String>,
        #[serde(rename = "lineNumber")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub line_number: Option<f64>,
        #[serde(rename = "columnNumber")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub column_number: Option<f64>,
        #[serde(rename = "requestId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub request_id: Option<RequestId>,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum InitiatorType {
        #[serde(rename = "parser")]
        Parser,
        #[serde(rename = "script")]
        Script,
        #[serde(rename = "preload")]
        Preload,
        #[serde(rename = "SignedExchange")]
        SignedExchange,
        #[serde(rename = "preflight")]
        Preflight,
        #[serde(rename = "FedCM")]
        FedCm,
        #[serde(rename = "EmailVerification")]
        EmailVerification,
        #[serde(rename = "other")]
        Other,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-Response>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct Response {
        pub url: String,
        pub status: i64,
        #[serde(rename = "statusText")]
        pub status_text: String,
        pub headers: Headers,
        #[serde(rename = "headersText")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub headers_text: Option<String>,
        #[serde(rename = "mimeType")]
        pub mime_type: String,
        pub charset: String,
        #[serde(rename = "requestHeaders")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub request_headers: Option<Headers>,
        #[serde(rename = "requestHeadersText")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub request_headers_text: Option<String>,
        #[serde(rename = "connectionReused")]
        pub connection_reused: bool,
        #[serde(rename = "connectionId")]
        pub connection_id: f64,
        #[serde(rename = "remoteIPAddress")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub remote_ip_address: Option<String>,
        #[serde(rename = "remotePort")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub remote_port: Option<i64>,
        #[serde(rename = "fromDiskCache")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub from_disk_cache: Option<bool>,
        #[serde(rename = "fromServiceWorker")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub from_service_worker: Option<bool>,
        #[serde(rename = "fromPrefetchCache")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub from_prefetch_cache: Option<bool>,
        #[serde(rename = "fromEarlyHints")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub from_early_hints: Option<bool>,
        #[serde(rename = "serviceWorkerRouterInfo")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub service_worker_router_info: Option<ServiceWorkerRouterInfo>,
        #[serde(rename = "encodedDataLength")]
        pub encoded_data_length: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub timing: Option<ResourceTiming>,
        #[serde(rename = "serviceWorkerResponseSource")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub service_worker_response_source: Option<ServiceWorkerResponseSource>,
        #[serde(rename = "responseTime")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub response_time: Option<TimeSinceEpoch>,
        #[serde(rename = "cacheStorageCacheName")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub cache_storage_cache_name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub protocol: Option<String>,
        #[serde(rename = "alternateProtocolUsage")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub alternate_protocol_usage: Option<AlternateProtocolUsage>,
        #[serde(rename = "securityState")]
        pub security_state: super::security::SecurityState,
        #[serde(rename = "securityDetails")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub security_details: Option<SecurityDetails>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-ServiceWorkerRouterInfo>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ServiceWorkerRouterInfo {
        #[serde(rename = "ruleIdMatched")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub rule_id_matched: Option<i64>,
        #[serde(rename = "matchedSourceType")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub matched_source_type: Option<ServiceWorkerRouterSource>,
        #[serde(rename = "actualSourceType")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub actual_source_type: Option<ServiceWorkerRouterSource>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-ServiceWorkerRouterSource>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ServiceWorkerRouterSource {
        #[serde(rename = "network")]
        Network,
        #[serde(rename = "cache")]
        Cache,
        #[serde(rename = "fetch-event")]
        FetchEvent,
        #[serde(rename = "race-network-and-fetch-handler")]
        RaceNetworkAndFetchHandler,
        #[serde(rename = "race-network-and-cache")]
        RaceNetworkAndCache,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-ResourceTiming>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ResourceTiming {
        #[serde(rename = "requestTime")]
        pub request_time: f64,
        #[serde(rename = "proxyStart")]
        pub proxy_start: f64,
        #[serde(rename = "proxyEnd")]
        pub proxy_end: f64,
        #[serde(rename = "dnsStart")]
        pub dns_start: f64,
        #[serde(rename = "dnsEnd")]
        pub dns_end: f64,
        #[serde(rename = "connectStart")]
        pub connect_start: f64,
        #[serde(rename = "connectEnd")]
        pub connect_end: f64,
        #[serde(rename = "sslStart")]
        pub ssl_start: f64,
        #[serde(rename = "sslEnd")]
        pub ssl_end: f64,
        #[serde(rename = "workerStart")]
        pub worker_start: f64,
        #[serde(rename = "workerReady")]
        pub worker_ready: f64,
        #[serde(rename = "workerFetchStart")]
        pub worker_fetch_start: f64,
        #[serde(rename = "workerRespondWithSettled")]
        pub worker_respond_with_settled: f64,
        #[serde(rename = "workerRouterEvaluationStart")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub worker_router_evaluation_start: Option<f64>,
        #[serde(rename = "workerCacheLookupStart")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub worker_cache_lookup_start: Option<f64>,
        #[serde(rename = "sendStart")]
        pub send_start: f64,
        #[serde(rename = "sendEnd")]
        pub send_end: f64,
        #[serde(rename = "pushStart")]
        pub push_start: f64,
        #[serde(rename = "pushEnd")]
        pub push_end: f64,
        #[serde(rename = "receiveHeadersStart")]
        pub receive_headers_start: f64,
        #[serde(rename = "receiveHeadersEnd")]
        pub receive_headers_end: f64,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-ServiceWorkerResponseSource>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ServiceWorkerResponseSource {
        #[serde(rename = "cache-storage")]
        CacheStorage,
        #[serde(rename = "http-cache")]
        HttpCache,
        #[serde(rename = "fallback-code")]
        FallbackCode,
        #[serde(rename = "network")]
        Network,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-AlternateProtocolUsage>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum AlternateProtocolUsage {
        #[serde(rename = "alternativeJobWonWithoutRace")]
        AlternativeJobWonWithoutRace,
        #[serde(rename = "alternativeJobWonRace")]
        AlternativeJobWonRace,
        #[serde(rename = "mainJobWonRace")]
        MainJobWonRace,
        #[serde(rename = "mappingMissing")]
        MappingMissing,
        #[serde(rename = "broken")]
        Broken,
        #[serde(rename = "dnsAlpnH3JobWonWithoutRace")]
        DnsAlpnH3JobWonWithoutRace,
        #[serde(rename = "dnsAlpnH3JobWonRace")]
        DnsAlpnH3JobWonRace,
        #[serde(rename = "unspecifiedReason")]
        UnspecifiedReason,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-SecurityDetails>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SecurityDetails {
        pub protocol: String,
        #[serde(rename = "keyExchange")]
        pub key_exchange: String,
        #[serde(rename = "keyExchangeGroup")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub key_exchange_group: Option<String>,
        pub cipher: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub mac: Option<String>,
        #[serde(rename = "certificateId")]
        pub certificate_id: super::security::CertificateId,
        #[serde(rename = "subjectName")]
        pub subject_name: String,
        #[serde(rename = "sanList")]
        pub san_list: Vec<String>,
        pub issuer: String,
        #[serde(rename = "validFrom")]
        pub valid_from: TimeSinceEpoch,
        #[serde(rename = "validTo")]
        pub valid_to: TimeSinceEpoch,
        #[serde(rename = "signedCertificateTimestampList")]
        pub signed_certificate_timestamp_list: Vec<SignedCertificateTimestamp>,
        #[serde(rename = "certificateTransparencyCompliance")]
        pub certificate_transparency_compliance: CertificateTransparencyCompliance,
        #[serde(rename = "serverSignatureAlgorithm")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub server_signature_algorithm: Option<i64>,
        #[serde(rename = "encryptedClientHello")]
        pub encrypted_client_hello: bool,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-SignedCertificateTimestamp>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SignedCertificateTimestamp {
        pub status: String,
        pub origin: String,
        #[serde(rename = "logDescription")]
        pub log_description: String,
        #[serde(rename = "logId")]
        pub log_id: String,
        pub timestamp: f64,
        #[serde(rename = "hashAlgorithm")]
        pub hash_algorithm: String,
        #[serde(rename = "signatureAlgorithm")]
        pub signature_algorithm: String,
        #[serde(rename = "signatureData")]
        pub signature_data: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-CertificateTransparencyCompliance>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum CertificateTransparencyCompliance {
        #[serde(rename = "unknown")]
        Unknown,
        #[serde(rename = "not-compliant")]
        NotCompliant,
        #[serde(rename = "compliant")]
        Compliant,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#type-RenderBlockingBehavior>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum RenderBlockingBehavior {
        #[serde(rename = "Blocking")]
        Blocking,
        #[serde(rename = "InBodyParserBlocking")]
        InBodyParserBlocking,
        #[serde(rename = "NonBlocking")]
        NonBlocking,
        #[serde(rename = "NonBlockingDynamic")]
        NonBlockingDynamic,
        #[serde(rename = "PotentiallyBlocking")]
        PotentiallyBlocking,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#event-responseReceived>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ResponseReceivedEvent {
        #[serde(rename = "requestId")]
        pub request_id: RequestId,
        #[serde(rename = "loaderId")]
        pub loader_id: LoaderId,
        pub timestamp: MonotonicTime,
        pub r#type: ResourceType,
        pub response: Response,
        #[serde(rename = "hasExtraInfo")]
        pub has_extra_info: bool,
        #[serde(rename = "frameId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub frame_id: Option<super::page::FrameId>,
    }

    use super::{CommandError, params_of};

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-clearBrowserCache>
        ClearBrowserCache(ClearBrowserCacheParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-clearBrowserCookies>
        ClearBrowserCookies(ClearBrowserCookiesParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-deleteCookies>
        DeleteCookies(DeleteCookiesParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-disable>
        Disable(DisableParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-enable>
        Enable(EnableParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-getAllCookies>
        GetAllCookies(GetAllCookiesParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-getCookies>
        GetCookies(GetCookiesParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-getResponseBody>
        GetResponseBody(GetResponseBodyParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-setBlockedURLs>
        SetBlockedUrLs(SetBlockedUrLsParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-setBypassServiceWorker>
        SetBypassServiceWorker(SetBypassServiceWorkerParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-setCacheDisabled>
        SetCacheDisabled(SetCacheDisabledParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-setCookie>
        SetCookie(SetCookieParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-setCookies>
        SetCookies(SetCookiesParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-setExtraHTTPHeaders>
        SetExtraHttpHeaders(SetExtraHttpHeadersParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Network/#method-setUserAgentOverride>
        SetUserAgentOverride(SetUserAgentOverrideParams),
    }

    impl Command {
        pub(super) fn parse(
            name: &str,
            params: Option<&serde_json::Value>,
        ) -> Result<Self, CommandError> {
            match name {
                "clearBrowserCache" => params_of(params).map(Self::ClearBrowserCache),
                "clearBrowserCookies" => params_of(params).map(Self::ClearBrowserCookies),
                "deleteCookies" => params_of(params).map(Self::DeleteCookies),
                "disable" => params_of(params).map(Self::Disable),
                "enable" => params_of(params).map(Self::Enable),
                "getAllCookies" => params_of(params).map(Self::GetAllCookies),
                "getCookies" => params_of(params).map(Self::GetCookies),
                "getResponseBody" => params_of(params).map(Self::GetResponseBody),
                "setBlockedURLs" => params_of(params).map(Self::SetBlockedUrLs),
                "setBypassServiceWorker" => params_of(params).map(Self::SetBypassServiceWorker),
                "setCacheDisabled" => params_of(params).map(Self::SetCacheDisabled),
                "setCookie" => params_of(params).map(Self::SetCookie),
                "setCookies" => params_of(params).map(Self::SetCookies),
                "setExtraHTTPHeaders" => params_of(params).map(Self::SetExtraHttpHeaders),
                "setUserAgentOverride" => params_of(params).map(Self::SetUserAgentOverride),
                _ => Err(CommandError::MethodNotFound),
            }
        }
    }
}

pub mod overlay {
    /// <https://chromedevtools.github.io/devtools-protocol/tot/Overlay/#method-disable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisableParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Overlay/#method-disable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisableResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Overlay/#method-enable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EnableParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Overlay/#method-enable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EnableResult {}

    use super::{CommandError, params_of};

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Overlay/#method-disable>
        Disable(DisableParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Overlay/#method-enable>
        Enable(EnableParams),
    }

    impl Command {
        pub(super) fn parse(
            name: &str,
            params: Option<&serde_json::Value>,
        ) -> Result<Self, CommandError> {
            match name {
                "disable" => params_of(params).map(Self::Disable),
                "enable" => params_of(params).map(Self::Enable),
                _ => Err(CommandError::MethodNotFound),
            }
        }
    }
}

pub mod page {
    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-FrameId>
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct FrameId(pub String);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-Viewport>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct Viewport {
        pub x: f64,
        pub y: f64,
        pub width: f64,
        pub height: f64,
        pub scale: f64,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-addScriptToEvaluateOnNewDocument>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct AddScriptToEvaluateOnNewDocumentParams {
        pub source: String,
        #[serde(rename = "worldName")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub world_name: Option<String>,
        #[serde(rename = "includeCommandLineAPI")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub include_command_line_api: Option<bool>,
        #[serde(rename = "runImmediately")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub run_immediately: Option<bool>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-addScriptToEvaluateOnNewDocument>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct AddScriptToEvaluateOnNewDocumentResult {
        pub identifier: ScriptIdentifier,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-ScriptIdentifier>
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct ScriptIdentifier(pub String);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-bringToFront>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct BringToFrontParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-bringToFront>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct BringToFrontResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-captureScreenshot>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CaptureScreenshotParams {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub format: Option<CaptureScreenshotFormat>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub quality: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub clip: Option<Viewport>,
        #[serde(rename = "fromSurface")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub from_surface: Option<bool>,
        #[serde(rename = "captureBeyondViewport")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub capture_beyond_viewport: Option<bool>,
        #[serde(rename = "optimizeForSpeed")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub optimize_for_speed: Option<bool>,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum CaptureScreenshotFormat {
        #[serde(rename = "jpeg")]
        Jpeg,
        #[serde(rename = "png")]
        Png,
        #[serde(rename = "webp")]
        Webp,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-captureScreenshot>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CaptureScreenshotResult {
        pub data: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-createIsolatedWorld>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CreateIsolatedWorldParams {
        #[serde(rename = "frameId")]
        pub frame_id: FrameId,
        #[serde(rename = "worldName")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub world_name: Option<String>,
        #[serde(rename = "grantUniveralAccess")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub grant_univeral_access: Option<bool>,
        #[serde(rename = "contentSecurityPolicy")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub content_security_policy: Option<String>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-createIsolatedWorld>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CreateIsolatedWorldResult {
        #[serde(rename = "executionContextId")]
        pub execution_context_id: super::runtime::ExecutionContextId,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-disable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisableParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-disable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisableResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-enable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EnableParams {
        #[serde(rename = "enableFileChooserOpenedEvent")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub enable_file_chooser_opened_event: Option<bool>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-enable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EnableResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-getFrameTree>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetFrameTreeParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-getFrameTree>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetFrameTreeResult {
        #[serde(rename = "frameTree")]
        pub frame_tree: FrameTree,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-FrameTree>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct FrameTree {
        pub frame: Frame,
        #[serde(rename = "childFrames")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub child_frames: Option<Vec<FrameTree>>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-Frame>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct Frame {
        pub id: FrameId,
        #[serde(rename = "parentId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub parent_id: Option<FrameId>,
        #[serde(rename = "loaderId")]
        pub loader_id: super::network::LoaderId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub name: Option<String>,
        pub url: String,
        #[serde(rename = "urlFragment")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub url_fragment: Option<String>,
        #[serde(rename = "domainAndRegistry")]
        pub domain_and_registry: String,
        #[serde(rename = "securityOrigin")]
        pub security_origin: String,
        #[serde(rename = "securityOriginDetails")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub security_origin_details: Option<SecurityOriginDetails>,
        #[serde(rename = "mimeType")]
        pub mime_type: String,
        #[serde(rename = "unreachableUrl")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub unreachable_url: Option<String>,
        #[serde(rename = "adFrameStatus")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub ad_frame_status: Option<AdFrameStatus>,
        #[serde(rename = "secureContextType")]
        pub secure_context_type: SecureContextType,
        #[serde(rename = "crossOriginIsolatedContextType")]
        pub cross_origin_isolated_context_type: CrossOriginIsolatedContextType,
        #[serde(rename = "gatedAPIFeatures")]
        pub gated_api_features: Vec<GatedApiFeatures>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-SecurityOriginDetails>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SecurityOriginDetails {
        #[serde(rename = "isLocalhost")]
        pub is_localhost: bool,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-AdFrameStatus>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct AdFrameStatus {
        #[serde(rename = "adFrameType")]
        pub ad_frame_type: AdFrameType,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub explanations: Option<Vec<AdFrameExplanation>>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-AdFrameType>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum AdFrameType {
        #[serde(rename = "none")]
        None,
        #[serde(rename = "child")]
        Child,
        #[serde(rename = "root")]
        Root,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-AdFrameExplanation>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum AdFrameExplanation {
        #[serde(rename = "ParentIsAd")]
        ParentIsAd,
        #[serde(rename = "CreatedByAdScript")]
        CreatedByAdScript,
        #[serde(rename = "MatchedBlockingRule")]
        MatchedBlockingRule,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-SecureContextType>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum SecureContextType {
        #[serde(rename = "Secure")]
        Secure,
        #[serde(rename = "SecureLocalhost")]
        SecureLocalhost,
        #[serde(rename = "InsecureScheme")]
        InsecureScheme,
        #[serde(rename = "InsecureAncestor")]
        InsecureAncestor,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-CrossOriginIsolatedContextType>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum CrossOriginIsolatedContextType {
        #[serde(rename = "Isolated")]
        Isolated,
        #[serde(rename = "NotIsolated")]
        NotIsolated,
        #[serde(rename = "NotIsolatedFeatureDisabled")]
        NotIsolatedFeatureDisabled,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-GatedAPIFeatures>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum GatedApiFeatures {
        #[serde(rename = "SharedArrayBuffers")]
        SharedArrayBuffers,
        #[serde(rename = "SharedArrayBuffersTransferAllowed")]
        SharedArrayBuffersTransferAllowed,
        #[serde(rename = "PerformanceMeasureMemory")]
        PerformanceMeasureMemory,
        #[serde(rename = "PerformanceProfile")]
        PerformanceProfile,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-getLayoutMetrics>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetLayoutMetricsParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-getLayoutMetrics>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetLayoutMetricsResult {
        #[serde(rename = "layoutViewport")]
        pub layout_viewport: LayoutViewport,
        #[serde(rename = "visualViewport")]
        pub visual_viewport: VisualViewport,
        #[serde(rename = "contentSize")]
        pub content_size: super::dom::Rect,
        #[serde(rename = "cssLayoutViewport")]
        pub css_layout_viewport: LayoutViewport,
        #[serde(rename = "cssVisualViewport")]
        pub css_visual_viewport: VisualViewport,
        #[serde(rename = "cssContentSize")]
        pub css_content_size: super::dom::Rect,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-LayoutViewport>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct LayoutViewport {
        #[serde(rename = "pageX")]
        pub page_x: i64,
        #[serde(rename = "pageY")]
        pub page_y: i64,
        #[serde(rename = "clientWidth")]
        pub client_width: i64,
        #[serde(rename = "clientHeight")]
        pub client_height: i64,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-VisualViewport>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct VisualViewport {
        #[serde(rename = "offsetX")]
        pub offset_x: f64,
        #[serde(rename = "offsetY")]
        pub offset_y: f64,
        #[serde(rename = "pageX")]
        pub page_x: f64,
        #[serde(rename = "pageY")]
        pub page_y: f64,
        #[serde(rename = "clientWidth")]
        pub client_width: f64,
        #[serde(rename = "clientHeight")]
        pub client_height: f64,
        pub scale: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub zoom: Option<f64>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-getNavigationHistory>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetNavigationHistoryParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-getNavigationHistory>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetNavigationHistoryResult {
        #[serde(rename = "currentIndex")]
        pub current_index: i64,
        pub entries: Vec<NavigationEntry>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-NavigationEntry>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct NavigationEntry {
        pub id: i64,
        pub url: String,
        #[serde(rename = "userTypedURL")]
        pub user_typed_url: String,
        pub title: String,
        #[serde(rename = "transitionType")]
        pub transition_type: TransitionType,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-TransitionType>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum TransitionType {
        #[serde(rename = "link")]
        Link,
        #[serde(rename = "typed")]
        Typed,
        #[serde(rename = "address_bar")]
        AddressBar,
        #[serde(rename = "auto_bookmark")]
        AutoBookmark,
        #[serde(rename = "auto_subframe")]
        AutoSubframe,
        #[serde(rename = "manual_subframe")]
        ManualSubframe,
        #[serde(rename = "generated")]
        Generated,
        #[serde(rename = "auto_toplevel")]
        AutoToplevel,
        #[serde(rename = "form_submit")]
        FormSubmit,
        #[serde(rename = "reload")]
        Reload,
        #[serde(rename = "keyword")]
        Keyword,
        #[serde(rename = "keyword_generated")]
        KeywordGenerated,
        #[serde(rename = "other")]
        Other,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-getResourceTree>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetResourceTreeParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-getResourceTree>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetResourceTreeResult {
        #[serde(rename = "frameTree")]
        pub frame_tree: FrameResourceTree,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-FrameResourceTree>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct FrameResourceTree {
        pub frame: Frame,
        #[serde(rename = "childFrames")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub child_frames: Option<Vec<FrameResourceTree>>,
        pub resources: Vec<FrameResource>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-FrameResource>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct FrameResource {
        pub url: String,
        pub r#type: super::network::ResourceType,
        #[serde(rename = "mimeType")]
        pub mime_type: String,
        #[serde(rename = "lastModified")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub last_modified: Option<super::network::TimeSinceEpoch>,
        #[serde(rename = "contentSize")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub content_size: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub failed: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub canceled: Option<bool>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-handleJavaScriptDialog>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct HandleJavaScriptDialogParams {
        pub accept: bool,
        #[serde(rename = "promptText")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub prompt_text: Option<String>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-handleJavaScriptDialog>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct HandleJavaScriptDialogResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-navigate>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct NavigateParams {
        pub url: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub referrer: Option<String>,
        #[serde(rename = "transitionType")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub transition_type: Option<TransitionType>,
        #[serde(rename = "frameId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub frame_id: Option<FrameId>,
        #[serde(rename = "referrerPolicy")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub referrer_policy: Option<ReferrerPolicy>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-ReferrerPolicy>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ReferrerPolicy {
        #[serde(rename = "noReferrer")]
        NoReferrer,
        #[serde(rename = "noReferrerWhenDowngrade")]
        NoReferrerWhenDowngrade,
        #[serde(rename = "origin")]
        Origin,
        #[serde(rename = "originWhenCrossOrigin")]
        OriginWhenCrossOrigin,
        #[serde(rename = "sameOrigin")]
        SameOrigin,
        #[serde(rename = "strictOrigin")]
        StrictOrigin,
        #[serde(rename = "strictOriginWhenCrossOrigin")]
        StrictOriginWhenCrossOrigin,
        #[serde(rename = "unsafeUrl")]
        UnsafeUrl,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-navigate>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct NavigateResult {
        #[serde(rename = "frameId")]
        pub frame_id: FrameId,
        #[serde(rename = "loaderId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub loader_id: Option<super::network::LoaderId>,
        #[serde(rename = "errorText")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub error_text: Option<String>,
        #[serde(rename = "isDownload")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub is_download: Option<bool>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-navigateToHistoryEntry>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct NavigateToHistoryEntryParams {
        #[serde(rename = "entryId")]
        pub entry_id: i64,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-navigateToHistoryEntry>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct NavigateToHistoryEntryResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-reload>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ReloadParams {
        #[serde(rename = "ignoreCache")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub ignore_cache: Option<bool>,
        #[serde(rename = "scriptToEvaluateOnLoad")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub script_to_evaluate_on_load: Option<String>,
        #[serde(rename = "loaderId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub loader_id: Option<super::network::LoaderId>,
        #[serde(rename = "checkForRepost")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub check_for_repost: Option<bool>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-reload>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ReloadResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-removeScriptToEvaluateOnNewDocument>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct RemoveScriptToEvaluateOnNewDocumentParams {
        pub identifier: ScriptIdentifier,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-removeScriptToEvaluateOnNewDocument>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct RemoveScriptToEvaluateOnNewDocumentResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-screencastFrameAck>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ScreencastFrameAckParams {
        #[serde(rename = "sessionId")]
        pub session_id: i64,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-screencastFrameAck>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ScreencastFrameAckResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-setDocumentContent>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetDocumentContentParams {
        #[serde(rename = "frameId")]
        pub frame_id: FrameId,
        pub html: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-setDocumentContent>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetDocumentContentResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-setFontFamilies>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetFontFamiliesParams {
        #[serde(rename = "fontFamilies")]
        pub font_families: FontFamilies,
        #[serde(rename = "forScripts")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub for_scripts: Option<Vec<ScriptFontFamilies>>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-FontFamilies>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct FontFamilies {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub standard: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fixed: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub serif: Option<String>,
        #[serde(rename = "sansSerif")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub sans_serif: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub cursive: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fantasy: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub math: Option<String>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-ScriptFontFamilies>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ScriptFontFamilies {
        pub script: String,
        #[serde(rename = "fontFamilies")]
        pub font_families: FontFamilies,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-setFontFamilies>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetFontFamiliesResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-setLifecycleEventsEnabled>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetLifecycleEventsEnabledParams {
        pub enabled: bool,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-setLifecycleEventsEnabled>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetLifecycleEventsEnabledResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-startScreencast>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct StartScreencastParams {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub format: Option<StartScreencastFormat>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub quality: Option<i64>,
        #[serde(rename = "maxWidth")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub max_width: Option<i64>,
        #[serde(rename = "maxHeight")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub max_height: Option<i64>,
        #[serde(rename = "everyNthFrame")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub every_nth_frame: Option<i64>,
        #[serde(rename = "maxFramesInFlight")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub max_frames_in_flight: Option<i64>,
        #[serde(rename = "sendLastFrame")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub send_last_frame: Option<bool>,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum StartScreencastFormat {
        #[serde(rename = "jpeg")]
        Jpeg,
        #[serde(rename = "png")]
        Png,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-startScreencast>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct StartScreencastResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-stopLoading>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct StopLoadingParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-stopLoading>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct StopLoadingResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-stopScreencast>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct StopScreencastParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-stopScreencast>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct StopScreencastResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#event-documentOpened>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DocumentOpenedEvent {
        pub frame: Frame,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#event-domContentEventFired>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DomContentEventFiredEvent {
        pub timestamp: super::network::MonotonicTime,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#event-frameAttached>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct FrameAttachedEvent {
        #[serde(rename = "frameId")]
        pub frame_id: FrameId,
        #[serde(rename = "parentFrameId")]
        pub parent_frame_id: FrameId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub stack: Option<super::runtime::StackTrace>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#event-frameDetached>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct FrameDetachedEvent {
        #[serde(rename = "frameId")]
        pub frame_id: FrameId,
        pub reason: FrameDetachedReason,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum FrameDetachedReason {
        #[serde(rename = "remove")]
        Remove,
        #[serde(rename = "swap")]
        Swap,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#event-frameNavigated>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct FrameNavigatedEvent {
        pub frame: Frame,
        pub r#type: NavigationType,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-NavigationType>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum NavigationType {
        #[serde(rename = "Navigation")]
        Navigation,
        #[serde(rename = "BackForwardCacheRestore")]
        BackForwardCacheRestore,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#event-javascriptDialogClosed>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct JavascriptDialogClosedEvent {
        #[serde(rename = "frameId")]
        pub frame_id: FrameId,
        pub result: bool,
        #[serde(rename = "userInput")]
        pub user_input: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#event-javascriptDialogOpening>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct JavascriptDialogOpeningEvent {
        pub url: String,
        #[serde(rename = "frameId")]
        pub frame_id: FrameId,
        pub message: String,
        pub r#type: DialogType,
        #[serde(rename = "hasBrowserHandler")]
        pub has_browser_handler: bool,
        #[serde(rename = "defaultPrompt")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub default_prompt: Option<String>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-DialogType>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum DialogType {
        #[serde(rename = "alert")]
        Alert,
        #[serde(rename = "confirm")]
        Confirm,
        #[serde(rename = "prompt")]
        Prompt,
        #[serde(rename = "beforeunload")]
        Beforeunload,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#event-lifecycleEvent>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct LifecycleEventEvent {
        #[serde(rename = "frameId")]
        pub frame_id: FrameId,
        #[serde(rename = "loaderId")]
        pub loader_id: super::network::LoaderId,
        pub name: String,
        pub timestamp: super::network::MonotonicTime,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#event-loadEventFired>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct LoadEventFiredEvent {
        pub timestamp: super::network::MonotonicTime,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#event-navigatedWithinDocument>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct NavigatedWithinDocumentEvent {
        #[serde(rename = "frameId")]
        pub frame_id: FrameId,
        pub url: String,
        #[serde(rename = "navigationType")]
        pub navigation_type: NavigatedWithinDocumentNavigationType,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum NavigatedWithinDocumentNavigationType {
        #[serde(rename = "fragment")]
        Fragment,
        #[serde(rename = "historyApi")]
        HistoryApi,
        #[serde(rename = "other")]
        Other,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#event-screencastFrame>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ScreencastFrameEvent {
        pub data: String,
        pub metadata: ScreencastFrameMetadata,
        #[serde(rename = "sessionId")]
        pub session_id: i64,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#type-ScreencastFrameMetadata>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ScreencastFrameMetadata {
        #[serde(rename = "offsetTop")]
        pub offset_top: f64,
        #[serde(rename = "pageScaleFactor")]
        pub page_scale_factor: f64,
        #[serde(rename = "deviceWidth")]
        pub device_width: f64,
        #[serde(rename = "deviceHeight")]
        pub device_height: f64,
        #[serde(rename = "scrollOffsetX")]
        pub scroll_offset_x: f64,
        #[serde(rename = "scrollOffsetY")]
        pub scroll_offset_y: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub timestamp: Option<super::network::TimeSinceEpoch>,
        #[serde(rename = "monotonicTimestamp")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub monotonic_timestamp: Option<super::network::MonotonicTime>,
    }

    use super::{CommandError, params_of};

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-addScriptToEvaluateOnNewDocument>
        AddScriptToEvaluateOnNewDocument(AddScriptToEvaluateOnNewDocumentParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-bringToFront>
        BringToFront(BringToFrontParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-captureScreenshot>
        CaptureScreenshot(CaptureScreenshotParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-createIsolatedWorld>
        CreateIsolatedWorld(CreateIsolatedWorldParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-disable>
        Disable(DisableParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-enable>
        Enable(EnableParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-getFrameTree>
        GetFrameTree(GetFrameTreeParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-getLayoutMetrics>
        GetLayoutMetrics(GetLayoutMetricsParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-getNavigationHistory>
        GetNavigationHistory(GetNavigationHistoryParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-getResourceTree>
        GetResourceTree(GetResourceTreeParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-handleJavaScriptDialog>
        HandleJavaScriptDialog(HandleJavaScriptDialogParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-navigate>
        Navigate(NavigateParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-navigateToHistoryEntry>
        NavigateToHistoryEntry(NavigateToHistoryEntryParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-reload>
        Reload(ReloadParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-removeScriptToEvaluateOnNewDocument>
        RemoveScriptToEvaluateOnNewDocument(RemoveScriptToEvaluateOnNewDocumentParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-screencastFrameAck>
        ScreencastFrameAck(ScreencastFrameAckParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-setDocumentContent>
        SetDocumentContent(SetDocumentContentParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-setFontFamilies>
        SetFontFamilies(SetFontFamiliesParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-setLifecycleEventsEnabled>
        SetLifecycleEventsEnabled(SetLifecycleEventsEnabledParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-startScreencast>
        StartScreencast(StartScreencastParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-stopLoading>
        StopLoading(StopLoadingParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-stopScreencast>
        StopScreencast(StopScreencastParams),
    }

    impl Command {
        pub(super) fn parse(
            name: &str,
            params: Option<&serde_json::Value>,
        ) -> Result<Self, CommandError> {
            match name {
                "addScriptToEvaluateOnNewDocument" => {
                    params_of(params).map(Self::AddScriptToEvaluateOnNewDocument)
                }
                "bringToFront" => params_of(params).map(Self::BringToFront),
                "captureScreenshot" => params_of(params).map(Self::CaptureScreenshot),
                "createIsolatedWorld" => params_of(params).map(Self::CreateIsolatedWorld),
                "disable" => params_of(params).map(Self::Disable),
                "enable" => params_of(params).map(Self::Enable),
                "getFrameTree" => params_of(params).map(Self::GetFrameTree),
                "getLayoutMetrics" => params_of(params).map(Self::GetLayoutMetrics),
                "getNavigationHistory" => params_of(params).map(Self::GetNavigationHistory),
                "getResourceTree" => params_of(params).map(Self::GetResourceTree),
                "handleJavaScriptDialog" => params_of(params).map(Self::HandleJavaScriptDialog),
                "navigate" => params_of(params).map(Self::Navigate),
                "navigateToHistoryEntry" => params_of(params).map(Self::NavigateToHistoryEntry),
                "reload" => params_of(params).map(Self::Reload),
                "removeScriptToEvaluateOnNewDocument" => {
                    params_of(params).map(Self::RemoveScriptToEvaluateOnNewDocument)
                }
                "screencastFrameAck" => params_of(params).map(Self::ScreencastFrameAck),
                "setDocumentContent" => params_of(params).map(Self::SetDocumentContent),
                "setFontFamilies" => params_of(params).map(Self::SetFontFamilies),
                "setLifecycleEventsEnabled" => {
                    params_of(params).map(Self::SetLifecycleEventsEnabled)
                }
                "startScreencast" => params_of(params).map(Self::StartScreencast),
                "stopLoading" => params_of(params).map(Self::StopLoading),
                "stopScreencast" => params_of(params).map(Self::StopScreencast),
                _ => Err(CommandError::MethodNotFound),
            }
        }
    }
}

pub mod runtime {
    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-RemoteObjectId>
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct RemoteObjectId(pub String);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-ScriptId>
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct ScriptId(pub String);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-UniqueDebuggerId>
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct UniqueDebuggerId(pub String);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-ExecutionContextId>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct ExecutionContextId(pub i64);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-RemoteObject>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct RemoteObject {
        pub r#type: RemoteObjectType,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub subtype: Option<RemoteObjectSubtype>,
        #[serde(rename = "className")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub class_name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[serde(deserialize_with = "crate::present")]
        pub value: Option<serde_json::Value>,
        #[serde(rename = "unserializableValue")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub unserializable_value: Option<UnserializableValue>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub description: Option<String>,
        #[serde(rename = "deepSerializedValue")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub deep_serialized_value: Option<DeepSerializedValue>,
        #[serde(rename = "objectId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub object_id: Option<RemoteObjectId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub preview: Option<ObjectPreview>,
        #[serde(rename = "customPreview")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub custom_preview: Option<CustomPreview>,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum RemoteObjectType {
        #[serde(rename = "object")]
        Object,
        #[serde(rename = "function")]
        Function,
        #[serde(rename = "undefined")]
        Undefined,
        #[serde(rename = "string")]
        String,
        #[serde(rename = "number")]
        Number,
        #[serde(rename = "boolean")]
        Boolean,
        #[serde(rename = "symbol")]
        Symbol,
        #[serde(rename = "bigint")]
        Bigint,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum RemoteObjectSubtype {
        #[serde(rename = "array")]
        Array,
        #[serde(rename = "null")]
        Null,
        #[serde(rename = "node")]
        Node,
        #[serde(rename = "regexp")]
        Regexp,
        #[serde(rename = "date")]
        Date,
        #[serde(rename = "map")]
        Map,
        #[serde(rename = "set")]
        Set,
        #[serde(rename = "weakmap")]
        Weakmap,
        #[serde(rename = "weakset")]
        Weakset,
        #[serde(rename = "iterator")]
        Iterator,
        #[serde(rename = "generator")]
        Generator,
        #[serde(rename = "error")]
        Error,
        #[serde(rename = "proxy")]
        Proxy,
        #[serde(rename = "promise")]
        Promise,
        #[serde(rename = "typedarray")]
        Typedarray,
        #[serde(rename = "arraybuffer")]
        Arraybuffer,
        #[serde(rename = "dataview")]
        Dataview,
        #[serde(rename = "webassemblymemory")]
        Webassemblymemory,
        #[serde(rename = "wasmvalue")]
        Wasmvalue,
        #[serde(rename = "deferredmodule")]
        Deferredmodule,
        #[serde(rename = "trustedtype")]
        Trustedtype,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-UnserializableValue>
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct UnserializableValue(pub String);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-DeepSerializedValue>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DeepSerializedValue {
        pub r#type: DeepSerializedValueType,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[serde(deserialize_with = "crate::present")]
        pub value: Option<serde_json::Value>,
        #[serde(rename = "objectId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub object_id: Option<String>,
        #[serde(rename = "weakLocalObjectReference")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub weak_local_object_reference: Option<i64>,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum DeepSerializedValueType {
        #[serde(rename = "undefined")]
        Undefined,
        #[serde(rename = "null")]
        Null,
        #[serde(rename = "string")]
        String,
        #[serde(rename = "number")]
        Number,
        #[serde(rename = "boolean")]
        Boolean,
        #[serde(rename = "bigint")]
        Bigint,
        #[serde(rename = "regexp")]
        Regexp,
        #[serde(rename = "date")]
        Date,
        #[serde(rename = "symbol")]
        Symbol,
        #[serde(rename = "array")]
        Array,
        #[serde(rename = "object")]
        Object,
        #[serde(rename = "function")]
        Function,
        #[serde(rename = "map")]
        Map,
        #[serde(rename = "set")]
        Set,
        #[serde(rename = "weakmap")]
        Weakmap,
        #[serde(rename = "weakset")]
        Weakset,
        #[serde(rename = "error")]
        Error,
        #[serde(rename = "proxy")]
        Proxy,
        #[serde(rename = "promise")]
        Promise,
        #[serde(rename = "typedarray")]
        Typedarray,
        #[serde(rename = "arraybuffer")]
        Arraybuffer,
        #[serde(rename = "node")]
        Node,
        #[serde(rename = "window")]
        Window,
        #[serde(rename = "generator")]
        Generator,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-ObjectPreview>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ObjectPreview {
        pub r#type: ObjectPreviewType,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub subtype: Option<ObjectPreviewSubtype>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub description: Option<String>,
        pub overflow: bool,
        pub properties: Vec<PropertyPreview>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub entries: Option<Vec<EntryPreview>>,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ObjectPreviewType {
        #[serde(rename = "object")]
        Object,
        #[serde(rename = "function")]
        Function,
        #[serde(rename = "undefined")]
        Undefined,
        #[serde(rename = "string")]
        String,
        #[serde(rename = "number")]
        Number,
        #[serde(rename = "boolean")]
        Boolean,
        #[serde(rename = "symbol")]
        Symbol,
        #[serde(rename = "bigint")]
        Bigint,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ObjectPreviewSubtype {
        #[serde(rename = "array")]
        Array,
        #[serde(rename = "null")]
        Null,
        #[serde(rename = "node")]
        Node,
        #[serde(rename = "regexp")]
        Regexp,
        #[serde(rename = "date")]
        Date,
        #[serde(rename = "map")]
        Map,
        #[serde(rename = "set")]
        Set,
        #[serde(rename = "weakmap")]
        Weakmap,
        #[serde(rename = "weakset")]
        Weakset,
        #[serde(rename = "iterator")]
        Iterator,
        #[serde(rename = "generator")]
        Generator,
        #[serde(rename = "error")]
        Error,
        #[serde(rename = "proxy")]
        Proxy,
        #[serde(rename = "promise")]
        Promise,
        #[serde(rename = "typedarray")]
        Typedarray,
        #[serde(rename = "arraybuffer")]
        Arraybuffer,
        #[serde(rename = "dataview")]
        Dataview,
        #[serde(rename = "webassemblymemory")]
        Webassemblymemory,
        #[serde(rename = "wasmvalue")]
        Wasmvalue,
        #[serde(rename = "deferredmodule")]
        Deferredmodule,
        #[serde(rename = "trustedtype")]
        Trustedtype,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-PropertyPreview>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct PropertyPreview {
        pub name: String,
        pub r#type: PropertyPreviewType,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub value: Option<String>,
        #[serde(rename = "valuePreview")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub value_preview: Option<ObjectPreview>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub subtype: Option<PropertyPreviewSubtype>,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum PropertyPreviewType {
        #[serde(rename = "object")]
        Object,
        #[serde(rename = "function")]
        Function,
        #[serde(rename = "undefined")]
        Undefined,
        #[serde(rename = "string")]
        String,
        #[serde(rename = "number")]
        Number,
        #[serde(rename = "boolean")]
        Boolean,
        #[serde(rename = "symbol")]
        Symbol,
        #[serde(rename = "accessor")]
        Accessor,
        #[serde(rename = "bigint")]
        Bigint,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum PropertyPreviewSubtype {
        #[serde(rename = "array")]
        Array,
        #[serde(rename = "null")]
        Null,
        #[serde(rename = "node")]
        Node,
        #[serde(rename = "regexp")]
        Regexp,
        #[serde(rename = "date")]
        Date,
        #[serde(rename = "map")]
        Map,
        #[serde(rename = "set")]
        Set,
        #[serde(rename = "weakmap")]
        Weakmap,
        #[serde(rename = "weakset")]
        Weakset,
        #[serde(rename = "iterator")]
        Iterator,
        #[serde(rename = "generator")]
        Generator,
        #[serde(rename = "error")]
        Error,
        #[serde(rename = "proxy")]
        Proxy,
        #[serde(rename = "promise")]
        Promise,
        #[serde(rename = "typedarray")]
        Typedarray,
        #[serde(rename = "arraybuffer")]
        Arraybuffer,
        #[serde(rename = "dataview")]
        Dataview,
        #[serde(rename = "webassemblymemory")]
        Webassemblymemory,
        #[serde(rename = "wasmvalue")]
        Wasmvalue,
        #[serde(rename = "deferredmodule")]
        Deferredmodule,
        #[serde(rename = "trustedtype")]
        Trustedtype,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-EntryPreview>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EntryPreview {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub key: Option<ObjectPreview>,
        pub value: ObjectPreview,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-CustomPreview>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CustomPreview {
        pub header: String,
        #[serde(rename = "bodyGetterId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub body_getter_id: Option<RemoteObjectId>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-addBinding>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct AddBindingParams {
        pub name: String,
        #[serde(rename = "executionContextId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub execution_context_id: Option<ExecutionContextId>,
        #[serde(rename = "executionContextName")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub execution_context_name: Option<String>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-addBinding>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct AddBindingResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-callFunctionOn>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CallFunctionOnParams {
        #[serde(rename = "functionDeclaration")]
        pub function_declaration: String,
        #[serde(rename = "objectId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub object_id: Option<RemoteObjectId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub arguments: Option<Vec<CallArgument>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub silent: Option<bool>,
        #[serde(rename = "returnByValue")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub return_by_value: Option<bool>,
        #[serde(rename = "generatePreview")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub generate_preview: Option<bool>,
        #[serde(rename = "userGesture")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub user_gesture: Option<bool>,
        #[serde(rename = "awaitPromise")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub await_promise: Option<bool>,
        #[serde(rename = "executionContextId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub execution_context_id: Option<ExecutionContextId>,
        #[serde(rename = "objectGroup")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub object_group: Option<String>,
        #[serde(rename = "throwOnSideEffect")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub throw_on_side_effect: Option<bool>,
        #[serde(rename = "uniqueContextId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub unique_context_id: Option<String>,
        #[serde(rename = "serializationOptions")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub serialization_options: Option<SerializationOptions>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-CallArgument>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CallArgument {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[serde(deserialize_with = "crate::present")]
        pub value: Option<serde_json::Value>,
        #[serde(rename = "unserializableValue")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub unserializable_value: Option<UnserializableValue>,
        #[serde(rename = "objectId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub object_id: Option<RemoteObjectId>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-SerializationOptions>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SerializationOptions {
        pub serialization: SerializationOptionsSerialization,
        #[serde(rename = "maxDepth")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub max_depth: Option<i64>,
        #[serde(rename = "additionalParameters")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub additional_parameters: Option<serde_json::Map<String, serde_json::Value>>,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum SerializationOptionsSerialization {
        #[serde(rename = "deep")]
        Deep,
        #[serde(rename = "json")]
        Json,
        #[serde(rename = "idOnly")]
        IdOnly,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-callFunctionOn>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CallFunctionOnResult {
        pub result: RemoteObject,
        #[serde(rename = "exceptionDetails")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub exception_details: Option<ExceptionDetails>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-ExceptionDetails>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ExceptionDetails {
        #[serde(rename = "exceptionId")]
        pub exception_id: i64,
        pub text: String,
        #[serde(rename = "lineNumber")]
        pub line_number: i64,
        #[serde(rename = "columnNumber")]
        pub column_number: i64,
        #[serde(rename = "scriptId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub script_id: Option<ScriptId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub url: Option<String>,
        #[serde(rename = "stackTrace")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub stack_trace: Option<StackTrace>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub exception: Option<RemoteObject>,
        #[serde(rename = "executionContextId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub execution_context_id: Option<ExecutionContextId>,
        #[serde(rename = "exceptionMetaData")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub exception_meta_data: Option<serde_json::Map<String, serde_json::Value>>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-StackTrace>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct StackTrace {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub description: Option<String>,
        #[serde(rename = "callFrames")]
        pub call_frames: Vec<CallFrame>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub parent: Option<Box<StackTrace>>,
        #[serde(rename = "parentId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub parent_id: Option<StackTraceId>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-CallFrame>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CallFrame {
        #[serde(rename = "functionName")]
        pub function_name: String,
        #[serde(rename = "scriptId")]
        pub script_id: ScriptId,
        pub url: String,
        #[serde(rename = "lineNumber")]
        pub line_number: i64,
        #[serde(rename = "columnNumber")]
        pub column_number: i64,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-StackTraceId>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct StackTraceId {
        pub id: String,
        #[serde(rename = "debuggerId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub debugger_id: Option<UniqueDebuggerId>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-compileScript>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CompileScriptParams {
        pub expression: String,
        #[serde(rename = "sourceURL")]
        pub source_url: String,
        #[serde(rename = "persistScript")]
        pub persist_script: bool,
        #[serde(rename = "executionContextId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub execution_context_id: Option<ExecutionContextId>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-compileScript>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CompileScriptResult {
        #[serde(rename = "scriptId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub script_id: Option<ScriptId>,
        #[serde(rename = "exceptionDetails")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub exception_details: Option<ExceptionDetails>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-disable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisableParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-disable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisableResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-enable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EnableParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-enable>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EnableResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-evaluate>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EvaluateParams {
        pub expression: String,
        #[serde(rename = "objectGroup")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub object_group: Option<String>,
        #[serde(rename = "includeCommandLineAPI")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub include_command_line_api: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub silent: Option<bool>,
        #[serde(rename = "contextId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub context_id: Option<ExecutionContextId>,
        #[serde(rename = "returnByValue")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub return_by_value: Option<bool>,
        #[serde(rename = "generatePreview")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub generate_preview: Option<bool>,
        #[serde(rename = "userGesture")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub user_gesture: Option<bool>,
        #[serde(rename = "awaitPromise")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub await_promise: Option<bool>,
        #[serde(rename = "throwOnSideEffect")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub throw_on_side_effect: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub timeout: Option<TimeDelta>,
        #[serde(rename = "disableBreaks")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub disable_breaks: Option<bool>,
        #[serde(rename = "replMode")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub repl_mode: Option<bool>,
        #[serde(rename = "allowUnsafeEvalBlockedByCSP")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub allow_unsafe_eval_blocked_by_csp: Option<bool>,
        #[serde(rename = "uniqueContextId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub unique_context_id: Option<String>,
        #[serde(rename = "serializationOptions")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub serialization_options: Option<SerializationOptions>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-TimeDelta>
    #[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct TimeDelta(pub f64);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-evaluate>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EvaluateResult {
        pub result: RemoteObject,
        #[serde(rename = "exceptionDetails")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub exception_details: Option<ExceptionDetails>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-getProperties>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetPropertiesParams {
        #[serde(rename = "objectId")]
        pub object_id: RemoteObjectId,
        #[serde(rename = "ownProperties")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub own_properties: Option<bool>,
        #[serde(rename = "accessorPropertiesOnly")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub accessor_properties_only: Option<bool>,
        #[serde(rename = "generatePreview")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub generate_preview: Option<bool>,
        #[serde(rename = "nonIndexedPropertiesOnly")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub non_indexed_properties_only: Option<bool>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-getProperties>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetPropertiesResult {
        pub result: Vec<PropertyDescriptor>,
        #[serde(rename = "internalProperties")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub internal_properties: Option<Vec<InternalPropertyDescriptor>>,
        #[serde(rename = "privateProperties")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub private_properties: Option<Vec<PrivatePropertyDescriptor>>,
        #[serde(rename = "exceptionDetails")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub exception_details: Option<ExceptionDetails>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-PropertyDescriptor>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct PropertyDescriptor {
        pub name: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub value: Option<RemoteObject>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub writable: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub get: Option<RemoteObject>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub set: Option<RemoteObject>,
        pub configurable: bool,
        pub enumerable: bool,
        #[serde(rename = "wasThrown")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub was_thrown: Option<bool>,
        #[serde(rename = "isOwn")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub is_own: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub symbol: Option<RemoteObject>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-InternalPropertyDescriptor>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct InternalPropertyDescriptor {
        pub name: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub value: Option<RemoteObject>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-PrivatePropertyDescriptor>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct PrivatePropertyDescriptor {
        pub name: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub value: Option<RemoteObject>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub get: Option<RemoteObject>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub set: Option<RemoteObject>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-releaseObject>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ReleaseObjectParams {
        #[serde(rename = "objectId")]
        pub object_id: RemoteObjectId,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-releaseObject>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ReleaseObjectResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-releaseObjectGroup>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ReleaseObjectGroupParams {
        #[serde(rename = "objectGroup")]
        pub object_group: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-releaseObjectGroup>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ReleaseObjectGroupResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-runIfWaitingForDebugger>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct RunIfWaitingForDebuggerParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-runIfWaitingForDebugger>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct RunIfWaitingForDebuggerResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-runScript>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct RunScriptParams {
        #[serde(rename = "scriptId")]
        pub script_id: ScriptId,
        #[serde(rename = "executionContextId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub execution_context_id: Option<ExecutionContextId>,
        #[serde(rename = "objectGroup")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub object_group: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub silent: Option<bool>,
        #[serde(rename = "includeCommandLineAPI")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub include_command_line_api: Option<bool>,
        #[serde(rename = "returnByValue")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub return_by_value: Option<bool>,
        #[serde(rename = "generatePreview")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub generate_preview: Option<bool>,
        #[serde(rename = "awaitPromise")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub await_promise: Option<bool>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-runScript>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct RunScriptResult {
        pub result: RemoteObject,
        #[serde(rename = "exceptionDetails")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub exception_details: Option<ExceptionDetails>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#event-bindingCalled>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct BindingCalledEvent {
        pub name: String,
        pub payload: String,
        #[serde(rename = "executionContextId")]
        pub execution_context_id: ExecutionContextId,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#event-consoleAPICalled>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ConsoleApiCalledEvent {
        pub r#type: ConsoleApiCalledType,
        pub args: Vec<RemoteObject>,
        #[serde(rename = "executionContextId")]
        pub execution_context_id: ExecutionContextId,
        pub timestamp: Timestamp,
        #[serde(rename = "stackTrace")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub stack_trace: Option<StackTrace>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub context: Option<String>,
    }

    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum ConsoleApiCalledType {
        #[serde(rename = "log")]
        Log,
        #[serde(rename = "debug")]
        Debug,
        #[serde(rename = "info")]
        Info,
        #[serde(rename = "error")]
        Error,
        #[serde(rename = "warning")]
        Warning,
        #[serde(rename = "dir")]
        Dir,
        #[serde(rename = "dirxml")]
        Dirxml,
        #[serde(rename = "table")]
        Table,
        #[serde(rename = "trace")]
        Trace,
        #[serde(rename = "clear")]
        Clear,
        #[serde(rename = "startGroup")]
        StartGroup,
        #[serde(rename = "startGroupCollapsed")]
        StartGroupCollapsed,
        #[serde(rename = "endGroup")]
        EndGroup,
        #[serde(rename = "assert")]
        Assert,
        #[serde(rename = "profile")]
        Profile,
        #[serde(rename = "profileEnd")]
        ProfileEnd,
        #[serde(rename = "count")]
        Count,
        #[serde(rename = "timeEnd")]
        TimeEnd,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-Timestamp>
    #[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct Timestamp(pub f64);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#event-exceptionThrown>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ExceptionThrownEvent {
        pub timestamp: Timestamp,
        #[serde(rename = "exceptionDetails")]
        pub exception_details: ExceptionDetails,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#event-executionContextCreated>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ExecutionContextCreatedEvent {
        pub context: ExecutionContextDescription,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-ExecutionContextDescription>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ExecutionContextDescription {
        pub id: ExecutionContextId,
        pub origin: String,
        pub name: String,
        #[serde(rename = "uniqueId")]
        pub unique_id: String,
        #[serde(rename = "auxData")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub aux_data: Option<serde_json::Map<String, serde_json::Value>>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#event-executionContextDestroyed>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ExecutionContextDestroyedEvent {
        #[serde(rename = "executionContextId")]
        pub execution_context_id: ExecutionContextId,
        #[serde(rename = "executionContextUniqueId")]
        pub execution_context_unique_id: String,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#event-executionContextsCleared>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ExecutionContextsClearedEvent {}

    use super::{CommandError, params_of};

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-addBinding>
        AddBinding(AddBindingParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-callFunctionOn>
        CallFunctionOn(CallFunctionOnParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-compileScript>
        CompileScript(CompileScriptParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-disable>
        Disable(DisableParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-enable>
        Enable(EnableParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-evaluate>
        Evaluate(EvaluateParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-getProperties>
        GetProperties(GetPropertiesParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-releaseObject>
        ReleaseObject(ReleaseObjectParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-releaseObjectGroup>
        ReleaseObjectGroup(ReleaseObjectGroupParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-runIfWaitingForDebugger>
        RunIfWaitingForDebugger(RunIfWaitingForDebuggerParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-runScript>
        RunScript(RunScriptParams),
    }

    impl Command {
        pub(super) fn parse(
            name: &str,
            params: Option<&serde_json::Value>,
        ) -> Result<Self, CommandError> {
            match name {
                "addBinding" => params_of(params).map(Self::AddBinding),
                "callFunctionOn" => params_of(params).map(Self::CallFunctionOn),
                "compileScript" => params_of(params).map(Self::CompileScript),
                "disable" => params_of(params).map(Self::Disable),
                "enable" => params_of(params).map(Self::Enable),
                "evaluate" => params_of(params).map(Self::Evaluate),
                "getProperties" => params_of(params).map(Self::GetProperties),
                "releaseObject" => params_of(params).map(Self::ReleaseObject),
                "releaseObjectGroup" => params_of(params).map(Self::ReleaseObjectGroup),
                "runIfWaitingForDebugger" => params_of(params).map(Self::RunIfWaitingForDebugger),
                "runScript" => params_of(params).map(Self::RunScript),
                _ => Err(CommandError::MethodNotFound),
            }
        }
    }
}

pub mod security {
    /// <https://chromedevtools.github.io/devtools-protocol/tot/Security/#type-MixedContentType>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum MixedContentType {
        #[serde(rename = "blockable")]
        Blockable,
        #[serde(rename = "optionally-blockable")]
        OptionallyBlockable,
        #[serde(rename = "none")]
        None,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Security/#type-SecurityState>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum SecurityState {
        #[serde(rename = "unknown")]
        Unknown,
        #[serde(rename = "neutral")]
        Neutral,
        #[serde(rename = "insecure")]
        Insecure,
        #[serde(rename = "secure")]
        Secure,
        #[serde(rename = "info")]
        Info,
        #[serde(rename = "insecure-broken")]
        InsecureBroken,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Security/#type-CertificateId>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct CertificateId(pub i64);
}

pub mod storage {
    /// <https://chromedevtools.github.io/devtools-protocol/tot/Storage/#method-clearCookies>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ClearCookiesParams {
        #[serde(rename = "browserContextId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub browser_context_id: Option<super::browser::BrowserContextId>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Storage/#method-clearCookies>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct ClearCookiesResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Storage/#method-getCookies>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetCookiesParams {
        #[serde(rename = "browserContextId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub browser_context_id: Option<super::browser::BrowserContextId>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Storage/#method-getCookies>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetCookiesResult {
        pub cookies: Vec<super::network::Cookie>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Storage/#method-getStorageKey>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetStorageKeyParams {
        #[serde(rename = "frameId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub frame_id: Option<super::page::FrameId>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Storage/#method-getStorageKey>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetStorageKeyResult {
        #[serde(rename = "storageKey")]
        pub storage_key: SerializedStorageKey,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Storage/#type-SerializedStorageKey>
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct SerializedStorageKey(pub String);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Storage/#method-setCookies>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetCookiesParams {
        pub cookies: Vec<super::network::CookieParam>,
        #[serde(rename = "browserContextId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub browser_context_id: Option<super::browser::BrowserContextId>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Storage/#method-setCookies>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetCookiesResult {}

    use super::{CommandError, params_of};

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Storage/#method-clearCookies>
        ClearCookies(ClearCookiesParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Storage/#method-getCookies>
        GetCookies(GetCookiesParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Storage/#method-getStorageKey>
        GetStorageKey(GetStorageKeyParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Storage/#method-setCookies>
        SetCookies(SetCookiesParams),
    }

    impl Command {
        pub(super) fn parse(
            name: &str,
            params: Option<&serde_json::Value>,
        ) -> Result<Self, CommandError> {
            match name {
                "clearCookies" => params_of(params).map(Self::ClearCookies),
                "getCookies" => params_of(params).map(Self::GetCookies),
                "getStorageKey" => params_of(params).map(Self::GetStorageKey),
                "setCookies" => params_of(params).map(Self::SetCookies),
                _ => Err(CommandError::MethodNotFound),
            }
        }
    }
}

pub mod target {
    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-attachToBrowserTarget>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct AttachToBrowserTargetParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-attachToBrowserTarget>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct AttachToBrowserTargetResult {
        #[serde(rename = "sessionId")]
        pub session_id: SessionId,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#type-SessionID>
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct SessionId(pub String);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-attachToTarget>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct AttachToTargetParams {
        #[serde(rename = "targetId")]
        pub target_id: TargetId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub flatten: Option<bool>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#type-TargetID>
    #[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    #[serde(transparent)]
    pub struct TargetId(pub String);

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-attachToTarget>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct AttachToTargetResult {
        #[serde(rename = "sessionId")]
        pub session_id: SessionId,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-closeTarget>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CloseTargetParams {
        #[serde(rename = "targetId")]
        pub target_id: TargetId,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-closeTarget>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CloseTargetResult {
        pub success: bool,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-createBrowserContext>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CreateBrowserContextParams {
        #[serde(rename = "disposeOnDetach")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub dispose_on_detach: Option<bool>,
        #[serde(rename = "proxyServer")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub proxy_server: Option<String>,
        #[serde(rename = "proxyBypassList")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub proxy_bypass_list: Option<String>,
        #[serde(rename = "originsWithUniversalNetworkAccess")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub origins_with_universal_network_access: Option<Vec<String>>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-createBrowserContext>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CreateBrowserContextResult {
        #[serde(rename = "browserContextId")]
        pub browser_context_id: super::browser::BrowserContextId,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-createTarget>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CreateTargetParams {
        pub url: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub left: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub top: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub width: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub height: Option<i64>,
        #[serde(rename = "windowState")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub window_state: Option<WindowState>,
        #[serde(rename = "browserContextId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub browser_context_id: Option<super::browser::BrowserContextId>,
        #[serde(rename = "enableBeginFrameControl")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub enable_begin_frame_control: Option<bool>,
        #[serde(rename = "newWindow")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub new_window: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub background: Option<bool>,
        #[serde(rename = "forTab")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub for_tab: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub hidden: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub focus: Option<bool>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#type-WindowState>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum WindowState {
        #[serde(rename = "normal")]
        Normal,
        #[serde(rename = "minimized")]
        Minimized,
        #[serde(rename = "maximized")]
        Maximized,
        #[serde(rename = "fullscreen")]
        Fullscreen,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-createTarget>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct CreateTargetResult {
        #[serde(rename = "targetId")]
        pub target_id: TargetId,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-detachFromTarget>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DetachFromTargetParams {
        #[serde(rename = "sessionId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub session_id: Option<SessionId>,
        #[serde(rename = "targetId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub target_id: Option<TargetId>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-detachFromTarget>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DetachFromTargetResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-disposeBrowserContext>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisposeBrowserContextParams {
        #[serde(rename = "browserContextId")]
        pub browser_context_id: super::browser::BrowserContextId,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-disposeBrowserContext>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DisposeBrowserContextResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-getBrowserContexts>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetBrowserContextsParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-getBrowserContexts>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetBrowserContextsResult {
        #[serde(rename = "browserContextIds")]
        pub browser_context_ids: Vec<super::browser::BrowserContextId>,
        #[serde(rename = "defaultBrowserContextId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub default_browser_context_id: Option<super::browser::BrowserContextId>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-getTargetInfo>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetTargetInfoParams {
        #[serde(rename = "targetId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub target_id: Option<TargetId>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-getTargetInfo>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetTargetInfoResult {
        #[serde(rename = "targetInfo")]
        pub target_info: TargetInfo,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#type-TargetInfo>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct TargetInfo {
        #[serde(rename = "targetId")]
        pub target_id: TargetId,
        pub r#type: String,
        pub title: String,
        pub url: String,
        pub attached: bool,
        #[serde(rename = "parentId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub parent_id: Option<TargetId>,
        #[serde(rename = "openerId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub opener_id: Option<TargetId>,
        #[serde(rename = "canAccessOpener")]
        pub can_access_opener: bool,
        #[serde(rename = "openerFrameId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub opener_frame_id: Option<super::page::FrameId>,
        #[serde(rename = "parentFrameId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub parent_frame_id: Option<super::page::FrameId>,
        #[serde(rename = "browserContextId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub browser_context_id: Option<super::browser::BrowserContextId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub subtype: Option<String>,
        #[serde(rename = "embedderData")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub embedder_data: Option<serde_json::Map<String, serde_json::Value>>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-getTargets>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetTargetsParams {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub filter: Option<TargetFilter>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#type-TargetFilter>
    pub type TargetFilter = Vec<FilterEntry>;

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#type-FilterEntry>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct FilterEntry {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub exclude: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub r#type: Option<String>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-getTargets>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct GetTargetsResult {
        #[serde(rename = "targetInfos")]
        pub target_infos: Vec<TargetInfo>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-setAutoAttach>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetAutoAttachParams {
        #[serde(rename = "autoAttach")]
        pub auto_attach: bool,
        #[serde(rename = "waitForDebuggerOnStart")]
        pub wait_for_debugger_on_start: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub flatten: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub filter: Option<TargetFilter>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-setAutoAttach>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetAutoAttachResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-setDiscoverTargets>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetDiscoverTargetsParams {
        pub discover: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub filter: Option<TargetFilter>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-setDiscoverTargets>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct SetDiscoverTargetsResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#event-attachedToTarget>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct AttachedToTargetEvent {
        #[serde(rename = "sessionId")]
        pub session_id: SessionId,
        #[serde(rename = "targetInfo")]
        pub target_info: TargetInfo,
        #[serde(rename = "waitingForDebugger")]
        pub waiting_for_debugger: bool,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#event-detachedFromTarget>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DetachedFromTargetEvent {
        #[serde(rename = "sessionId")]
        pub session_id: SessionId,
        #[serde(rename = "targetId")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub target_id: Option<TargetId>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#event-targetCrashed>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct TargetCrashedEvent {
        #[serde(rename = "targetId")]
        pub target_id: TargetId,
        pub status: String,
        #[serde(rename = "errorCode")]
        pub error_code: i64,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#event-targetCreated>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct TargetCreatedEvent {
        #[serde(rename = "targetInfo")]
        pub target_info: TargetInfo,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#event-targetDestroyed>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct TargetDestroyedEvent {
        #[serde(rename = "targetId")]
        pub target_id: TargetId,
    }

    use super::{CommandError, params_of};

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-attachToBrowserTarget>
        AttachToBrowserTarget(AttachToBrowserTargetParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-attachToTarget>
        AttachToTarget(AttachToTargetParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-closeTarget>
        CloseTarget(CloseTargetParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-createBrowserContext>
        CreateBrowserContext(CreateBrowserContextParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-createTarget>
        CreateTarget(CreateTargetParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-detachFromTarget>
        DetachFromTarget(DetachFromTargetParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-disposeBrowserContext>
        DisposeBrowserContext(DisposeBrowserContextParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-getBrowserContexts>
        GetBrowserContexts(GetBrowserContextsParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-getTargetInfo>
        GetTargetInfo(GetTargetInfoParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-getTargets>
        GetTargets(GetTargetsParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-setAutoAttach>
        SetAutoAttach(SetAutoAttachParams),
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Target/#method-setDiscoverTargets>
        SetDiscoverTargets(SetDiscoverTargetsParams),
    }

    impl Command {
        pub(super) fn parse(
            name: &str,
            params: Option<&serde_json::Value>,
        ) -> Result<Self, CommandError> {
            match name {
                "attachToBrowserTarget" => params_of(params).map(Self::AttachToBrowserTarget),
                "attachToTarget" => params_of(params).map(Self::AttachToTarget),
                "closeTarget" => params_of(params).map(Self::CloseTarget),
                "createBrowserContext" => params_of(params).map(Self::CreateBrowserContext),
                "createTarget" => params_of(params).map(Self::CreateTarget),
                "detachFromTarget" => params_of(params).map(Self::DetachFromTarget),
                "disposeBrowserContext" => params_of(params).map(Self::DisposeBrowserContext),
                "getBrowserContexts" => params_of(params).map(Self::GetBrowserContexts),
                "getTargetInfo" => params_of(params).map(Self::GetTargetInfo),
                "getTargets" => params_of(params).map(Self::GetTargets),
                "setAutoAttach" => params_of(params).map(Self::SetAutoAttach),
                "setDiscoverTargets" => params_of(params).map(Self::SetDiscoverTargets),
                _ => Err(CommandError::MethodNotFound),
            }
        }
    }
}

pub mod tracing {
    /// <https://chromedevtools.github.io/devtools-protocol/tot/Tracing/#method-end>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EndParams {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Tracing/#method-end>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct EndResult {}

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Tracing/#event-dataCollected>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct DataCollectedEvent {
        pub value: Vec<serde_json::Map<String, serde_json::Value>>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Tracing/#event-tracingComplete>
    #[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    pub struct TracingCompleteEvent {
        #[serde(rename = "dataLossOccurred")]
        pub data_loss_occurred: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub stream: Option<super::io::StreamHandle>,
        #[serde(rename = "traceFormat")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub trace_format: Option<StreamFormat>,
        #[serde(rename = "streamCompression")]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub stream_compression: Option<StreamCompression>,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Tracing/#type-StreamFormat>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum StreamFormat {
        #[serde(rename = "json")]
        Json,
        #[serde(rename = "proto")]
        Proto,
    }

    /// <https://chromedevtools.github.io/devtools-protocol/tot/Tracing/#type-StreamCompression>
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
    pub enum StreamCompression {
        #[serde(rename = "none")]
        None,
        #[serde(rename = "gzip")]
        Gzip,
    }

    use super::{CommandError, params_of};

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
        /// <https://chromedevtools.github.io/devtools-protocol/tot/Tracing/#method-end>
        End(EndParams),
    }

    impl Command {
        pub(super) fn parse(
            name: &str,
            params: Option<&serde_json::Value>,
        ) -> Result<Self, CommandError> {
            match name {
                "end" => params_of(params).map(Self::End),
                _ => Err(CommandError::MethodNotFound),
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Accessibility(accessibility::Command),
    Browser(browser::Command),
    Css(css::Command),
    Dom(dom::Command),
    Emulation(emulation::Command),
    Extensions(extensions::Command),
    Fetch(fetch::Command),
    Input(input::Command),
    Inspector(inspector::Command),
    Log(log::Command),
    Network(network::Command),
    Overlay(overlay::Command),
    Page(page::Command),
    Runtime(runtime::Command),
    Storage(storage::Command),
    Target(target::Command),
    Tracing(tracing::Command),
}

impl Command {
    pub fn parse(method: &str, params: Option<&serde_json::Value>) -> Result<Self, CommandError> {
        match method.split_once('.') {
            Some(("Accessibility", name)) => {
                accessibility::Command::parse(name, params).map(Self::Accessibility)
            }
            Some(("Browser", name)) => browser::Command::parse(name, params).map(Self::Browser),
            Some(("CSS", name)) => css::Command::parse(name, params).map(Self::Css),
            Some(("DOM", name)) => dom::Command::parse(name, params).map(Self::Dom),
            Some(("Emulation", name)) => {
                emulation::Command::parse(name, params).map(Self::Emulation)
            }
            Some(("Extensions", name)) => {
                extensions::Command::parse(name, params).map(Self::Extensions)
            }
            Some(("Fetch", name)) => fetch::Command::parse(name, params).map(Self::Fetch),
            Some(("Input", name)) => input::Command::parse(name, params).map(Self::Input),
            Some(("Inspector", name)) => {
                inspector::Command::parse(name, params).map(Self::Inspector)
            }
            Some(("Log", name)) => log::Command::parse(name, params).map(Self::Log),
            Some(("Network", name)) => network::Command::parse(name, params).map(Self::Network),
            Some(("Overlay", name)) => overlay::Command::parse(name, params).map(Self::Overlay),
            Some(("Page", name)) => page::Command::parse(name, params).map(Self::Page),
            Some(("Runtime", name)) => runtime::Command::parse(name, params).map(Self::Runtime),
            Some(("Storage", name)) => storage::Command::parse(name, params).map(Self::Storage),
            Some(("Target", name)) => target::Command::parse(name, params).map(Self::Target),
            Some(("Tracing", name)) => tracing::Command::parse(name, params).map(Self::Tracing),
            _ => Err(CommandError::MethodNotFound),
        }
    }
}

impl Method for accessibility::DisableParams {
    const NAME: &'static str = "Accessibility.disable";
    type Result = accessibility::DisableResult;
}

impl Method for accessibility::EnableParams {
    const NAME: &'static str = "Accessibility.enable";
    type Result = accessibility::EnableResult;
}

impl Method for accessibility::GetFullAxTreeParams {
    const NAME: &'static str = "Accessibility.getFullAXTree";
    type Result = accessibility::GetFullAxTreeResult;
}

impl Method for browser::CloseParams {
    const NAME: &'static str = "Browser.close";
    type Result = browser::CloseResult;
}

impl Method for browser::GetVersionParams {
    const NAME: &'static str = "Browser.getVersion";
    type Result = browser::GetVersionResult;
}

impl Method for browser::SetDownloadBehaviorParams {
    const NAME: &'static str = "Browser.setDownloadBehavior";
    type Result = browser::SetDownloadBehaviorResult;
}

impl Method for css::DisableParams {
    const NAME: &'static str = "CSS.disable";
    type Result = css::DisableResult;
}

impl Method for css::EnableParams {
    const NAME: &'static str = "CSS.enable";
    type Result = css::EnableResult;
}

impl Method for css::GetComputedStyleForNodeParams {
    const NAME: &'static str = "CSS.getComputedStyleForNode";
    type Result = css::GetComputedStyleForNodeResult;
}

impl Method for dom::DescribeNodeParams {
    const NAME: &'static str = "DOM.describeNode";
    type Result = dom::DescribeNodeResult;
}

impl Method for dom::DisableParams {
    const NAME: &'static str = "DOM.disable";
    type Result = dom::DisableResult;
}

impl Method for dom::EnableParams {
    const NAME: &'static str = "DOM.enable";
    type Result = dom::EnableResult;
}

impl Method for dom::FocusParams {
    const NAME: &'static str = "DOM.focus";
    type Result = dom::FocusResult;
}

impl Method for dom::GetAttributesParams {
    const NAME: &'static str = "DOM.getAttributes";
    type Result = dom::GetAttributesResult;
}

impl Method for dom::GetBoxModelParams {
    const NAME: &'static str = "DOM.getBoxModel";
    type Result = dom::GetBoxModelResult;
}

impl Method for dom::GetContentQuadsParams {
    const NAME: &'static str = "DOM.getContentQuads";
    type Result = dom::GetContentQuadsResult;
}

impl Method for dom::GetDocumentParams {
    const NAME: &'static str = "DOM.getDocument";
    type Result = dom::GetDocumentResult;
}

impl Method for dom::GetNodeForLocationParams {
    const NAME: &'static str = "DOM.getNodeForLocation";
    type Result = dom::GetNodeForLocationResult;
}

impl Method for dom::GetOuterHtmlParams {
    const NAME: &'static str = "DOM.getOuterHTML";
    type Result = dom::GetOuterHtmlResult;
}

impl Method for dom::QuerySelectorParams {
    const NAME: &'static str = "DOM.querySelector";
    type Result = dom::QuerySelectorResult;
}

impl Method for dom::QuerySelectorAllParams {
    const NAME: &'static str = "DOM.querySelectorAll";
    type Result = dom::QuerySelectorAllResult;
}

impl Method for dom::RemoveAttributeParams {
    const NAME: &'static str = "DOM.removeAttribute";
    type Result = dom::RemoveAttributeResult;
}

impl Method for dom::RemoveNodeParams {
    const NAME: &'static str = "DOM.removeNode";
    type Result = dom::RemoveNodeResult;
}

impl Method for dom::RequestChildNodesParams {
    const NAME: &'static str = "DOM.requestChildNodes";
    type Result = dom::RequestChildNodesResult;
}

impl Method for dom::ResolveNodeParams {
    const NAME: &'static str = "DOM.resolveNode";
    type Result = dom::ResolveNodeResult;
}

impl Method for dom::ScrollIntoViewIfNeededParams {
    const NAME: &'static str = "DOM.scrollIntoViewIfNeeded";
    type Result = dom::ScrollIntoViewIfNeededResult;
}

impl Method for dom::SetAttributeValueParams {
    const NAME: &'static str = "DOM.setAttributeValue";
    type Result = dom::SetAttributeValueResult;
}

impl Method for dom::SetFileInputFilesParams {
    const NAME: &'static str = "DOM.setFileInputFiles";
    type Result = dom::SetFileInputFilesResult;
}

impl Method for emulation::ClearDeviceMetricsOverrideParams {
    const NAME: &'static str = "Emulation.clearDeviceMetricsOverride";
    type Result = emulation::ClearDeviceMetricsOverrideResult;
}

impl Method for emulation::ClearGeolocationOverrideParams {
    const NAME: &'static str = "Emulation.clearGeolocationOverride";
    type Result = emulation::ClearGeolocationOverrideResult;
}

impl Method for emulation::SetDefaultBackgroundColorOverrideParams {
    const NAME: &'static str = "Emulation.setDefaultBackgroundColorOverride";
    type Result = emulation::SetDefaultBackgroundColorOverrideResult;
}

impl Method for emulation::SetDeviceMetricsOverrideParams {
    const NAME: &'static str = "Emulation.setDeviceMetricsOverride";
    type Result = emulation::SetDeviceMetricsOverrideResult;
}

impl Method for emulation::SetEmulatedMediaParams {
    const NAME: &'static str = "Emulation.setEmulatedMedia";
    type Result = emulation::SetEmulatedMediaResult;
}

impl Method for emulation::SetFocusEmulationEnabledParams {
    const NAME: &'static str = "Emulation.setFocusEmulationEnabled";
    type Result = emulation::SetFocusEmulationEnabledResult;
}

impl Method for emulation::SetGeolocationOverrideParams {
    const NAME: &'static str = "Emulation.setGeolocationOverride";
    type Result = emulation::SetGeolocationOverrideResult;
}

impl Method for emulation::SetLocaleOverrideParams {
    const NAME: &'static str = "Emulation.setLocaleOverride";
    type Result = emulation::SetLocaleOverrideResult;
}

impl Method for emulation::SetTimezoneOverrideParams {
    const NAME: &'static str = "Emulation.setTimezoneOverride";
    type Result = emulation::SetTimezoneOverrideResult;
}

impl Method for emulation::SetUserAgentOverrideParams {
    const NAME: &'static str = "Emulation.setUserAgentOverride";
    type Result = emulation::SetUserAgentOverrideResult;
}

impl Method for extensions::ClearStorageItemsParams {
    const NAME: &'static str = "Extensions.clearStorageItems";
    type Result = extensions::ClearStorageItemsResult;
}

impl Method for extensions::GetExtensionsParams {
    const NAME: &'static str = "Extensions.getExtensions";
    type Result = extensions::GetExtensionsResult;
}

impl Method for extensions::GetStorageItemsParams {
    const NAME: &'static str = "Extensions.getStorageItems";
    type Result = extensions::GetStorageItemsResult;
}

impl Method for extensions::LoadUnpackedParams {
    const NAME: &'static str = "Extensions.loadUnpacked";
    type Result = extensions::LoadUnpackedResult;
}

impl Method for extensions::RemoveStorageItemsParams {
    const NAME: &'static str = "Extensions.removeStorageItems";
    type Result = extensions::RemoveStorageItemsResult;
}

impl Method for extensions::SetStorageItemsParams {
    const NAME: &'static str = "Extensions.setStorageItems";
    type Result = extensions::SetStorageItemsResult;
}

impl Method for extensions::TriggerActionParams {
    const NAME: &'static str = "Extensions.triggerAction";
    type Result = extensions::TriggerActionResult;
}

impl Method for extensions::UninstallParams {
    const NAME: &'static str = "Extensions.uninstall";
    type Result = extensions::UninstallResult;
}

impl Method for fetch::ContinueRequestParams {
    const NAME: &'static str = "Fetch.continueRequest";
    type Result = fetch::ContinueRequestResult;
}

impl Method for fetch::ContinueResponseParams {
    const NAME: &'static str = "Fetch.continueResponse";
    type Result = fetch::ContinueResponseResult;
}

impl Method for fetch::DisableParams {
    const NAME: &'static str = "Fetch.disable";
    type Result = fetch::DisableResult;
}

impl Method for fetch::EnableParams {
    const NAME: &'static str = "Fetch.enable";
    type Result = fetch::EnableResult;
}

impl Method for fetch::FailRequestParams {
    const NAME: &'static str = "Fetch.failRequest";
    type Result = fetch::FailRequestResult;
}

impl Method for fetch::FulfillRequestParams {
    const NAME: &'static str = "Fetch.fulfillRequest";
    type Result = fetch::FulfillRequestResult;
}

impl Method for input::DispatchKeyEventParams {
    const NAME: &'static str = "Input.dispatchKeyEvent";
    type Result = input::DispatchKeyEventResult;
}

impl Method for input::DispatchMouseEventParams {
    const NAME: &'static str = "Input.dispatchMouseEvent";
    type Result = input::DispatchMouseEventResult;
}

impl Method for input::DispatchTouchEventParams {
    const NAME: &'static str = "Input.dispatchTouchEvent";
    type Result = input::DispatchTouchEventResult;
}

impl Method for input::EmulateTouchFromMouseEventParams {
    const NAME: &'static str = "Input.emulateTouchFromMouseEvent";
    type Result = input::EmulateTouchFromMouseEventResult;
}

impl Method for input::InsertTextParams {
    const NAME: &'static str = "Input.insertText";
    type Result = input::InsertTextResult;
}

impl Method for input::SetInterceptDragsParams {
    const NAME: &'static str = "Input.setInterceptDrags";
    type Result = input::SetInterceptDragsResult;
}

impl Method for inspector::DisableParams {
    const NAME: &'static str = "Inspector.disable";
    type Result = inspector::DisableResult;
}

impl Method for inspector::EnableParams {
    const NAME: &'static str = "Inspector.enable";
    type Result = inspector::EnableResult;
}

impl Method for log::DisableParams {
    const NAME: &'static str = "Log.disable";
    type Result = log::DisableResult;
}

impl Method for log::EnableParams {
    const NAME: &'static str = "Log.enable";
    type Result = log::EnableResult;
}

impl Method for network::ClearBrowserCacheParams {
    const NAME: &'static str = "Network.clearBrowserCache";
    type Result = network::ClearBrowserCacheResult;
}

impl Method for network::ClearBrowserCookiesParams {
    const NAME: &'static str = "Network.clearBrowserCookies";
    type Result = network::ClearBrowserCookiesResult;
}

impl Method for network::DeleteCookiesParams {
    const NAME: &'static str = "Network.deleteCookies";
    type Result = network::DeleteCookiesResult;
}

impl Method for network::DisableParams {
    const NAME: &'static str = "Network.disable";
    type Result = network::DisableResult;
}

impl Method for network::EnableParams {
    const NAME: &'static str = "Network.enable";
    type Result = network::EnableResult;
}

impl Method for network::GetAllCookiesParams {
    const NAME: &'static str = "Network.getAllCookies";
    type Result = network::GetAllCookiesResult;
}

impl Method for network::GetCookiesParams {
    const NAME: &'static str = "Network.getCookies";
    type Result = network::GetCookiesResult;
}

impl Method for network::GetResponseBodyParams {
    const NAME: &'static str = "Network.getResponseBody";
    type Result = network::GetResponseBodyResult;
}

impl Method for network::SetBlockedUrLsParams {
    const NAME: &'static str = "Network.setBlockedURLs";
    type Result = network::SetBlockedUrLsResult;
}

impl Method for network::SetBypassServiceWorkerParams {
    const NAME: &'static str = "Network.setBypassServiceWorker";
    type Result = network::SetBypassServiceWorkerResult;
}

impl Method for network::SetCacheDisabledParams {
    const NAME: &'static str = "Network.setCacheDisabled";
    type Result = network::SetCacheDisabledResult;
}

impl Method for network::SetCookieParams {
    const NAME: &'static str = "Network.setCookie";
    type Result = network::SetCookieResult;
}

impl Method for network::SetCookiesParams {
    const NAME: &'static str = "Network.setCookies";
    type Result = network::SetCookiesResult;
}

impl Method for network::SetExtraHttpHeadersParams {
    const NAME: &'static str = "Network.setExtraHTTPHeaders";
    type Result = network::SetExtraHttpHeadersResult;
}

impl Method for network::SetUserAgentOverrideParams {
    const NAME: &'static str = "Network.setUserAgentOverride";
    type Result = network::SetUserAgentOverrideResult;
}

impl Method for overlay::DisableParams {
    const NAME: &'static str = "Overlay.disable";
    type Result = overlay::DisableResult;
}

impl Method for overlay::EnableParams {
    const NAME: &'static str = "Overlay.enable";
    type Result = overlay::EnableResult;
}

impl Method for page::AddScriptToEvaluateOnNewDocumentParams {
    const NAME: &'static str = "Page.addScriptToEvaluateOnNewDocument";
    type Result = page::AddScriptToEvaluateOnNewDocumentResult;
}

impl Method for page::BringToFrontParams {
    const NAME: &'static str = "Page.bringToFront";
    type Result = page::BringToFrontResult;
}

impl Method for page::CaptureScreenshotParams {
    const NAME: &'static str = "Page.captureScreenshot";
    type Result = page::CaptureScreenshotResult;
}

impl Method for page::CreateIsolatedWorldParams {
    const NAME: &'static str = "Page.createIsolatedWorld";
    type Result = page::CreateIsolatedWorldResult;
}

impl Method for page::DisableParams {
    const NAME: &'static str = "Page.disable";
    type Result = page::DisableResult;
}

impl Method for page::EnableParams {
    const NAME: &'static str = "Page.enable";
    type Result = page::EnableResult;
}

impl Method for page::GetFrameTreeParams {
    const NAME: &'static str = "Page.getFrameTree";
    type Result = page::GetFrameTreeResult;
}

impl Method for page::GetLayoutMetricsParams {
    const NAME: &'static str = "Page.getLayoutMetrics";
    type Result = page::GetLayoutMetricsResult;
}

impl Method for page::GetNavigationHistoryParams {
    const NAME: &'static str = "Page.getNavigationHistory";
    type Result = page::GetNavigationHistoryResult;
}

impl Method for page::GetResourceTreeParams {
    const NAME: &'static str = "Page.getResourceTree";
    type Result = page::GetResourceTreeResult;
}

impl Method for page::HandleJavaScriptDialogParams {
    const NAME: &'static str = "Page.handleJavaScriptDialog";
    type Result = page::HandleJavaScriptDialogResult;
}

impl Method for page::NavigateParams {
    const NAME: &'static str = "Page.navigate";
    type Result = page::NavigateResult;
}

impl Method for page::NavigateToHistoryEntryParams {
    const NAME: &'static str = "Page.navigateToHistoryEntry";
    type Result = page::NavigateToHistoryEntryResult;
}

impl Method for page::ReloadParams {
    const NAME: &'static str = "Page.reload";
    type Result = page::ReloadResult;
}

impl Method for page::RemoveScriptToEvaluateOnNewDocumentParams {
    const NAME: &'static str = "Page.removeScriptToEvaluateOnNewDocument";
    type Result = page::RemoveScriptToEvaluateOnNewDocumentResult;
}

impl Method for page::ScreencastFrameAckParams {
    const NAME: &'static str = "Page.screencastFrameAck";
    type Result = page::ScreencastFrameAckResult;
}

impl Method for page::SetDocumentContentParams {
    const NAME: &'static str = "Page.setDocumentContent";
    type Result = page::SetDocumentContentResult;
}

impl Method for page::SetFontFamiliesParams {
    const NAME: &'static str = "Page.setFontFamilies";
    type Result = page::SetFontFamiliesResult;
}

impl Method for page::SetLifecycleEventsEnabledParams {
    const NAME: &'static str = "Page.setLifecycleEventsEnabled";
    type Result = page::SetLifecycleEventsEnabledResult;
}

impl Method for page::StartScreencastParams {
    const NAME: &'static str = "Page.startScreencast";
    type Result = page::StartScreencastResult;
}

impl Method for page::StopLoadingParams {
    const NAME: &'static str = "Page.stopLoading";
    type Result = page::StopLoadingResult;
}

impl Method for page::StopScreencastParams {
    const NAME: &'static str = "Page.stopScreencast";
    type Result = page::StopScreencastResult;
}

impl Method for runtime::AddBindingParams {
    const NAME: &'static str = "Runtime.addBinding";
    type Result = runtime::AddBindingResult;
}

impl Method for runtime::CallFunctionOnParams {
    const NAME: &'static str = "Runtime.callFunctionOn";
    type Result = runtime::CallFunctionOnResult;
}

impl Method for runtime::CompileScriptParams {
    const NAME: &'static str = "Runtime.compileScript";
    type Result = runtime::CompileScriptResult;
}

impl Method for runtime::DisableParams {
    const NAME: &'static str = "Runtime.disable";
    type Result = runtime::DisableResult;
}

impl Method for runtime::EnableParams {
    const NAME: &'static str = "Runtime.enable";
    type Result = runtime::EnableResult;
}

impl Method for runtime::EvaluateParams {
    const NAME: &'static str = "Runtime.evaluate";
    type Result = runtime::EvaluateResult;
}

impl Method for runtime::GetPropertiesParams {
    const NAME: &'static str = "Runtime.getProperties";
    type Result = runtime::GetPropertiesResult;
}

impl Method for runtime::ReleaseObjectParams {
    const NAME: &'static str = "Runtime.releaseObject";
    type Result = runtime::ReleaseObjectResult;
}

impl Method for runtime::ReleaseObjectGroupParams {
    const NAME: &'static str = "Runtime.releaseObjectGroup";
    type Result = runtime::ReleaseObjectGroupResult;
}

impl Method for runtime::RunIfWaitingForDebuggerParams {
    const NAME: &'static str = "Runtime.runIfWaitingForDebugger";
    type Result = runtime::RunIfWaitingForDebuggerResult;
}

impl Method for runtime::RunScriptParams {
    const NAME: &'static str = "Runtime.runScript";
    type Result = runtime::RunScriptResult;
}

impl Method for storage::ClearCookiesParams {
    const NAME: &'static str = "Storage.clearCookies";
    type Result = storage::ClearCookiesResult;
}

impl Method for storage::GetCookiesParams {
    const NAME: &'static str = "Storage.getCookies";
    type Result = storage::GetCookiesResult;
}

impl Method for storage::GetStorageKeyParams {
    const NAME: &'static str = "Storage.getStorageKey";
    type Result = storage::GetStorageKeyResult;
}

impl Method for storage::SetCookiesParams {
    const NAME: &'static str = "Storage.setCookies";
    type Result = storage::SetCookiesResult;
}

impl Method for target::AttachToBrowserTargetParams {
    const NAME: &'static str = "Target.attachToBrowserTarget";
    type Result = target::AttachToBrowserTargetResult;
}

impl Method for target::AttachToTargetParams {
    const NAME: &'static str = "Target.attachToTarget";
    type Result = target::AttachToTargetResult;
}

impl Method for target::CloseTargetParams {
    const NAME: &'static str = "Target.closeTarget";
    type Result = target::CloseTargetResult;
}

impl Method for target::CreateBrowserContextParams {
    const NAME: &'static str = "Target.createBrowserContext";
    type Result = target::CreateBrowserContextResult;
}

impl Method for target::CreateTargetParams {
    const NAME: &'static str = "Target.createTarget";
    type Result = target::CreateTargetResult;
}

impl Method for target::DetachFromTargetParams {
    const NAME: &'static str = "Target.detachFromTarget";
    type Result = target::DetachFromTargetResult;
}

impl Method for target::DisposeBrowserContextParams {
    const NAME: &'static str = "Target.disposeBrowserContext";
    type Result = target::DisposeBrowserContextResult;
}

impl Method for target::GetBrowserContextsParams {
    const NAME: &'static str = "Target.getBrowserContexts";
    type Result = target::GetBrowserContextsResult;
}

impl Method for target::GetTargetInfoParams {
    const NAME: &'static str = "Target.getTargetInfo";
    type Result = target::GetTargetInfoResult;
}

impl Method for target::GetTargetsParams {
    const NAME: &'static str = "Target.getTargets";
    type Result = target::GetTargetsResult;
}

impl Method for target::SetAutoAttachParams {
    const NAME: &'static str = "Target.setAutoAttach";
    type Result = target::SetAutoAttachResult;
}

impl Method for target::SetDiscoverTargetsParams {
    const NAME: &'static str = "Target.setDiscoverTargets";
    type Result = target::SetDiscoverTargetsResult;
}

impl Method for tracing::EndParams {
    const NAME: &'static str = "Tracing.end";
    type Result = tracing::EndResult;
}

impl Event for css::StyleSheetAddedEvent {
    const METHOD: &'static str = "CSS.styleSheetAdded";
}

impl Event for fetch::RequestPausedEvent {
    const METHOD: &'static str = "Fetch.requestPaused";
}

impl Event for inspector::TargetCrashedEvent {
    const METHOD: &'static str = "Inspector.targetCrashed";
}

impl Event for inspector::TargetReloadedAfterCrashEvent {
    const METHOD: &'static str = "Inspector.targetReloadedAfterCrash";
}

impl Event for network::LoadingFailedEvent {
    const METHOD: &'static str = "Network.loadingFailed";
}

impl Event for network::LoadingFinishedEvent {
    const METHOD: &'static str = "Network.loadingFinished";
}

impl Event for network::RequestWillBeSentEvent {
    const METHOD: &'static str = "Network.requestWillBeSent";
}

impl Event for network::ResponseReceivedEvent {
    const METHOD: &'static str = "Network.responseReceived";
}

impl Event for page::DocumentOpenedEvent {
    const METHOD: &'static str = "Page.documentOpened";
}

impl Event for page::DomContentEventFiredEvent {
    const METHOD: &'static str = "Page.domContentEventFired";
}

impl Event for page::FrameAttachedEvent {
    const METHOD: &'static str = "Page.frameAttached";
}

impl Event for page::FrameDetachedEvent {
    const METHOD: &'static str = "Page.frameDetached";
}

impl Event for page::FrameNavigatedEvent {
    const METHOD: &'static str = "Page.frameNavigated";
}

impl Event for page::JavascriptDialogClosedEvent {
    const METHOD: &'static str = "Page.javascriptDialogClosed";
}

impl Event for page::JavascriptDialogOpeningEvent {
    const METHOD: &'static str = "Page.javascriptDialogOpening";
}

impl Event for page::LifecycleEventEvent {
    const METHOD: &'static str = "Page.lifecycleEvent";
}

impl Event for page::LoadEventFiredEvent {
    const METHOD: &'static str = "Page.loadEventFired";
}

impl Event for page::NavigatedWithinDocumentEvent {
    const METHOD: &'static str = "Page.navigatedWithinDocument";
}

impl Event for page::ScreencastFrameEvent {
    const METHOD: &'static str = "Page.screencastFrame";
}

impl Event for runtime::BindingCalledEvent {
    const METHOD: &'static str = "Runtime.bindingCalled";
}

impl Event for runtime::ConsoleApiCalledEvent {
    const METHOD: &'static str = "Runtime.consoleAPICalled";
}

impl Event for runtime::ExceptionThrownEvent {
    const METHOD: &'static str = "Runtime.exceptionThrown";
}

impl Event for runtime::ExecutionContextCreatedEvent {
    const METHOD: &'static str = "Runtime.executionContextCreated";
}

impl Event for runtime::ExecutionContextDestroyedEvent {
    const METHOD: &'static str = "Runtime.executionContextDestroyed";
}

impl Event for runtime::ExecutionContextsClearedEvent {
    const METHOD: &'static str = "Runtime.executionContextsCleared";
}

impl Event for target::AttachedToTargetEvent {
    const METHOD: &'static str = "Target.attachedToTarget";
}

impl Event for target::DetachedFromTargetEvent {
    const METHOD: &'static str = "Target.detachedFromTarget";
}

impl Event for target::TargetCrashedEvent {
    const METHOD: &'static str = "Target.targetCrashed";
}

impl Event for target::TargetCreatedEvent {
    const METHOD: &'static str = "Target.targetCreated";
}

impl Event for target::TargetDestroyedEvent {
    const METHOD: &'static str = "Target.targetDestroyed";
}

impl Event for tracing::DataCollectedEvent {
    const METHOD: &'static str = "Tracing.dataCollected";
}

impl Event for tracing::TracingCompleteEvent {
    const METHOD: &'static str = "Tracing.tracingComplete";
}

pub trait Method {
    const NAME: &'static str;
    type Result: serde::Serialize;
}

pub trait Event: serde::Serialize {
    const METHOD: &'static str;
}

// https://chromedevtools.github.io/devtools-protocol/tot/ — a command carries an id, a method and its params; a reply carries the id and either the result or an error; an event carries a method and its params; sessionId scopes a message to a flattened session
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct CommandMessage<P> {
    pub id: serde_json::Value,
    pub method: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<P>,
    #[serde(rename = "sessionId", default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
}

// https://chromedevtools.github.io/devtools-protocol/tot/
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(untagged)]
pub enum Reply<R> {
    Success {
        id: serde_json::Value,
        result: R,
        #[serde(rename = "sessionId", default, skip_serializing_if = "Option::is_none")]
        session_id: Option<String>,
    },
    Error {
        id: serde_json::Value,
        error: Error,
        #[serde(rename = "sessionId", default, skip_serializing_if = "Option::is_none")]
        session_id: Option<String>,
    },
}

// https://www.jsonrpc.org/specification#error-object
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct Error {
    pub code: i64,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

// https://chromedevtools.github.io/devtools-protocol/tot/
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct EventMessage<P> {
    pub method: String,
    pub params: P,
    #[serde(rename = "sessionId", default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
}

#[derive(Debug)]
pub enum CommandError {
    MethodNotFound,
    ParamsNotObject,
    InvalidParams(serde_json::Error),
}

impl std::fmt::Display for CommandError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MethodNotFound => formatter.write_str("method not found"),
            Self::ParamsNotObject => formatter.write_str("params must be an object"),
            Self::InvalidParams(error) => write!(formatter, "invalid params: {error}"),
        }
    }
}

impl std::error::Error for CommandError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::MethodNotFound | Self::ParamsNotObject => None,
            Self::InvalidParams(error) => Some(error),
        }
    }
}

// https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-CallArgument — a present null is a value, not a missing field
fn present<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<serde_json::Value>, D::Error> {
    <serde_json::Value as serde::Deserialize>::deserialize(deserializer).map(Some)
}

fn params_of<T: serde::de::DeserializeOwned>(
    params: Option<&serde_json::Value>,
) -> Result<T, CommandError> {
    match params {
        None => T::deserialize(serde_json::Value::Object(serde_json::Map::new()))
            .map_err(CommandError::InvalidParams),
        Some(object @ serde_json::Value::Object(_)) => {
            T::deserialize(object).map_err(CommandError::InvalidParams)
        }
        Some(_) => Err(CommandError::ParamsNotObject),
    }
}
