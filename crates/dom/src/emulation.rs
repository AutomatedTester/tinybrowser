// https://w3c.github.io/webdriver-bidi/#command-emulation-setMediaFeaturesOverride
// https://drafts.csswg.org/mediaqueries-5/#media-descriptor-table

use serde::{Deserialize, Deserializer, Serialize, Serializer};

// https://w3c.github.io/webdriver-bidi/#command-emulation-setMediaFeaturesOverride
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MediaFeature {
    AnyHover,
    AnyPointer,
    Color,
    ColorGamut,
    ColorIndex,
    DisplayMode,
    DynamicRange,
    EnvironmentBlending,
    ForcedColors,
    Grid,
    HorizontalViewportSegments,
    Hover,
    InvertedColors,
    Monochrome,
    NavControls,
    OverflowBlock,
    OverflowInline,
    Pointer,
    PrefersColorScheme,
    PrefersContrast,
    PrefersReducedData,
    PrefersReducedMotion,
    PrefersReducedTransparency,
    Scan,
    Scripting,
    Update,
    VerticalViewportSegments,
    VideoColorGamut,
    VideoDynamicRange,
}

impl MediaFeature {
    pub const ALL: [Self; 29] = [
        Self::AnyHover,
        Self::AnyPointer,
        Self::Color,
        Self::ColorGamut,
        Self::ColorIndex,
        Self::DisplayMode,
        Self::DynamicRange,
        Self::EnvironmentBlending,
        Self::ForcedColors,
        Self::Grid,
        Self::HorizontalViewportSegments,
        Self::Hover,
        Self::InvertedColors,
        Self::Monochrome,
        Self::NavControls,
        Self::OverflowBlock,
        Self::OverflowInline,
        Self::Pointer,
        Self::PrefersColorScheme,
        Self::PrefersContrast,
        Self::PrefersReducedData,
        Self::PrefersReducedMotion,
        Self::PrefersReducedTransparency,
        Self::Scan,
        Self::Scripting,
        Self::Update,
        Self::VerticalViewportSegments,
        Self::VideoColorGamut,
        Self::VideoDynamicRange,
    ];

    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "any-hover" => Self::AnyHover,
            "any-pointer" => Self::AnyPointer,
            "color" => Self::Color,
            "color-gamut" => Self::ColorGamut,
            "color-index" => Self::ColorIndex,
            "display-mode" => Self::DisplayMode,
            "dynamic-range" => Self::DynamicRange,
            "environment-blending" => Self::EnvironmentBlending,
            "forced-colors" => Self::ForcedColors,
            "grid" => Self::Grid,
            "horizontal-viewport-segments" => Self::HorizontalViewportSegments,
            "hover" => Self::Hover,
            "inverted-colors" => Self::InvertedColors,
            "monochrome" => Self::Monochrome,
            "nav-controls" => Self::NavControls,
            "overflow-block" => Self::OverflowBlock,
            "overflow-inline" => Self::OverflowInline,
            "pointer" => Self::Pointer,
            "prefers-color-scheme" => Self::PrefersColorScheme,
            "prefers-contrast" => Self::PrefersContrast,
            "prefers-reduced-data" => Self::PrefersReducedData,
            "prefers-reduced-motion" => Self::PrefersReducedMotion,
            "prefers-reduced-transparency" => Self::PrefersReducedTransparency,
            "scan" => Self::Scan,
            "scripting" => Self::Scripting,
            "update" => Self::Update,
            "vertical-viewport-segments" => Self::VerticalViewportSegments,
            "video-color-gamut" => Self::VideoColorGamut,
            "video-dynamic-range" => Self::VideoDynamicRange,
            _ => return None,
        })
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AnyHover => "any-hover",
            Self::AnyPointer => "any-pointer",
            Self::Color => "color",
            Self::ColorGamut => "color-gamut",
            Self::ColorIndex => "color-index",
            Self::DisplayMode => "display-mode",
            Self::DynamicRange => "dynamic-range",
            Self::EnvironmentBlending => "environment-blending",
            Self::ForcedColors => "forced-colors",
            Self::Grid => "grid",
            Self::HorizontalViewportSegments => "horizontal-viewport-segments",
            Self::Hover => "hover",
            Self::InvertedColors => "inverted-colors",
            Self::Monochrome => "monochrome",
            Self::NavControls => "nav-controls",
            Self::OverflowBlock => "overflow-block",
            Self::OverflowInline => "overflow-inline",
            Self::Pointer => "pointer",
            Self::PrefersColorScheme => "prefers-color-scheme",
            Self::PrefersContrast => "prefers-contrast",
            Self::PrefersReducedData => "prefers-reduced-data",
            Self::PrefersReducedMotion => "prefers-reduced-motion",
            Self::PrefersReducedTransparency => "prefers-reduced-transparency",
            Self::Scan => "scan",
            Self::Scripting => "scripting",
            Self::Update => "update",
            Self::VerticalViewportSegments => "vertical-viewport-segments",
            Self::VideoColorGamut => "video-color-gamut",
            Self::VideoDynamicRange => "video-dynamic-range",
        }
    }

    // https://drafts.csswg.org/mediaqueries-5/#mq-ranges
    #[must_use]
    pub fn is_range(self) -> bool {
        matches!(
            self,
            Self::Color
                | Self::ColorIndex
                | Self::HorizontalViewportSegments
                | Self::Monochrome
                | Self::VerticalViewportSegments
        )
    }

    // https://drafts.csswg.org/mediaqueries-5/#descdef-media-grid
    #[must_use]
    pub fn is_numeric(self) -> bool {
        self.is_range() || self == Self::Grid
    }

    // https://drafts.csswg.org/mediaqueries-5/#media-descriptor-table
    #[must_use]
    pub fn keywords(self) -> Option<&'static [MediaKeyword]> {
        Some(match self {
            Self::AnyHover | Self::Hover => &[MediaKeyword::None, MediaKeyword::Hover],
            Self::AnyPointer | Self::Pointer => {
                &[MediaKeyword::None, MediaKeyword::Coarse, MediaKeyword::Fine]
            }
            Self::ColorGamut | Self::VideoColorGamut => {
                &[MediaKeyword::Srgb, MediaKeyword::P3, MediaKeyword::Rec2020]
            }
            Self::DisplayMode => &[
                MediaKeyword::Fullscreen,
                MediaKeyword::Standalone,
                MediaKeyword::MinimalUi,
                MediaKeyword::Browser,
                MediaKeyword::PictureInPicture,
            ],
            Self::DynamicRange | Self::VideoDynamicRange => {
                &[MediaKeyword::Standard, MediaKeyword::High]
            }
            Self::EnvironmentBlending => &[
                MediaKeyword::Opaque,
                MediaKeyword::Additive,
                MediaKeyword::Subtractive,
            ],
            Self::ForcedColors => &[MediaKeyword::None, MediaKeyword::Active],
            Self::InvertedColors => &[MediaKeyword::None, MediaKeyword::Inverted],
            Self::NavControls => &[MediaKeyword::None, MediaKeyword::Back],
            Self::OverflowBlock => &[
                MediaKeyword::None,
                MediaKeyword::Scroll,
                MediaKeyword::OptionalPaged,
                MediaKeyword::Paged,
            ],
            Self::OverflowInline => &[MediaKeyword::None, MediaKeyword::Scroll],
            Self::PrefersColorScheme => &[MediaKeyword::Light, MediaKeyword::Dark],
            Self::PrefersContrast => &[
                MediaKeyword::NoPreference,
                MediaKeyword::More,
                MediaKeyword::Less,
                MediaKeyword::Custom,
            ],
            Self::PrefersReducedData
            | Self::PrefersReducedMotion
            | Self::PrefersReducedTransparency => {
                &[MediaKeyword::NoPreference, MediaKeyword::Reduce]
            }
            Self::Scan => &[MediaKeyword::Interlace, MediaKeyword::Progressive],
            Self::Scripting => &[
                MediaKeyword::None,
                MediaKeyword::InitialOnly,
                MediaKeyword::Enabled,
            ],
            Self::Update => &[MediaKeyword::None, MediaKeyword::Slow, MediaKeyword::Fast],
            Self::Color
            | Self::ColorIndex
            | Self::Grid
            | Self::HorizontalViewportSegments
            | Self::Monochrome
            | Self::VerticalViewportSegments => return None,
        })
    }

    // https://w3c.github.io/webdriver-bidi/#command-emulation-setMediaFeaturesOverride
    #[must_use]
    pub fn keyword_value(self, name: &str) -> Option<MediaFeatureValue> {
        let keyword = MediaKeyword::parse(name)?;
        self.keywords()?
            .contains(&keyword)
            .then_some(MediaFeatureValue::Keyword(keyword))
    }

    // https://w3c.github.io/webdriver-bidi/#command-emulation-setMediaFeaturesOverride
    #[must_use]
    pub fn integer_value(self, number: u64) -> Option<MediaFeatureValue> {
        if !self.is_numeric() {
            return None;
        }
        if self == Self::Grid && number > 1 {
            return None;
        }
        Some(MediaFeatureValue::Integer(number))
    }
}

