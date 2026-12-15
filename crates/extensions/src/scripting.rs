use serde::{Deserialize, Serialize};

use crate::api::{StructuredObject, StructuredValue};
use crate::manifest::{RunAt, World};

// https://developer.chrome.com/docs/extensions/reference/api/scripting
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ScriptingApiCall {
    ExecuteScript(ScriptInjection),
    InsertCss(CssInjection),
    RemoveCss(CssInjection),
    RegisterContentScripts {
        scripts: Vec<RegisteredContentScript>,
    },
    GetRegisteredContentScripts {
        ids: Option<Vec<String>>,
    },
    UpdateContentScripts {
        scripts: Vec<RegisteredContentScript>,
    },
    UnregisterContentScripts {
        ids: Option<Vec<String>>,
    },
}

// https://developer.chrome.com/docs/extensions/reference/api/scripting#type-InjectionTarget
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InjectionTarget {
    pub tab_id: i64,
    pub all_frames: bool,
    pub frame_ids: Option<Vec<i64>>,
    pub document_ids: Option<Vec<String>>,
}

// https://developer.chrome.com/docs/extensions/reference/api/scripting#type-ScriptInjection
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ScriptInjection {
    pub target: InjectionTarget,
    pub files: Option<Vec<String>>,
    // https://developer.chrome.com/docs/extensions/reference/api/scripting#type-ScriptInjection — `func` is the current name and `function` the deprecated alias; both are the function's source text, which the renderer serialized.
    pub func: Option<String>,
    pub function: Option<String>,
    pub args: Option<Vec<StructuredValue>>,
    pub world: World,
    pub inject_immediately: bool,
}

// https://developer.chrome.com/docs/extensions/reference/api/scripting#type-CSSInjection
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CssInjection {
    pub target: InjectionTarget,
    pub css: Option<String>,
    pub files: Option<Vec<String>>,
    pub origin: StyleOrigin,
}

// https://developer.chrome.com/docs/extensions/reference/api/scripting#type-StyleOrigin
wire_enum! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub enum StyleOrigin preserve_serde_names {
        Author => "AUTHOR",
        User => "USER",
    }
}

// https://developer.chrome.com/docs/extensions/reference/api/scripting#type-RegisteredContentScript
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RegisteredContentScript {
    pub id: String,
    pub matches: Option<Vec<String>>,
    pub exclude_matches: Option<Vec<String>>,
    pub include_globs: Option<Vec<String>>,
    pub exclude_globs: Option<Vec<String>>,
    pub js: Option<Vec<String>>,
    pub css: Option<Vec<String>>,
    pub all_frames: Option<bool>,
    pub match_origin_as_fallback: Option<bool>,
    pub run_at: Option<RunAt>,
    pub world: Option<World>,
    pub persist_across_sessions: Option<bool>,
}

struct RegisteredScriptFields<'a> {
    id: &'a str,
    matches: Option<&'a [String]>,
    exclude_matches: Option<&'a [String]>,
    include_globs: Option<&'a [String]>,
    exclude_globs: Option<&'a [String]>,
    css: Option<&'a [String]>,
    all_frames: Option<bool>,
    run_at: Option<RunAt>,
}

impl RegisteredScriptFields<'_> {
    fn insert_into(&self, object: &mut StructuredObject) {
        object.set("id", self.id);
        object.set("matches", self.matches.unwrap_or_default().to_vec());
        for (key, values) in [
            ("excludeMatches", self.exclude_matches),
            ("includeGlobs", self.include_globs),
            ("excludeGlobs", self.exclude_globs),
            ("css", self.css),
        ] {
            if let Some(values) = values.filter(|values| !values.is_empty()) {
                object.set(key, values.to_vec());
            }
        }
        object.set("allFrames", self.all_frames.unwrap_or(false));
        object.set(
            "runAt",
            run_at_name(self.run_at.unwrap_or(RunAt::DocumentIdle)),
        );
    }
}

