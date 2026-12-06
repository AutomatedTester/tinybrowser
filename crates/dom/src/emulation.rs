// https://w3c.github.io/webdriver-bidi/#module-emulation

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

// https://w3c.github.io/webdriver-bidi/#command-emulation-setMediaFeaturesOverride
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MediaFeatureValue {
    Keyword(String),
    Integer(u64),
}

// https://w3c.github.io/webdriver-bidi/#get-webdriver-configuration-value
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageEmulation {
    // https://w3c.github.io/webdriver-bidi/#webdriver-bidi-media-feature-value
    pub media_features: BTreeMap<String, MediaFeatureValue>,
    // https://w3c.github.io/webdriver-bidi/#webdriver-bidi-emulated-max-touch-points
    pub max_touch_points: Option<u64>,
}

impl PageEmulation {
    #[must_use]
    pub fn media_feature(&self, name: &str) -> Option<&MediaFeatureValue> {
        self.media_features.get(name)
    }
}
