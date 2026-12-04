// https://html.spec.whatwg.org/multipage/nav-history-apis.html#windowproxy
// https://html.spec.whatwg.org/multipage/web-messaging.html#broadcasting-to-other-browsing-contexts

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use renderer::{
    ContextName, FrameId, OpenedWindow, OpenerPolicy, PostedMessage, SandboxFlags, StorageChange,
    StorageKey, StorageKind, TargetName, WindowId,
};
use url::Url;

pub(crate) const MAX_INBOX_EVENTS: usize = 256;
// https://html.spec.whatwg.org/multipage/nav-history-apis.html#window-open-steps — UA-defined popup cap.
pub(crate) const MAX_SCRIPT_POPUPS: u64 = 64;

#[derive(Clone, Debug)]
pub(crate) enum QueuedEvent {
    Navigate(Url),
    Message(PostedMessage),
    Broadcast {
        origin: StorageKey,
        name: String,
        payload: String,
        source_channel: Option<u64>,
    },
    Storage(renderer::PendingStorageEvent),
}

#[derive(Default)]
pub(crate) struct WindowRecord {
    pub(crate) name: Option<ContextName>,
    pub(crate) opener: Option<u64>,
    pub(crate) script_popup: bool,
    pub(crate) popup_sandbox: SandboxFlags,
    pub(crate) secure_context: Option<bool>,
    pub(crate) closed: bool,
    inbox: VecDeque<QueuedEvent>,
}

impl WindowRecord {
    fn push(&mut self, event: QueuedEvent) {
        if !self.closed && self.inbox.len() < MAX_INBOX_EVENTS {
            self.inbox.push_back(event);
        }
    }

    pub(crate) fn drain(&mut self) -> Vec<QueuedEvent> {
        self.inbox.drain(..).collect()
    }

    pub(crate) fn has_queued_events(&self) -> bool {
        !self.inbox.is_empty()
    }

    fn close(&mut self) {
        self.closed = true;
        self.inbox.clear();
    }
}

pub(crate) struct WindowInit {
    pub(crate) id: u64,
    pub(crate) record: Arc<Mutex<WindowRecord>>,
}

struct PendingOpen {
    id: u64,
    url: Option<Url>,
}

#[derive(Default)]
pub(crate) struct WindowTable {
    records: Mutex<HashMap<u64, Arc<Mutex<WindowRecord>>>>,
    pending_opened: Mutex<Vec<PendingOpen>>,
    pending_closed: Mutex<Vec<u64>>,
}

impl WindowTable {
    pub(crate) fn register(&self, id: u64) -> WindowInit {
        let mut records = crate::lock(&self.records);
        let record = Arc::clone(
            records
                .entry(id)
                .or_insert_with(|| Arc::new(Mutex::new(WindowRecord::default()))),
        );
        drop(records);
        WindowInit { id, record }
    }

    pub(crate) fn record(&self, id: u64) -> Option<Arc<Mutex<WindowRecord>>> {
        crate::lock(&self.records).get(&id).cloned()
    }

    fn snapshot(&self) -> Vec<(u64, Arc<Mutex<WindowRecord>>)> {
        crate::lock(&self.records)
            .iter()
            .map(|(id, record)| (*id, Arc::clone(record)))
            .collect()
    }

    fn push(&self, id: u64, event: QueuedEvent) {
        if let Some(record) = self.record(id) {
            crate::lock(&record).push(event);
        }
    }

    fn fan_out(&self, source: u64, event: impl Fn(bool) -> QueuedEvent) {
        for (id, record) in self.snapshot() {
            crate::lock(&record).push(event(id == source));
        }
    }

    pub(crate) fn lookup_name(&self, name: &ContextName) -> Option<u64> {
        for (id, record) in self.snapshot() {
            let record = crate::lock(&record);
            if !record.closed && record.name.as_ref() == Some(name) {
                return Some(id);
            }
        }
        None
    }

    pub(crate) fn popup_count(&self) -> u64 {
        self.snapshot()
            .into_iter()
            .filter(|(_, record)| crate::lock(record).script_popup)
            .count()
            .try_into()
            .unwrap_or(u64::MAX)
    }

    fn open(&self, init: WindowInit, url: Option<Url>) -> u64 {
        let id = init.id;
        crate::lock(&self.records).insert(id, init.record);
        crate::lock(&self.pending_opened).push(PendingOpen { id, url });
        id
    }