impl RegisteredContentScript {
    // https://developer.chrome.com/docs/extensions/reference/api/scripting#method-getRegisteredContentScripts
    #[must_use]
    pub fn to_structured(&self) -> StructuredValue {
        let mut object = StructuredObject::new();
        RegisteredScriptFields {
            id: self.id.as_str(),
            matches: self.matches.as_deref(),
            exclude_matches: self.exclude_matches.as_deref(),
            include_globs: self.include_globs.as_deref(),
            exclude_globs: self.exclude_globs.as_deref(),
            css: self.css.as_deref(),
            all_frames: self.all_frames,
            run_at: self.run_at,
        }
        .insert_into(&mut object);
        let js = self.js.clone().unwrap_or_default();
        if !js.is_empty() {
            object.set("js", js);
        }
        object.set(
            "matchOriginAsFallback",
            self.match_origin_as_fallback.unwrap_or(false),
        );
        object.set("world", world_name(self.world.unwrap_or(World::Isolated)));
        object.set(
            "persistAcrossSessions",
            self.persist_across_sessions.unwrap_or(true),
        );
        object.build()
    }
}

// https://developer.chrome.com/docs/extensions/reference/api/userScripts
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum UserScriptsApiCall {
    Register { scripts: Vec<RegisteredUserScript> },
    GetScripts { ids: Option<Vec<String>> },
    Unregister { ids: Option<Vec<String>> },
    Update { scripts: Vec<RegisteredUserScript> },
    ConfigureWorld { properties: WorldProperties },
    GetWorldConfigurations,
    ResetWorldConfiguration { world_id: Option<String> },
    Execute(UserScriptInjection),
}

// https://developer.chrome.com/docs/extensions/reference/api/userScripts#type-ScriptSource
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserScriptSource {
    pub code: Option<String>,
    pub file: Option<String>,
}

// https://developer.chrome.com/docs/extensions/reference/api/userScripts#type-ExecutionWorld
wire_enum! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub enum UserScriptWorld preserve_serde_names {
        Main => "MAIN",
        UserScript => "USER_SCRIPT",
    }
}

// https://developer.chrome.com/docs/extensions/reference/api/userScripts#type-RegisteredUserScript
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RegisteredUserScript {
    pub id: String,
    pub matches: Option<Vec<String>>,
    pub exclude_matches: Option<Vec<String>>,
    pub include_globs: Option<Vec<String>>,
    pub exclude_globs: Option<Vec<String>>,
    pub js: Option<Vec<UserScriptSource>>,
    pub css: Option<Vec<String>>,
    pub all_frames: Option<bool>,
    pub match_origin_as_fallback: Option<bool>,
    pub run_at: Option<RunAt>,
    pub world: Option<UserScriptWorld>,
    pub world_id: Option<String>,
}

impl RegisteredUserScript {
    // https://developer.chrome.com/docs/extensions/reference/api/userScripts#method-getScripts
    #[must_use]
    pub fn to_structured(&self) -> StructuredValue {
        let mut object = StructuredObject::new();
        RegisteredScriptFields {
            id: self.id.as_str(),
            matches: self.matches.as_deref(),
            exclude_matches: self.exclude_matches.as_deref(),
            include_globs: self.include_globs.as_deref(),
            exclude_globs: self.exclude_globs.as_deref(),
            css: self.css.as_deref(),
            all_frames: self.all_frames,
            run_at: self.run_at,
        }
        .insert_into(&mut object);
        let js = self.js.clone().unwrap_or_default();
        if !js.is_empty() {
            object.set(
                "js",
                StructuredValue::Array(js.iter().map(UserScriptSource::to_structured).collect()),
            );
        }
        object.set(
            "world",
            self.world.unwrap_or(UserScriptWorld::UserScript).name(),
        );
        object.set_optional("worldId", self.world_id.as_deref());
        if self.match_origin_as_fallback.unwrap_or(false) {
            object.set("matchOriginAsFallback", true);
        }
        object.build()
    }
}

