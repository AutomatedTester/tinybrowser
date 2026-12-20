use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use crate::bindings::exports::tinybrowser::browser::engine::SnapshotUserContext;
use crate::context::ContextState;
use crate::exchange::lock;
use crate::tab::TabState;

pub(crate) struct Registry {
    contexts: Mutex<BTreeMap<String, Arc<ContextState>>>,
    tabs: Mutex<BTreeMap<u64, Arc<TabState>>>,
}

impl Registry {
    pub(crate) fn new() -> Self {
        Self {
            contexts: Mutex::new(BTreeMap::new()),
            tabs: Mutex::new(BTreeMap::new()),
        }
    }

    pub(crate) fn insert_context(&self, context: Arc<ContextState>) {
        lock(&self.contexts).insert(context.id().as_str().to_owned(), context);
    }

    pub(crate) fn context(&self, id: &str) -> Option<Arc<ContextState>> {
        lock(&self.contexts).get(id).cloned()
    }

    pub(crate) fn context_ids(&self) -> Vec<String> {
        lock(&self.contexts).keys().cloned().collect()
    }

    pub(crate) fn remove_context(&self, id: &str) {
        lock(&self.contexts).remove(id);
        lock(&self.tabs).retain(|_, tab| tab.user_context().as_str() != id);
    }

    pub(crate) fn insert_tab(&self, tab: Arc<TabState>) {
        lock(&self.tabs).insert(tab.id(), tab);
    }

    pub(crate) fn tab(&self, id: u64) -> Option<Arc<TabState>> {
        lock(&self.tabs).get(&id).cloned()
    }

    pub(crate) fn contains_tab(&self, id: u64) -> bool {
        lock(&self.tabs).contains_key(&id)
    }

    pub(crate) fn tab_ids_in(&self, user_context: &str) -> Vec<u64> {
        lock(&self.tabs)
            .values()
            .filter(|tab| tab.user_context().as_str() == user_context)
            .map(|tab| tab.id())
            .collect()
    }

    pub(crate) fn remove_tab(&self, id: u64) {
        lock(&self.tabs).remove(&id);
    }

    pub(crate) fn sync_lifecycle(&self) {
        let contexts: Vec<Arc<ContextState>> = lock(&self.contexts).values().cloned().collect();
        for context in contexts {
            context.drain_lifecycle(self);
        }
    }

    pub(crate) fn context_count(&self) -> u32 {
        u32::try_from(lock(&self.contexts).len()).unwrap_or(u32::MAX)
    }

    pub(crate) fn tab_count(&self) -> u32 {
        u32::try_from(lock(&self.tabs).len()).unwrap_or(u32::MAX)
    }

    pub(crate) fn manifest(&self) -> Vec<SnapshotUserContext> {
        self.context_ids()
            .into_iter()
            .map(|id| SnapshotUserContext {
                tabs: self.tab_ids_in(&id),
                id,
            })
            .collect()
    }
}
