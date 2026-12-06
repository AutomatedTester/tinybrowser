// https://w3c.github.io/webdriver-bidi/#command-emulation-setMediaFeaturesOverride
// https://w3c.github.io/webdriver-bidi/#command-emulation-setTouchOverride

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use browser::{MediaFeatureValue, PageEmulation, TabHandle, TabId, UserContextId};

use crate::bidi::BidiState;

// https://w3c.github.io/webdriver-bidi/#webdriver-configuration
pub(crate) enum Scope {
    Global,
    Contexts(Vec<TabId>),
    UserContexts(Vec<UserContextId>),
}

struct Scoped<T> {
    global: Option<T>,
    user_contexts: HashMap<UserContextId, T>,
    contexts: HashMap<TabId, T>,
}

impl<T> Default for Scoped<T> {
    fn default() -> Self {
        Self {
            global: None,
            user_contexts: HashMap::new(),
            contexts: HashMap::new(),
        }
    }
}

impl<T: Clone> Scoped<T> {
    // https://w3c.github.io/webdriver-bidi/#store-webdriver-configuration
    fn store(&mut self, scope: &Scope, value: Option<T>) {
        match scope {
            Scope::Global => self.global = value,
            Scope::Contexts(tabs) => {
                for tab in tabs {
                    match &value {
                        Some(value) => {
                            self.contexts.insert(*tab, value.clone());
                        }
                        None => {
                            self.contexts.remove(tab);
                        }
                    }
                }
            }
            Scope::UserContexts(user_contexts) => {
                for user_context in user_contexts {
                    match &value {
                        Some(value) => {
                            self.user_contexts
                                .insert(user_context.clone(), value.clone());
                        }
                        None => {
                            self.user_contexts.remove(user_context);
                        }
                    }
                }
            }
        }
    }

    // https://w3c.github.io/webdriver-bidi/#get-webdriver-configuration-value
    fn get(&self, tab: TabId, user_context: &UserContextId) -> Option<&T> {
        self.contexts
            .get(&tab)
            .or_else(|| self.user_contexts.get(user_context))
            .or(self.global.as_ref())
    }

    fn is_empty(&self) -> bool {
        self.global.is_none() && self.user_contexts.is_empty() && self.contexts.is_empty()
    }

    fn forget_tab(&mut self, tab: TabId) {
        self.contexts.remove(&tab);
    }
}

pub(crate) type MediaFeatures = BTreeMap<String, Option<MediaFeatureValue>>;

#[derive(Default)]
pub(crate) struct EmulationOverrides {
    // https://w3c.github.io/webdriver-bidi/#media-features-override-configuration
    media_features: Scoped<MediaFeatures>,
    // https://w3c.github.io/webdriver-bidi/#session-emulated-maxtouchpoints
    max_touch_points: Scoped<u64>,
}

impl EmulationOverrides {
    pub(crate) fn store_media_features(&mut self, scope: &Scope, features: Option<MediaFeatures>) {
        self.media_features.store(scope, features);
    }

    pub(crate) fn store_max_touch_points(&mut self, scope: &Scope, max_touch_points: Option<u64>) {
        self.max_touch_points.store(scope, max_touch_points);
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.media_features.is_empty() && self.max_touch_points.is_empty()
    }

    pub(crate) fn forget_tab(&mut self, tab: TabId) {
        self.media_features.forget_tab(tab);
        self.max_touch_points.forget_tab(tab);
    }

    // https://w3c.github.io/webdriver-bidi/#webdriver-bidi-media-feature-value
    // https://w3c.github.io/webdriver-bidi/#webdriver-bidi-emulated-max-touch-points
    #[must_use]
    pub(crate) fn resolve(&self, tab: TabId, user_context: &UserContextId) -> PageEmulation {
        let media_features =
            self.media_features
                .get(tab, user_context)
                .map_or_default(|features| {
                    features
                        .iter()
                        .filter_map(|(name, value)| Some((name.clone(), value.clone()?)))
                        .collect()
                });
        PageEmulation {
            media_features,
            max_touch_points: self.max_touch_points.get(tab, user_context).copied(),
        }
    }
}

async fn resolve_for(state: &Arc<BidiState>, tab: &TabHandle) -> Option<PageEmulation> {
    let sid = state.session_id.lock().await.clone()?;
    let guard = state.sessions.lock().await;
    let session = guard.open.get(&sid)?;
    Some(
        session
            .emulation_overrides
            .resolve(tab.id(), tab.user_context()),
    )
}

pub(crate) async fn apply_to_tab(state: &Arc<BidiState>, tab: &TabHandle) {
    if let Some(emulation) = resolve_for(state, tab).await {
        let _ = tab.set_page_emulation(emulation).await;
    }
}