    pub(crate) fn may_close(&self, target: u64, caller: u64) -> bool {
        if target == caller {
            return true;
        }
        self.record(target)
            .is_some_and(|record| crate::lock(&record).opener == Some(caller))
    }

    pub(crate) fn close(&self, id: u64) {
        if let Some(record) = self.record(id) {
            crate::lock(&record).close();
        }
        let _removed = crate::lock(&self.records).remove(&id);
        let mut closed = crate::lock(&self.pending_closed);
        if !closed.contains(&id) {
            closed.push(id);
        }
    }

    pub(crate) fn take_opened(&self) -> Vec<(u64, Option<Url>)> {
        std::mem::take(&mut *crate::lock(&self.pending_opened))
            .into_iter()
            .map(|open| (open.id, open.url))
            .collect()
    }

    pub(crate) fn take_closed(&self) -> Vec<u64> {
        std::mem::take(&mut *crate::lock(&self.pending_closed))
    }

    pub(crate) fn navigate(&self, id: u64, url: Url) {
        if let Some(record) = self.record(id) {
            crate::lock(&record).push(QueuedEvent::Navigate(url));
        }
    }

    // https://html.spec.whatwg.org/multipage/browsing-the-web.html#unload
    pub(crate) fn release(&self, id: u64, record: &Arc<Mutex<WindowRecord>>) {
        crate::lock(record).close();
        let _removed = crate::lock(&self.records).remove(&id);
    }

    // https://html.spec.whatwg.org/multipage/nav-history-apis.html#window-open-steps
    // https://html.spec.whatwg.org/multipage/browsers.html#popup-sandboxing-flag-set
    pub(crate) fn window_open(
        &self,
        url: Option<&Url>,
        target: &TargetName,
        source: u64,
        opener: OpenerPolicy,
        sandbox: SandboxFlags,
        secure_context: bool,
    ) -> Option<OpenedWindow> {
        // https://html.spec.whatwg.org/multipage/browsers.html#sandboxed-auxiliary-navigation-browsing-context-flag
        if sandbox.blocks_auxiliary_navigation() || self.popup_count() >= MAX_SCRIPT_POPUPS {
            return None;
        }
        let linked = opener == OpenerPolicy::Keep;
        let id = crate::next_owner();
        let record = Arc::new(Mutex::new(WindowRecord {
            name: target.new_context_name().cloned(),
            opener: linked.then_some(source),
            script_popup: true,
            popup_sandbox: sandbox.auxiliary_flags(),
            secure_context: Some(secure_context),
            closed: false,
            inbox: VecDeque::new(),
        }));
        let _opened = self.open(WindowInit { id, record }, url.cloned());
        Some(OpenedWindow {
            id: WindowId::new(id),
            local: None,
        })
    }

    pub(crate) fn window_post_message(&self, window: WindowId, message: PostedMessage) {
        self.push(window.get(), QueuedEvent::Message(message));
    }

    // https://html.spec.whatwg.org/multipage/web-messaging.html#broadcasting-to-other-browsing-contexts
    pub(crate) fn broadcast_post(
        &self,
        source: u64,
        origin: &StorageKey,
        name: &str,
        payload: &str,
        channel: u64,
    ) {
        self.fan_out(source, |is_source| QueuedEvent::Broadcast {
            origin: origin.clone(),
            name: name.to_owned(),
            payload: payload.to_owned(),
            source_channel: is_source.then_some(channel),
        });
    }

    // https://html.spec.whatwg.org/multipage/webstorage.html#concept-storage-broadcast
    pub(crate) fn storage_changed(
        &self,
        source: u64,
        source_frame: FrameId,
        origin: &StorageKey,
        kind: StorageKind,
        url: &str,
        change: &StorageChange,
    ) {
        if kind != StorageKind::Local {
            return;
        }
        self.fan_out(source, |is_source| {
            QueuedEvent::Storage(renderer::PendingStorageEvent {
                source: is_source.then_some(source_frame),
                origin: origin.clone(),
                kind,
                key: change.key.clone(),
                old_value: change.old_value.clone(),
                new_value: change.new_value.clone(),
                url: url.to_owned(),
            })
        });
    }

    pub(crate) fn set_window_name(&self, id: u64, name: Option<ContextName>) {
        if let Some(record) = self.record(id) {
            crate::lock(&record).name = name;
        }
    }
}
