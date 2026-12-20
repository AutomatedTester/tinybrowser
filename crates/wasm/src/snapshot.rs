use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use browser::{Browser, BrowserHandle};
use logging::Level;

use crate::bindings::exports::tinybrowser::browser::engine::{
    BuildFingerprintMismatch, ClockRestorePolicy, FormatVersionMismatch, InFlightIoCounts,
    InFlightIoPolicy, OpenResourcesCounts, PrepareSnapshotOptions, RestoreSnapshotOptions,
    RngRestorePolicy, SnapshotError, SnapshotManifest, SnapshotMode,
};
use crate::exchange::lock;
use crate::host_files::HostFiles;
use crate::host_transport::HostTransport;
use crate::runtime;

include!(concat!(env!("OUT_DIR"), "/snapshot_build.rs"));

pub(crate) const SNAPSHOT_FORMAT_VERSION: u32 = 1;

pub(crate) struct OpenResources {
    user_contexts: AtomicU32,
    tabs: AtomicU32,
    cdp_sessions: AtomicU32,
    webdriver_sessions: AtomicU32,
}

impl OpenResources {
    pub(crate) fn new() -> Self {
        Self {
            user_contexts: AtomicU32::new(0),
            tabs: AtomicU32::new(0),
            cdp_sessions: AtomicU32::new(0),
            webdriver_sessions: AtomicU32::new(0),
        }
    }

    pub(crate) fn track_user_context(self: &Arc<Self>) -> ResourceGuard {
        self.user_contexts.fetch_add(1, Ordering::Relaxed);
        ResourceGuard {
            resources: Arc::clone(self),
            kind: ResourceKind::UserContext,
        }
    }

    pub(crate) fn track_tab(self: &Arc<Self>) -> ResourceGuard {
        self.tabs.fetch_add(1, Ordering::Relaxed);
        ResourceGuard {
            resources: Arc::clone(self),
            kind: ResourceKind::Tab,
        }
    }

    pub(crate) fn track_cdp_session(self: &Arc<Self>) -> ResourceGuard {
        self.cdp_sessions.fetch_add(1, Ordering::Relaxed);
        ResourceGuard {
            resources: Arc::clone(self),
            kind: ResourceKind::CdpSession,
        }
    }

    pub(crate) fn track_webdriver_session(self: &Arc<Self>) -> ResourceGuard {
        self.webdriver_sessions.fetch_add(1, Ordering::Relaxed);
        ResourceGuard {
            resources: Arc::clone(self),
            kind: ResourceKind::WebdriverSession,
        }
    }

    pub(crate) fn counts(&self) -> OpenResourcesCounts {
        OpenResourcesCounts {
            user_contexts: self.user_contexts.load(Ordering::Relaxed),
            tabs: self.tabs.load(Ordering::Relaxed),
            cdp_sessions: self.cdp_sessions.load(Ordering::Relaxed),
            webdriver_sessions: self.webdriver_sessions.load(Ordering::Relaxed),
        }
    }
}

enum ResourceKind {
    UserContext,
    Tab,
    CdpSession,
    WebdriverSession,
}

pub(crate) struct ResourceGuard {
    resources: Arc<OpenResources>,
    kind: ResourceKind,
}

impl Drop for ResourceGuard {
    fn drop(&mut self) {
        let counter = match self.kind {
            ResourceKind::UserContext => &self.resources.user_contexts,
            ResourceKind::Tab => &self.resources.tabs,
            ResourceKind::CdpSession => &self.resources.cdp_sessions,
            ResourceKind::WebdriverSession => &self.resources.webdriver_sessions,
        };
        counter.fetch_sub(1, Ordering::Relaxed);
    }
}

pub(crate) struct LiveBrowser {
    pub(crate) browser: Browser,
    pub(crate) handle: BrowserHandle,
    pub(crate) transport: Arc<HostTransport>,
    pub(crate) files: HostFiles,
    pub(crate) open_resources: Arc<OpenResources>,
    pub(crate) font_family_count: u32,
}

struct SnapshotRoot {
    format_version: u32,
    build_fingerprint: u64,
    live: LiveBrowser,
}

static SNAPSHOT_ROOT: Mutex<Option<SnapshotRoot>> = Mutex::new(None);

#[cfg(target_arch = "wasm32")]
fn linear_memory_bytes() -> u64 {
    (core::arch::wasm32::memory_size(0) as u64).saturating_mul(65_536)
}

#[cfg(not(target_arch = "wasm32"))]
fn linear_memory_bytes() -> u64 {
    0
}

fn has_open_resources(counts: &OpenResourcesCounts) -> bool {
    counts.user_contexts > 0
        || counts.tabs > 0
        || counts.cdp_sessions > 0
        || counts.webdriver_sessions > 0
}

fn has_in_flight_io(counts: &InFlightIoCounts) -> bool {
    counts.fetches > 0
        || counts.websockets > 0
        || counts.file_reads > 0
        || counts.extension_reads > 0
}