impl Serialize for MediaFeature {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for MediaFeature {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        Self::parse(&name).ok_or_else(|| serde::de::Error::custom("unknown media feature"))
    }
}

// https://w3c.github.io/webdriver-bidi/#command-emulation-setMediaFeaturesOverride
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaKeyword {
    Active,
    Additive,
    Back,
    Browser,
    Coarse,
    Custom,
    Dark,
    Enabled,
    Fast,
    Fine,
    Fullscreen,
    High,
    Hover,
    InitialOnly,
    Interlace,
    Inverted,
    Less,
    Light,
    MinimalUi,
    More,
    NoPreference,
    None,
    Opaque,
    OptionalPaged,
    P3,
    Paged,
    PictureInPicture,
    Progressive,
    Rec2020,
    Reduce,
    Scroll,
    Slow,
    Srgb,
    Standalone,
    Standard,
    Subtractive,
}

impl MediaKeyword {
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "active" => Self::Active,
            "additive" => Self::Additive,
            "back" => Self::Back,
            "browser" => Self::Browser,
            "coarse" => Self::Coarse,
            "custom" => Self::Custom,
            "dark" => Self::Dark,
            "enabled" => Self::Enabled,
            "fast" => Self::Fast,
            "fine" => Self::Fine,
            "fullscreen" => Self::Fullscreen,
            "high" => Self::High,
            "hover" => Self::Hover,
            "initial-only" => Self::InitialOnly,
            "interlace" => Self::Interlace,
            "inverted" => Self::Inverted,
            "less" => Self::Less,
            "light" => Self::Light,
            "minimal-ui" => Self::MinimalUi,
            "more" => Self::More,
            "no-preference" => Self::NoPreference,
            "none" => Self::None,
            "opaque" => Self::Opaque,
            "optional-paged" => Self::OptionalPaged,
            "p3" => Self::P3,
            "paged" => Self::Paged,
            "picture-in-picture" => Self::PictureInPicture,
            "progressive" => Self::Progressive,
            "rec2020" => Self::Rec2020,
            "reduce" => Self::Reduce,
            "scroll" => Self::Scroll,
            "slow" => Self::Slow,
            "srgb" => Self::Srgb,
            "standalone" => Self::Standalone,
            "standard" => Self::Standard,
            "subtractive" => Self::Subtractive,
            _ => return None,
        })
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Additive => "additive",
            Self::Back => "back",
            Self::Browser => "browser",
            Self::Coarse => "coarse",
            Self::Custom => "custom",
            Self::Dark => "dark",
            Self::Enabled => "enabled",
            Self::Fast => "fast",
            Self::Fine => "fine",
            Self::Fullscreen => "fullscreen",
            Self::High => "high",
            Self::Hover => "hover",
            Self::InitialOnly => "initial-only",
            Self::Interlace => "interlace",
            Self::Inverted => "inverted",
            Self::Less => "less",
            Self::Light => "light",
            Self::MinimalUi => "minimal-ui",
            Self::More => "more",
            Self::NoPreference => "no-preference",
            Self::None => "none",
            Self::Opaque => "opaque",
            Self::OptionalPaged => "optional-paged",
            Self::P3 => "p3",
            Self::Paged => "paged",
            Self::PictureInPicture => "picture-in-picture",
            Self::Progressive => "progressive",
            Self::Rec2020 => "rec2020",
            Self::Reduce => "reduce",
            Self::Scroll => "scroll",
            Self::Slow => "slow",
            Self::Srgb => "srgb",
            Self::Standalone => "standalone",
            Self::Standard => "standard",
            Self::Subtractive => "subtractive",
        }
    }

    // https://drafts.csswg.org/mediaqueries-5/#mq-boolean-context
    #[must_use]
    pub fn is_false_in_boolean_context(self) -> bool {
        matches!(self, Self::None | Self::NoPreference)
    }
}

