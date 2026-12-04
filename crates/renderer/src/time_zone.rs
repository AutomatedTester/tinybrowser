use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard};

use crate::protocol::TimeZone;

// https://tc39.es/ecma262/#sec-local-time-zone-adjustment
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
