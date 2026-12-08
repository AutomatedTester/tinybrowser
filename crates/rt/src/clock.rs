// https://w3c.github.io/hr-time/#dfn-monotonic-clock

use std::fmt;
use std::sync::Arc;
use std::time::{Instant, SystemTime};

pub trait ClockSource: Send + Sync {
    fn wall(&self) -> SystemTime;
    fn monotonic(&self) -> Instant;
    fn is_manual(&self) -> bool;
}

impl<T: ClockSource + ?Sized> ClockSource for Arc<T> {
    fn wall(&self) -> SystemTime {
        (**self).wall()
    }

    fn monotonic(&self) -> Instant {
        (**self).monotonic()
    }

    fn is_manual(&self) -> bool {
        (**self).is_manual()
    }
}

#[derive(Clone)]
pub struct Clock(Arc<dyn ClockSource>);

impl Clock {
    #[must_use]
    pub fn new(source: impl ClockSource + 'static) -> Self {
        Self(Arc::new(source))
    }

    #[must_use]
    pub fn now(&self) -> SystemTime {
        self.0.wall()
    }

    #[must_use]
    pub fn monotonic(&self) -> Instant {
        self.0.monotonic()
    }

    #[must_use]
    pub fn is_manual(&self) -> bool {
        self.0.is_manual()
    }
}

impl Default for Clock {
    fn default() -> Self {
        Self(Arc::new(SystemClock))
    }
}

struct SystemClock;

impl ClockSource for SystemClock {
    fn wall(&self) -> SystemTime {
        SystemTime::now()
    }

    fn monotonic(&self) -> Instant {
        Instant::now()
    }

    fn is_manual(&self) -> bool {
        false
    }
}

impl fmt::Debug for Clock {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Clock")
    }
}
