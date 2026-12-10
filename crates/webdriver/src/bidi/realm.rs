// https://w3c.github.io/webdriver-bidi/#realm-id
// https://w3c.github.io/webdriver-bidi/#event-script-realmCreated
// https://w3c.github.io/webdriver-bidi/#event-script-realmDestroyed

use std::collections::HashMap;
use std::sync::Arc;

use browser::{FrameId, SerializedOrigin, TabHandle, TabId, UserContextId};
use serde_json::{Value, json};
use tokio::sync::oneshot;

use crate::bidi::BidiState;
use crate::bidi::protocol::event_message;
use crate::session::format_context_id;

const REALM_CREATED: &str = "script.realmCreated";
const REALM_DESTROYED: &str = "script.realmDestroyed";

struct DocumentRealms {
    window: String,
    sandboxes: Vec<(String, String)>,
}

impl DocumentRealms {
    fn ids(&self) -> impl Iterator<Item = &String> {
        std::iter::once(&self.window).chain(self.sandboxes.iter().map(|(_, id)| id))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RealmTarget {
    pub(crate) tab: TabId,
    pub(crate) frame: FrameId,
    pub(crate) sandbox: Option<String>,
}

#[derive(Default)]
pub(crate) struct RealmRegistry {
    next: u64,
    documents: HashMap<(TabId, FrameId), DocumentRealms>,
    // https://w3c.github.io/webdriver-bidi/#command-script-evaluate
    // https://w3c.github.io/webdriver-bidi/#event-script-realmDestroyed
    awaiting: HashMap<String, Vec<(u64, oneshot::Sender<()>)>>,
}

impl RealmRegistry {
    fn fresh_id(&mut self) -> String {
        self.next += 1;
        format!("realm-{}", self.next)
    }

    pub(crate) fn window(&mut self, tab: TabId, frame: FrameId) -> (String, bool) {
        if let Some(doc) = self.documents.get(&(tab, frame)) {
            return (doc.window.clone(), false);
        }
        let id = self.fresh_id();
        self.documents.insert(
            (tab, frame),
            DocumentRealms {
                window: id.clone(),
                sandboxes: Vec::new(),
            },
        );
        (id, true)
    }

    pub(crate) fn register_documents(&mut self, tab: TabId, frames: &[FrameId]) {
        for &frame in frames {
            let _ = self.window(tab, frame);
        }
    }

    // https://w3c.github.io/webdriver-bidi/#get-or-create-a-sandbox-realm
    pub(crate) fn sandbox(&mut self, tab: TabId, frame: FrameId, name: &str) -> (String, bool) {
        let _ = self.window(tab, frame);
        if let Some(doc) = self.documents.get(&(tab, frame))
            && let Some((_, id)) = doc.sandboxes.iter().find(|(n, _)| n == name)
        {
            return (id.clone(), false);
        }
        let id = self.fresh_id();
        if let Some(doc) = self.documents.get_mut(&(tab, frame)) {
            doc.sandboxes.push((name.to_owned(), id.clone()));
        }
        (id, true)
    }

    pub(crate) fn sandboxes(&self, tab: TabId, frame: FrameId) -> Vec<(String, String)> {
        self.documents
            .get(&(tab, frame))
            .map_or_else(Vec::new, |doc| doc.sandboxes.clone())
    }

    // https://w3c.github.io/webdriver-bidi/#event-script-message
    pub(crate) fn owns(&self, tab: TabId, frame: FrameId, realm: &str) -> bool {
        self.documents
            .get(&(tab, frame))
            .is_some_and(|doc| doc.ids().any(|id| id == realm))
    }

    pub(crate) fn resolve(&self, realm: &str) -> Option<RealmTarget> {
        self.documents.iter().find_map(|(&(tab, frame), doc)| {
            if doc.window == realm {
                return Some(RealmTarget {
                    tab,
                    frame,
                    sandbox: None,
                });
            }
            doc.sandboxes
                .iter()
                .find(|(_, id)| id == realm)
                .map(|(name, _)| RealmTarget {
                    tab,
                    frame,
                    sandbox: Some(name.clone()),
                })
        })
    }

    // https://w3c.github.io/webdriver-bidi/#event-script-realmDestroyed
    pub(crate) fn watch(&mut self, realm: &str, call: u64) -> Option<oneshot::Receiver<()>> {
        self.resolve(realm)?;
        let (sender, receiver) = oneshot::channel();
        self.awaiting
            .entry(realm.to_owned())
            .or_default()
            .push((call, sender));
        Some(receiver)
    }

    pub(crate) fn unwatch(&mut self, realm: &str, call: u64) {
        if let Some(calls) = self.awaiting.get_mut(realm) {
            calls.retain(|(id, _)| *id != call);
            if calls.is_empty() {
                self.awaiting.remove(realm);
            }
        }
    }

    fn forget(&mut self, doc: &DocumentRealms) -> Vec<String> {
        let ids: Vec<String> = doc.ids().cloned().collect();
        for id in &ids {
            self.awaiting.remove(id);
        }
        ids
    }

    pub(crate) fn remove_frame(&mut self, tab: TabId, frame: FrameId) -> Vec<String> {
        self.documents
            .remove(&(tab, frame))
            .map_or_else(Vec::new, |doc| self.forget(&doc))
    }

    pub(crate) fn remove_tab(&mut self, tab: TabId) -> Vec<String> {
        let mut keys: Vec<(TabId, FrameId)> = self
            .documents
            .keys()
            .filter(|(t, _)| *t == tab)
            .copied()
            .collect();
        keys.sort_by_key(|(_, frame)| *frame == FrameId::MAIN);
        let mut out = Vec::new();
        for key in keys {
            if let Some(doc) = self.documents.remove(&key) {
                out.extend(self.forget(&doc));
            }
        }
        out
    }
}

// https://w3c.github.io/webdriver-bidi/#get-the-realm-info
pub(crate) fn window_realm_info(
    tab: TabId,
    frame: FrameId,
    user_context: &UserContextId,
    origin: &SerializedOrigin,
    realm: &str,
    sandbox: Option<&str>,
) -> Value {
    let mut info = json!({
        "realm": realm,
        "origin": origin.to_string(),
        "type": "window",
        "context": format_context_id(tab, frame),
        "userContext": user_context.as_str(),
    });
    if let Some(sb) = sandbox {
        info["sandbox"] = json!(sb);
    }
    info
}

// https://w3c.github.io/webdriver-bidi/#get-the-realm-info
async fn frame_origin(tab: &TabHandle, frame: FrameId) -> SerializedOrigin {
    tab.document_origin(frame)
        .await
        .unwrap_or(SerializedOrigin::Opaque)
}

pub(crate) async fn emit_created(
    state: &Arc<BidiState>,
    tab: &TabHandle,
    frame: FrameId,
    realm: &str,
    sandbox: Option<&str>,
) {
    let origin = frame_origin(tab, frame).await;
    let info = window_realm_info(tab.id(), frame, tab.user_context(), &origin, realm, sandbox);
    state
        .emit_with_context(
            REALM_CREATED,
            Some(tab.id()),
            Some(tab.user_context()),
            info,
        )
        .await;
}

pub(crate) async fn emit_destroyed(
    state: &Arc<BidiState>,
    tab: TabId,
    user_context: &UserContextId,
    realms: Vec<String>,
) {
    for realm in realms {
        state
            .emit_with_context(
                REALM_DESTROYED,
                Some(tab),
                Some(user_context),
                json!({ "realm": realm }),
            )
            .await;
    }
}

pub(crate) async fn on_tab_created(state: &Arc<BidiState>, tab_id: TabId) {
    let Ok(tab) = state.browser.tab(tab_id) else {
        return;
    };
    let (realm, created) = state.realms.lock().await.window(tab_id, FrameId::MAIN);
    if created {
        emit_created(state, &tab, FrameId::MAIN, &realm, None).await;
    }
}

// https://w3c.github.io/webdriver-bidi/#event-script-realmDestroyed
pub(crate) async fn register_existing(state: &Arc<BidiState>, tab: &TabHandle) {
    let mut frames = tab.frames().await.map_or_else(
        |_| Vec::new(),
        |frames| frames.into_iter().map(|f| f.id).collect::<Vec<_>>(),
    );
    if !frames.contains(&FrameId::MAIN) {
        frames.insert(0, FrameId::MAIN);
    }
    state
        .realms
        .lock()
        .await
        .register_documents(tab.id(), &frames);
}

pub(crate) async fn on_tab_closed(
    state: &Arc<BidiState>,
    tab_id: TabId,
    user_context: &UserContextId,
) {
    let destroyed = state.realms.lock().await.remove_tab(tab_id);
    emit_destroyed(state, tab_id, user_context, destroyed).await;
}

// https://html.spec.whatwg.org/multipage/document-lifecycle.html#unload-a-document
pub(crate) async fn on_document_committed(state: &Arc<BidiState>, tab: &TabHandle, frame: FrameId) {
    let tab_id = tab.id();
    let (destroyed, realm) = {
        let mut realms = state.realms.lock().await;
        let destroyed = if frame == FrameId::MAIN {
            realms.remove_tab(tab_id)
        } else {
            realms.remove_frame(tab_id, frame)
        };
        let (realm, _) = realms.window(tab_id, frame);
        (destroyed, realm)
    };
    emit_destroyed(state, tab_id, tab.user_context(), destroyed).await;
    emit_created(state, tab, frame, &realm, None).await;
}

pub(crate) async fn on_frame_attached(state: &Arc<BidiState>, tab: &TabHandle, frame: FrameId) {
    let (realm, created) = state.realms.lock().await.window(tab.id(), frame);
    if created {
        emit_created(state, tab, frame, &realm, None).await;
    }
}

pub(crate) async fn on_frame_detached(state: &Arc<BidiState>, tab: &TabHandle, frame: FrameId) {
    let destroyed = state.realms.lock().await.remove_frame(tab.id(), frame);
    emit_destroyed(state, tab.id(), tab.user_context(), destroyed).await;
}

pub(crate) async fn tab_realms(
    state: &Arc<BidiState>,
    tab: &TabHandle,
    only_frame: Option<FrameId>,
) -> Vec<Value> {
    let ids = match only_frame {
        Some(frame) => vec![frame],
        None => tab.frames().await.map_or_else(
            |_| Vec::new(),
            |frames| frames.into_iter().map(|f| f.id).collect(),
        ),
    };
    let mut frames = Vec::with_capacity(ids.len());
    for frame in ids {
        frames.push((frame, frame_origin(tab, frame).await));
    }
    let mut out = Vec::new();
    let mut realms = state.realms.lock().await;
    for (frame, origin) in frames {
        let (window, _) = realms.window(tab.id(), frame);
        out.push(window_realm_info(
            tab.id(),
            frame,
            tab.user_context(),
            &origin,
            &window,
            None,
        ));
        for (name, id) in realms.sandboxes(tab.id(), frame) {
            out.push(window_realm_info(
                tab.id(),
                frame,
                tab.user_context(),
                &origin,
                &id,
                Some(&name),
            ));
        }
    }
    out
}

// https://w3c.github.io/webdriver-bidi/#event-script-realmCreated
pub(crate) async fn emit_existing(state: &Arc<BidiState>, tabs: &[TabId]) {
    for &tab_id in tabs {
        let Ok(tab) = state.browser.tab(tab_id) else {
            continue;
        };
        for info in tab_realms(state, &tab, None).await {
            let _ = state.out_tx.send(event_message(REALM_CREATED, &info));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_document_gets_fresh_realm_ids() {
        let tab = TabId::new(1);
        let mut reg = RealmRegistry::default();
        let (first, created) = reg.window(tab, FrameId::MAIN);
        assert!(created);
        let (sandbox, created) = reg.sandbox(tab, FrameId::MAIN, "s");
        assert!(created);
        assert_eq!(
            reg.sandbox(tab, FrameId::MAIN, "s"),
            (sandbox.clone(), false)
        );
        let destroyed = reg.remove_tab(tab);
        assert_eq!(destroyed, vec![first.clone(), sandbox]);
        assert!(reg.resolve(&first).is_none());
        let (second, created) = reg.window(tab, FrameId::MAIN);
        assert!(created);
        assert_ne!(first, second);
    }

    #[test]
    fn resolve_finds_window_and_sandbox() {
        let tab = TabId::new(2);
        let frame = FrameId::new(5);
        let mut reg = RealmRegistry::default();
        let (window, _) = reg.window(tab, frame);
        let (sandbox, _) = reg.sandbox(tab, frame, "box");
        assert_eq!(
            reg.resolve(&window),
            Some(RealmTarget {
                tab,
                frame,
                sandbox: None
            })
        );
        assert_eq!(
            reg.resolve(&sandbox),
            Some(RealmTarget {
                tab,
                frame,
                sandbox: Some("box".to_owned())
            })
        );
        assert!(reg.resolve("realm-unknown").is_none());
    }

    // https://w3c.github.io/webdriver-bidi/#get-the-realm-info
    #[test]
    fn realm_info_serializes_the_document_origin() {
        let user_context = UserContextId::default();
        let tuple = SerializedOrigin::parse("http://example.com").expect("origin");
        let info = window_realm_info(
            TabId::new(1),
            FrameId::new(2),
            &user_context,
            &tuple,
            "realm-1",
            None,
        );
        assert_eq!(info["origin"], "http://example.com");
        let info = window_realm_info(
            TabId::new(1),
            FrameId::new(2),
            &user_context,
            &SerializedOrigin::Opaque,
            "realm-2",
            Some("box"),
        );
        assert_eq!(info["origin"], "null");
        assert_eq!(info["sandbox"], "box");
    }

    // https://w3c.github.io/webdriver-bidi/#event-script-message
    #[test]
    fn only_a_realm_of_the_same_document_is_owned() {
        let tab = TabId::new(2);
        let frame = FrameId::new(5);
        let other = FrameId::new(6);
        let mut reg = RealmRegistry::default();
        let (window, _) = reg.window(tab, frame);
        let (sandbox, _) = reg.sandbox(tab, frame, "box");
        let (sibling, _) = reg.window(tab, other);
        assert!(reg.owns(tab, frame, &window));
        assert!(reg.owns(tab, frame, &sandbox));
        assert!(
            !reg.owns(tab, frame, &sibling),
            "a realm of another frame is not this document's"
        );
        assert!(!reg.owns(tab, frame, "realm-unknown"));
    }

    #[test]
    fn registered_documents_are_destroyed_with_their_tab() {
        let tab = TabId::new(6);
        let child = FrameId::new(2);
        let mut reg = RealmRegistry::default();
        reg.register_documents(tab, &[FrameId::MAIN, child]);
        let (top, created) = reg.window(tab, FrameId::MAIN);
        assert!(!created);
        let (inner, created) = reg.window(tab, child);
        assert!(!created);
        reg.register_documents(tab, &[FrameId::MAIN, child]);
        assert_eq!(reg.remove_tab(tab), vec![inner, top]);
    }

    #[test]
    fn remove_tab_reports_child_frames_before_top_level() {
        let tab = TabId::new(3);
        let mut reg = RealmRegistry::default();
        let (top, _) = reg.window(tab, FrameId::MAIN);
        let (child, _) = reg.window(tab, FrameId::new(9));
        let other = reg.window(TabId::new(4), FrameId::MAIN).0;
        assert_eq!(reg.remove_tab(tab), vec![child, top]);
        assert!(reg.resolve(&other).is_some());
    }

    // https://w3c.github.io/webdriver-bidi/#command-script-evaluate
    // https://w3c.github.io/webdriver-bidi/#event-script-realmDestroyed
    #[test]
    fn awaited_calls_end_when_their_realm_is_destroyed() {
        let tab = TabId::new(7);
        let child = FrameId::new(3);
        let mut reg = RealmRegistry::default();
        let (top, _) = reg.window(tab, FrameId::MAIN);
        let (sandbox, _) = reg.sandbox(tab, child, "box");
        let mut top_call = reg.watch(&top, 1).expect("live realm");
        let mut finished = reg.watch(&top, 2).expect("live realm");
        let mut sandbox_call = reg.watch(&sandbox, 3).expect("live realm");
        assert!(reg.watch("realm-unknown", 4).is_none());

        reg.unwatch(&top, 2);
        assert!(finished.try_recv().is_err());
        reg.remove_frame(tab, child);
        assert!(matches!(
            sandbox_call.try_recv(),
            Err(oneshot::error::TryRecvError::Closed)
        ));
        assert!(matches!(
            top_call.try_recv(),
            Err(oneshot::error::TryRecvError::Empty)
        ));
        reg.remove_tab(tab);
        assert!(matches!(
            top_call.try_recv(),
            Err(oneshot::error::TryRecvError::Closed)
        ));
        assert!(reg.watch(&top, 5).is_none());
    }
}
