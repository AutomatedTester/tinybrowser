use logging::{FlushOutcome, Level, Sink};

use crate::bindings::tinybrowser::browser::host;
use crate::bindings::tinybrowser::browser::types::LogLevel;

pub(crate) struct HostLogSink;

impl HostLogSink {
    pub(crate) const fn new() -> Self {
        Self
    }
}

fn log_level(level: Level) -> LogLevel {
    match level {
        Level::Error => LogLevel::Error,
        Level::Warn => LogLevel::Warn,
        Level::Info => LogLevel::Info,
        Level::Debug => LogLevel::Debug,
        Level::Trace => LogLevel::Trace,
    }
}

impl Sink for HostLogSink {
    fn emit(&self, level: Level, line: String) {
        let message = line.strip_suffix('\n').unwrap_or(&line);
        host::log(log_level(level), message);
    }

    fn emit_crash(&self, level: Level, line: &str) {
        let message = line.strip_suffix('\n').unwrap_or(line);
        host::log(log_level(level), message);
    }

    fn flush(&self) -> FlushOutcome {
        FlushOutcome::Flushed
    }
}