impl UserScriptSource {
    #[must_use]
    pub fn to_structured(&self) -> StructuredValue {
        let mut object = StructuredObject::new();
        object.set_optional("code", self.code.as_deref());
        object.set_optional("file", self.file.as_deref());
        object.build()
    }
}

// https://developer.chrome.com/docs/extensions/reference/api/userScripts#type-UserScriptInjection
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UserScriptInjection {
    pub target: InjectionTarget,
    pub js: Vec<UserScriptSource>,
    pub world_id: Option<String>,
}

// https://developer.chrome.com/docs/extensions/reference/api/userScripts#type-WorldProperties
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldProperties {
    pub csp: Option<String>,
    pub messaging: bool,
    // https://developer.chrome.com/docs/extensions/reference/api/userScripts — an absent or empty `worldId` names the default user script world.
    pub world_id: Option<String>,
}

impl WorldProperties {
    #[must_use]
    pub fn to_structured(&self) -> StructuredValue {
        let mut object = StructuredObject::new();
        object.set_optional("csp", self.csp.as_deref());
        object.set("messaging", self.messaging);
        object.set_optional("worldId", self.world_id.as_deref());
        object.build()
    }
}

// https://developer.chrome.com/docs/extensions/reference/api/scripting#type-InjectionResult
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InjectionResult {
    pub document_id: String,
    pub frame_id: u64,
    pub result: Option<StructuredValue>,
    pub error: Option<String>,
}

impl InjectionResult {
    #[must_use]
    pub fn to_structured(&self) -> StructuredValue {
        let mut object = StructuredObject::new();
        object.set("documentId", self.document_id.as_str());
        object.set("frameId", self.frame_id);
        match (&self.result, &self.error) {
            (_, Some(error)) => object.set("error", error.as_str()),
            (Some(result), None) => object.set("result", result.clone()),
            (None, None) => {}
        }
        object.build()
    }
}

// https://developer.chrome.com/docs/extensions/reference/api/offscreen
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum OffscreenApiCall {
    CreateDocument {
        url: String,
        reasons: Vec<String>,
        justification: String,
    },
    CloseDocument,
    HasDocument,
}

// https://developer.chrome.com/docs/extensions/reference/api/scripting#method-getRegisteredContentScripts — both registries answer a filter and share the identifier rules.
pub trait RegisteredScript {
    fn id(&self) -> &str;
}

impl RegisteredScript for RegisteredContentScript {
    fn id(&self) -> &str {
        &self.id
    }
}

impl RegisteredScript for RegisteredUserScript {
    fn id(&self) -> &str {
        &self.id
    }
}

#[must_use]
pub fn filter_scripts<T: RegisteredScript + Clone>(
    scripts: Vec<T>,
    ids: Option<&[String]>,
) -> Vec<T> {
    match ids {
        Some(ids) => scripts
            .into_iter()
            .filter(|script| ids.iter().any(|id| id == script.id()))
            .collect(),
        None => scripts,
    }
}

// https://developer.chrome.com/docs/extensions/reference/api/userScripts#type-ExecutionWorld — a user script world is named after the extension and the configured world id.
#[must_use]
pub fn user_script_world_name(extension_name: &str, world_id: Option<&str>) -> String {
    match world_id {
        Some(world_id) => format!("{extension_name} (user script: {world_id})"),
        None => format!("{extension_name} (user script)"),
    }
}

#[must_use]
pub fn run_at_name(run_at: RunAt) -> &'static str {
    match run_at {
        RunAt::DocumentStart => "document_start",
        RunAt::DocumentEnd => "document_end",
        RunAt::DocumentIdle => "document_idle",
    }
}

#[must_use]
pub fn world_name(world: World) -> &'static str {
    match world {
        World::Isolated => "ISOLATED",
        World::Main => "MAIN",
        World::UserScript => "USER_SCRIPT",
    }
}