pub(crate) fn prepare(
    state: &Mutex<Option<LiveBrowser>>,
    options: PrepareSnapshotOptions,
) -> Result<SnapshotManifest, SnapshotError> {
    if options.mode != SnapshotMode::BootOnly {
        return Err(SnapshotError::Unsupported(
            "live snapshot mode is not supported yet; use boot-only".to_owned(),
        ));
    }
    if options.in_flight_io != InFlightIoPolicy::Refuse {
        return Err(SnapshotError::Unsupported(
            "cancel-all in-flight I/O policy is not supported yet; use refuse".to_owned(),
        ));
    }

    let _ = runtime::pump();

    let mut slot = lock(state);
    let Some(live) = slot.as_ref() else {
        return Err(SnapshotError::AlreadyFrozen);
    };

    let open_counts = live.open_resources.counts();
    if has_open_resources(&open_counts) {
        return Err(SnapshotError::OpenResources(open_counts));
    }

    let io_counts = InFlightIoCounts {
        fetches: live.transport.pending_fetch_count(),
        websockets: live.transport.open_websocket_count(),
        file_reads: live.files.pending_file_read_count(),
        extension_reads: live.files.pending_extension_read_count(),
    };
    if has_in_flight_io(&io_counts) {
        return Err(SnapshotError::InFlightIo(io_counts));
    }

    let extension_count = u32::try_from(live.handle.extensions().len()).unwrap_or(u32::MAX);
    let font_family_count = live.font_family_count;

    let live = slot.take().ok_or(SnapshotError::AlreadyFrozen)?;
    let mut root = lock(&SNAPSHOT_ROOT);
    *root = Some(SnapshotRoot {
        format_version: SNAPSHOT_FORMAT_VERSION,
        build_fingerprint: BUILD_FINGERPRINT,
        live,
    });
    drop(root);
    drop(slot);

    Ok(SnapshotManifest {
        format_version: SNAPSHOT_FORMAT_VERSION,
        build_fingerprint: BUILD_FINGERPRINT,
        mode: options.mode,
        memory_bytes: linear_memory_bytes(),
        extension_count,
        font_family_count,
    })
}

pub(crate) fn unfreeze(state: &Mutex<Option<LiveBrowser>>) -> Result<(), SnapshotError> {
    let mut slot = lock(state);
    if slot.is_some() {
        return Err(SnapshotError::NotFrozen);
    }
    let mut root = lock(&SNAPSHOT_ROOT);
    let Some(snapshot) = root.take() else {
        return Err(SnapshotError::NoSnapshotRoot);
    };
    *slot = Some(snapshot.live);
    Ok(())
}

pub(crate) fn restore(options: &RestoreSnapshotOptions) -> Result<LiveBrowser, SnapshotError> {
    if options.expected_format_version != SNAPSHOT_FORMAT_VERSION {
        return Err(SnapshotError::FormatVersionMismatch(
            FormatVersionMismatch {
                expected: options.expected_format_version,
                actual: SNAPSHOT_FORMAT_VERSION,
            },
        ));
    }
    if options.expected_build_fingerprint != BUILD_FINGERPRINT {
        return Err(SnapshotError::BuildMismatch(BuildFingerprintMismatch {
            expected: options.expected_build_fingerprint,
            actual: BUILD_FINGERPRINT,
        }));
    }
    if !matches!(options.clock, ClockRestorePolicy::RealTime) {
        return Err(SnapshotError::Unsupported(
            "deterministic clock restore is not supported yet; use real-time".to_owned(),
        ));
    }
    if !matches!(options.rng, RngRestorePolicy::HostEntropy) {
        return Err(SnapshotError::Unsupported(
            "deterministic-seed RNG restore is not supported yet; use host-entropy".to_owned(),
        ));
    }
    let parsed_level: Option<Level> = match options.log_level {
        Some(ref value) => Some(
            value
                .parse()
                .map_err(|error| SnapshotError::InvalidOption(format!("logLevel: {error}")))?,
        ),
        None => None,
    };

    let mut root = lock(&SNAPSHOT_ROOT);
    let Some(snapshot) = root.take() else {
        return Err(SnapshotError::NoSnapshotRoot);
    };
    if snapshot.format_version != SNAPSHOT_FORMAT_VERSION {
        return Err(SnapshotError::FormatVersionMismatch(
            FormatVersionMismatch {
                expected: SNAPSHOT_FORMAT_VERSION,
                actual: snapshot.format_version,
            },
        ));
    }
    if snapshot.build_fingerprint != BUILD_FINGERPRINT {
        return Err(SnapshotError::BuildMismatch(BuildFingerprintMismatch {
            expected: BUILD_FINGERPRINT,
            actual: snapshot.build_fingerprint,
        }));
    }
    if let Some(level) = parsed_level {
        logging::set_level(level);
    }
    Ok(snapshot.live)
}