impl Serialize for MediaKeyword {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for MediaKeyword {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        Self::parse(&name).ok_or_else(|| serde::de::Error::custom("unknown media keyword"))
    }
}

// https://w3c.github.io/webdriver-bidi/#command-emulation-setMediaFeaturesOverride
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MediaFeatureValue {
    Keyword(MediaKeyword),
    Integer(u64),
}

// https://drafts.csswg.org/mediaqueries-5/#evaluating
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaMatch {
    Matched,
    Unmatched,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RangePrefix {
    Min,
    Max,
}

impl crate::protocol::Emulation {
    // https://drafts.csswg.org/mediaqueries-5/#evaluating
    #[must_use]
    pub fn match_media_feature(&self, name: &str, value: &str) -> Option<MediaMatch> {
        let (prefix, feature) = match name
            .strip_prefix("min-")
            .map(|rest| (RangePrefix::Min, rest))
            .or_else(|| {
                name.strip_prefix("max-")
                    .map(|rest| (RangePrefix::Max, rest))
            }) {
            Some((prefix, rest)) => (Some(prefix), MediaFeature::parse(rest)?),
            None => (None, MediaFeature::parse(name)?),
        };
        let forced = self.media_features.get(&feature)?;
        // https://drafts.csswg.org/mediaqueries-5/#mq-min-max
        if prefix.is_some() && !feature.is_range() {
            return Some(MediaMatch::Unknown);
        }
        Some(match *forced {
            MediaFeatureValue::Integer(forced) => {
                if value.is_empty() {
                    if prefix.is_some() {
                        MediaMatch::Unknown
                    } else {
                        boolean(forced != 0)
                    }
                } else {
                    let Some(asked) = parse_integer(value) else {
                        return Some(MediaMatch::Unknown);
                    };
                    // https://drafts.csswg.org/mediaqueries-5/#descdef-media-grid
                    if feature == MediaFeature::Grid && asked > 1 {
                        return Some(MediaMatch::Unknown);
                    }
                    let matched = match prefix {
                        Some(RangePrefix::Min) => forced >= asked,
                        Some(RangePrefix::Max) => forced <= asked,
                        None => forced == asked,
                    };
                    boolean(matched)
                }
            }
            MediaFeatureValue::Keyword(forced) => {
                if value.is_empty() {
                    // https://drafts.csswg.org/mediaqueries-5/#mq-boolean-context
                    boolean(!forced.is_false_in_boolean_context())
                } else {
                    match MediaKeyword::parse(value) {
                        Some(asked)
                            if feature
                                .keywords()
                                .is_some_and(|keywords| keywords.contains(&asked)) =>
                        {
                            boolean(asked == forced)
                        }
                        _ => MediaMatch::Unknown,
                    }
                }
            }
        })
    }
}

fn boolean(value: bool) -> MediaMatch {
    if value {
        MediaMatch::Matched
    } else {
        MediaMatch::Unmatched
    }
}

#[must_use]
fn parse_integer(value: &str) -> Option<u64> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::{MediaFeature, MediaFeatureValue, MediaKeyword, MediaMatch};
    use crate::protocol::Emulation;

    fn keyword(value: MediaKeyword) -> MediaFeatureValue {
        MediaFeatureValue::Keyword(value)
    }

    fn emulation(features: &[(MediaFeature, MediaFeatureValue)]) -> Emulation {
        Emulation {
            media_features: features.iter().copied().collect(),
            ..Emulation::default()
        }
    }

    // https://w3c.github.io/webdriver-bidi/#command-emulation-setMediaFeaturesOverride
    #[test]
    fn every_spec_media_feature_parses_from_its_wire_name() {
        assert_eq!(MediaFeature::ALL.len(), 29);
        for feature in MediaFeature::ALL {
            assert_eq!(MediaFeature::parse(feature.as_str()), Some(feature));
        }
        assert_eq!(MediaFeature::parse("weight"), None);
        assert_eq!(MediaFeature::parse(""), None);
    }

    // https://w3c.github.io/webdriver-bidi/#command-emulation-setMediaFeaturesOverride
    #[test]
    fn feature_values_are_validated_against_the_feature() {
        assert_eq!(
            MediaFeature::Hover.keyword_value("hover"),
            Some(keyword(MediaKeyword::Hover))
        );
        assert_eq!(MediaFeature::Hover.keyword_value("dark"), None);
        assert_eq!(MediaFeature::Hover.keyword_value("Hover"), None);
        assert_eq!(MediaFeature::Hover.integer_value(1), None);
        assert_eq!(
            MediaFeature::PrefersColorScheme.keyword_value("dark"),
            Some(keyword(MediaKeyword::Dark))
        );
        assert_eq!(
            MediaFeature::Color.integer_value(8),
            Some(MediaFeatureValue::Integer(8))
        );
        assert_eq!(MediaFeature::Color.keyword_value("srgb"), None);
        assert_eq!(
            MediaFeature::Grid.integer_value(1),
            Some(MediaFeatureValue::Integer(1))
        );
        assert_eq!(MediaFeature::Grid.integer_value(2), None);
    }

    // https://drafts.csswg.org/mediaqueries-5/#mq-boolean-context
    #[test]
    fn keyword_queries_match_exactly_and_in_boolean_context() {
        let reduce = emulation(&[(
            MediaFeature::PrefersReducedMotion,
            keyword(MediaKeyword::Reduce),
        )]);
        assert_eq!(
            reduce.match_media_feature("prefers-reduced-motion", "reduce"),
            Some(MediaMatch::Matched)
        );
        assert_eq!(
            reduce.match_media_feature("prefers-reduced-motion", "no-preference"),
            Some(MediaMatch::Unmatched)
        );
        assert_eq!(
            reduce.match_media_feature("prefers-reduced-motion", ""),
            Some(MediaMatch::Matched)
        );
        assert_eq!(
            reduce.match_media_feature("prefers-reduced-motion", "bogus"),
            Some(MediaMatch::Unknown)
        );
        assert_eq!(
            reduce.match_media_feature("prefers-reduced-motion", "dark"),
            Some(MediaMatch::Unknown)
        );
        assert_eq!(
            reduce.match_media_feature("min-prefers-reduced-motion", "reduce"),
            Some(MediaMatch::Unknown)
        );

        let no_preference = emulation(&[(
            MediaFeature::PrefersReducedMotion,
            keyword(MediaKeyword::NoPreference),
        )]);
        assert_eq!(
            no_preference.match_media_feature("prefers-reduced-motion", ""),
            Some(MediaMatch::Unmatched)
        );
        let none = emulation(&[(MediaFeature::Hover, keyword(MediaKeyword::None))]);
        assert_eq!(
            none.match_media_feature("hover", ""),
            Some(MediaMatch::Unmatched)
        );
        assert_eq!(
            none.match_media_feature("hover", "hover"),
            Some(MediaMatch::Unmatched)
        );
        let pointer = emulation(&[(MediaFeature::Pointer, keyword(MediaKeyword::Fine))]);
        assert_eq!(
            pointer.match_media_feature("pointer", ""),
            Some(MediaMatch::Matched)
        );
        assert_eq!(
            pointer.match_media_feature("pointer", "coarse"),
            Some(MediaMatch::Unmatched)
        );
    }

    // https://drafts.csswg.org/mediaqueries-5/#mq-min-max
    #[test]
    fn integer_queries_compare_ranges_and_boolean_context() {
        let color = emulation(&[(MediaFeature::Color, MediaFeatureValue::Integer(8))]);
        assert_eq!(
            color.match_media_feature("color", "8"),
            Some(MediaMatch::Matched)
        );
        assert_eq!(
            color.match_media_feature("color", "4"),
            Some(MediaMatch::Unmatched)
        );
        assert_eq!(
            color.match_media_feature("min-color", "8"),
            Some(MediaMatch::Matched)
        );
        assert_eq!(
            color.match_media_feature("min-color", "9"),
            Some(MediaMatch::Unmatched)
        );
        assert_eq!(
            color.match_media_feature("max-color", "8"),
            Some(MediaMatch::Matched)
        );
        assert_eq!(
            color.match_media_feature("max-color", "7"),
            Some(MediaMatch::Unmatched)
        );
        assert_eq!(
            color.match_media_feature("color", ""),
            Some(MediaMatch::Matched)
        );
        assert_eq!(
            color.match_media_feature("min-color", ""),
            Some(MediaMatch::Unknown)
        );
        assert_eq!(
            color.match_media_feature("color", "dark"),
            Some(MediaMatch::Unknown)
        );
        assert_eq!(
            color.match_media_feature("color", "-1"),
            Some(MediaMatch::Unknown)
        );

        let zero = emulation(&[(MediaFeature::Color, MediaFeatureValue::Integer(0))]);
        assert_eq!(
            zero.match_media_feature("color", ""),
            Some(MediaMatch::Unmatched)
        );

        let grid = emulation(&[(MediaFeature::Grid, MediaFeatureValue::Integer(1))]);
        assert_eq!(
            grid.match_media_feature("grid", "1"),
            Some(MediaMatch::Matched)
        );
        assert_eq!(
            grid.match_media_feature("grid", "2"),
            Some(MediaMatch::Unknown)
        );
        assert_eq!(
            grid.match_media_feature("min-grid", "1"),
            Some(MediaMatch::Unknown)
        );
    }

    // https://drafts.csswg.org/mediaqueries-5/#error-handling
    #[test]
    fn unoverridden_features_are_left_to_the_builtin_handlers() {
        let emulation = Emulation::default();
        assert_eq!(emulation.match_media_feature("hover", "hover"), None);
        assert_eq!(emulation.match_media_feature("width", "100px"), None);
        assert_eq!(emulation.match_media_feature("min-color", "4"), None);
    }

    // https://w3c.github.io/webdriver-bidi/#command-emulation-setMediaFeaturesOverride
    #[test]
    fn media_features_round_trip_through_the_wire_format() {
        let emulation = emulation(&[
            (
                MediaFeature::PrefersReducedMotion,
                keyword(MediaKeyword::Reduce),
            ),
            (MediaFeature::Color, MediaFeatureValue::Integer(8)),
        ]);
        let encoded = postcard::to_allocvec(&emulation).expect("encode");
        let decoded: Emulation = postcard::from_bytes(&encoded).expect("decode through the parser");
        assert_eq!(decoded, emulation);
        assert!(serde_json::from_str::<MediaFeature>("\"weight\"").is_err());
    }
}