pub(crate) async fn forget_tab(state: &Arc<BidiState>, tab: TabId) {
    let Some(sid) = state.session_id.lock().await.clone() else {
        return;
    };
    let mut guard = state.sessions.lock().await;
    if let Some(session) = guard.open.get_mut(&sid) {
        session.emulation_overrides.forget_tab(tab);
    }
}

pub(crate) fn affected_tabs(state: &Arc<BidiState>, scope: &Scope) -> Vec<TabHandle> {
    let ids = match scope {
        Scope::Global => state.browser.tabs().unwrap_or_default(),
        Scope::Contexts(tabs) => tabs.clone(),
        Scope::UserContexts(user_contexts) => user_contexts
            .iter()
            .flat_map(|user_context| state.browser.tabs_in(user_context).unwrap_or_default())
            .collect(),
    };
    ids.into_iter()
        .filter_map(|id| state.browser.tab(id).ok())
        .collect()
}

pub(crate) async fn update(
    state: &Arc<BidiState>,
    scope: &Scope,
    change: impl FnOnce(&mut EmulationOverrides),
) {
    let Some(sid) = state.session_id.lock().await.clone() else {
        return;
    };
    {
        let mut guard = state.sessions.lock().await;
        let Some(session) = guard.open.get_mut(&sid) else {
            return;
        };
        change(&mut session.emulation_overrides);
    }
    for tab in affected_tabs(state, scope) {
        apply_to_tab(state, &tab).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn features(name: &str, value: Option<MediaFeatureValue>) -> MediaFeatures {
        BTreeMap::from([(name.to_owned(), value)])
    }

    fn keyword(value: &str) -> MediaFeatureValue {
        MediaFeatureValue::Keyword(value.to_owned())
    }

    #[test]
    fn the_most_specific_media_map_wins_as_a_whole() {
        let tab = TabId::new(1);
        let user_context = UserContextId::default_context();
        let mut overrides = EmulationOverrides::default();
        overrides.store_media_features(
            &Scope::UserContexts(vec![user_context.clone()]),
            Some(features("prefers-reduced-motion", Some(keyword("reduce")))),
        );
        overrides.store_media_features(
            &Scope::Contexts(vec![tab]),
            Some(features("prefers-color-scheme", Some(keyword("dark")))),
        );
        let resolved = overrides.resolve(tab, &user_context);
        assert_eq!(
            resolved.media_feature("prefers-color-scheme"),
            Some(&keyword("dark"))
        );
        assert_eq!(resolved.media_feature("prefers-reduced-motion"), None);

        overrides.store_media_features(&Scope::Contexts(vec![tab]), None);
        let resolved = overrides.resolve(tab, &user_context);
        assert_eq!(resolved.media_feature("prefers-color-scheme"), None);
        assert_eq!(
            resolved.media_feature("prefers-reduced-motion"),
            Some(&keyword("reduce"))
        );
    }

    #[test]
    fn a_null_feature_shadows_less_specific_levels() {
        let tab = TabId::new(1);
        let user_context = UserContextId::default_context();
        let mut overrides = EmulationOverrides::default();
        overrides.store_media_features(
            &Scope::Global,
            Some(features("prefers-color-scheme", Some(keyword("light")))),
        );
        overrides.store_media_features(
            &Scope::Contexts(vec![tab]),
            Some(features("prefers-color-scheme", None)),
        );
        assert_eq!(
            overrides
                .resolve(tab, &user_context)
                .media_feature("prefers-color-scheme"),
            None
        );
        assert_eq!(
            overrides
                .resolve(TabId::new(2), &user_context)
                .media_feature("prefers-color-scheme"),
            Some(&keyword("light"))
        );
    }

    #[test]
    fn max_touch_points_fall_back_from_context_to_user_context_to_global() {
        let tab = TabId::new(1);
        let user_context = UserContextId::default_context();
        let mut overrides = EmulationOverrides::default();
        overrides.store_max_touch_points(&Scope::Global, Some(6));
        overrides.store_max_touch_points(&Scope::UserContexts(vec![user_context.clone()]), Some(5));
        overrides.store_max_touch_points(&Scope::Contexts(vec![tab]), Some(4));
        assert_eq!(
            overrides.resolve(tab, &user_context).max_touch_points,
            Some(4)
        );
        overrides.store_max_touch_points(&Scope::Contexts(vec![tab]), None);
        assert_eq!(
            overrides.resolve(tab, &user_context).max_touch_points,
            Some(5)
        );
        overrides.store_max_touch_points(&Scope::UserContexts(vec![user_context.clone()]), None);
        assert_eq!(
            overrides.resolve(tab, &user_context).max_touch_points,
            Some(6)
        );
        overrides.store_max_touch_points(&Scope::Global, None);
        assert_eq!(overrides.resolve(tab, &user_context).max_touch_points, None);
        assert!(overrides.is_empty());
    }
}
