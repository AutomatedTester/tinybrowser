// https://w3c.github.io/webdriver-bidi/#module-emulation

use serde::{Deserialize, Serialize};

// https://w3c.github.io/webdriver-bidi/#command-emulation-setMediaFeaturesOverride
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MediaFeatureValue {
    Keyword(String),
    Integer(u64),
}
