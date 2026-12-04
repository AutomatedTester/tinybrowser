use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidTimeZone;

impl fmt::Display for InvalidTimeZone {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("invalid IANA time zone")
    }
}

impl std::error::Error for InvalidTimeZone {}

#[derive(Clone, Debug)]
pub struct TimeZoneId {
    name: String,
    zone: jiff::tz::TimeZone,
}

impl TimeZoneId {
    // https://tc39.es/ecma262/#sec-systemtimezoneidentifier
    pub fn parse(name: &str) -> Result<Self, InvalidTimeZone> {
        let zone = jiff::tz::TimeZone::get(name).map_err(|_| InvalidTimeZone)?;
        let canonical = zone.iana_name().ok_or(InvalidTimeZone)?;
        Ok(Self {
            name: canonical.to_owned(),
            zone,
        })
    }

    // https://tc39.es/ecma262/#sec-systemtimezoneidentifier
    #[must_use]
    pub fn host() -> Self {
        if let Ok(value) = std::env::var("TZ") {
            let name = value.strip_prefix(':').unwrap_or(&value);
            if let Ok(id) = Self::parse(name) {
                return id;
            }
        }
        match jiff::tz::TimeZone::try_system() {
            Ok(zone) => {
                let name = zone
                    .iana_name()
                    .map(str::to_owned)
                    .or_else(|| {
                        std::env::var("TZ").ok().filter(|value| {
                            !value.is_empty()
                                && !value.strip_prefix(':').unwrap_or(value).contains('/')
                        })
                    })
                    .unwrap_or_else(|| "UTC".to_owned());
                Self { name, zone }
            }
            Err(_) => Self::utc(),
        }
    }

    #[must_use]
    pub fn utc() -> Self {
        Self {
            name: "UTC".to_owned(),
            zone: jiff::tz::TimeZone::UTC,
        }
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.name
    }

    fn zone(&self) -> &jiff::tz::TimeZone {
        &self.zone
    }
}

impl PartialEq for TimeZoneId {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Eq for TimeZoneId {}

impl Hash for TimeZoneId {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.hash(state);
    }
}

impl TryFrom<String> for TimeZoneId {
    type Error = InvalidTimeZone;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

impl From<TimeZoneId> for String {
    fn from(value: TimeZoneId) -> Self {
        value.name
    }
}

impl Serialize for TimeZoneId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.name)
    }
}

impl<'de> Deserialize<'de> for TimeZoneId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        Self::parse(&name).map_err(serde::de::Error::custom)
    }
}

#[derive(Clone)]
pub struct TimeZone {
    id: TimeZoneId,
}

impl TimeZone {
    // https://tc39.es/ecma262/#sec-local-time-zone-adjustment
    #[must_use]
    pub fn parse(id: TimeZoneId) -> Self {
        Self { id }
    }

    // https://tc39.es/ecma262/#sec-systemtimezoneidentifier
    #[must_use]
    pub fn host() -> Self {
        Self::parse(TimeZoneId::host())
    }

    #[must_use]
    pub fn id(&self) -> &TimeZoneId {
        &self.id
    }

    // https://tc39.es/ecma262/#sec-local-time-zone-adjustment
    #[must_use]
    pub fn offset_seconds(&self, epoch_ms: i64) -> i32 {
        let timestamp = jiff::Timestamp::from_millisecond(epoch_ms).unwrap_or({
            if epoch_ms < 0 {
                jiff::Timestamp::MIN
            } else {
                jiff::Timestamp::MAX
            }
        });
        self.id.zone().to_offset(timestamp).seconds()
    }
}

pub(crate) type TimeZoneCell = Arc<RwLock<TimeZone>>;

pub(crate) fn time_zone_cell(zone: TimeZone) -> TimeZoneCell {
    Arc::new(RwLock::new(zone))
}

pub(crate) fn read_time_zone(cell: &TimeZoneCell) -> RwLockReadGuard<'_, TimeZone> {
    cell.read().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) fn write_time_zone(cell: &TimeZoneCell, zone: TimeZone) {
    *cell.write().unwrap_or_else(PoisonError::into_inner) = zone;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_canonicalizes_iana_names() {
        let id = TimeZoneId::parse("asia/jakarta").expect("iana zone");
        assert_eq!(id.as_str(), "Asia/Jakarta");
        assert!(TimeZoneId::parse("Mars/Olympus").is_err());
    }

    #[test]
    fn offsets_follow_the_zone_rules_per_instant() {
        let zone = TimeZone::parse(TimeZoneId::parse("Asia/Jakarta").expect("iana zone"));
        assert_eq!(zone.offset_seconds(0), 7 * 3600);

        let new_york = TimeZone::parse(TimeZoneId::parse("America/New_York").expect("iana zone"));
        assert_eq!(new_york.offset_seconds(0), -5 * 3600);
        assert_eq!(new_york.offset_seconds(1_719_792_000_000), -4 * 3600);
    }

    #[test]
    fn offsets_clamp_date_extremes() {
        let zone = TimeZone::parse(TimeZoneId::parse("Asia/Jakarta").expect("iana zone"));
        assert_eq!(zone.offset_seconds(i64::MAX), 7 * 3600);
        assert_eq!(zone.offset_seconds(i64::MIN), 7 * 3600 + 7 * 60 + 12);
    }

    #[test]
    fn host_zone_is_a_resolved_iana_zone() {
        let zone = TimeZone::host();
        assert!(TimeZoneId::parse(zone.id().as_str()).is_ok());
    }

    #[test]
    fn wire_names_must_resolve() {
        let id: TimeZoneId = serde_json::from_str("\"Asia/Jakarta\"").expect("valid zone");
        assert_eq!(id.as_str(), "Asia/Jakarta");
        assert!(serde_json::from_str::<TimeZoneId>("\"Mars/Olympus\"").is_err());
    }
}
