use std::future::Future;
use std::io;
use std::pin::Pin;
use std::process::Stdio;

use tokio::io::AsyncBufReadExt;
use tokio::process::{Child, Command};
use tokio::sync::watch;

use crate::carrier::{RendererCarrier, RendererLink};
use crate::child::RendererSandbox;

const MAX_STDERR_LINE_BYTES: usize = 16 * 1024;

pub(crate) struct ProcessCarrier {
    sandbox: RendererSandbox,
}

impl ProcessCarrier {
    pub(crate) fn new(sandbox: RendererSandbox) -> Self {
        if sandbox == RendererSandbox::Disabled {
            logging::warn!(
                target: "browser::sandbox",
                "renderer OS sandbox disabled via --no-sandbox"
            );
        }
        Self { sandbox }
    }
}

impl RendererCarrier for ProcessCarrier {
    fn renderer_limit(&self) -> usize {
        renderer_process_limit()
    }

    fn spawn(
        &self,
        kill: watch::Receiver<bool>,
    ) -> Pin<Box<dyn Future<Output = io::Result<RendererLink>> + Send + '_>> {
        let sandbox = self.sandbox;
        Box::pin(async move {
            let SpawnedRenderer {
                mut child,
                reader,
                writer,
                #[cfg(windows)]
                job,
            } = spawn_transport(sandbox)?;
            let Some(stderr) = child.stderr.take() else {
                let _ = child.start_kill();
                return Err(io::Error::other("renderer stderr missing"));
            };
            let stderr_task = tokio::spawn(forward_stderr(stderr));
            let _reaper = tokio::spawn(child_task(
                child,
                kill,
                #[cfg(windows)]
                job,
            ));
            Ok(RendererLink {
                reader,
                writer,
                tasks: vec![stderr_task],
            })
        })
    }
}

async fn read_bounded_line<R: tokio::io::AsyncBufRead + Unpin>(
    reader: &mut R,
    out: &mut Vec<u8>,
) -> io::Result<Option<bool>> {
    out.clear();
    let mut saw_any = false;
    let mut truncated = false;
    loop {
        let available = reader.fill_buf().await?;
        if available.is_empty() {
            return Ok(saw_any.then_some(truncated));
        }
        saw_any = true;
        let newline = available.iter().position(|&b| b == b'\n');
        let take = newline.map_or(available.len(), |pos| pos + 1);
        let remaining = MAX_STDERR_LINE_BYTES.saturating_sub(out.len());
        let copy = take.min(remaining);
        out.extend_from_slice(&available[..copy]);
        if take > copy {
            truncated = true;
        }
        reader.consume(take);
        if newline.is_some() {
            return Ok(Some(truncated));
        }
    }
}

async fn forward_stderr(stderr: tokio::process::ChildStderr) {
    let mut reader = tokio::io::BufReader::new(stderr);
    let mut bytes = Vec::new();
    while let Ok(Some(truncated)) = read_bounded_line(&mut reader, &mut bytes).await {
        let text = String::from_utf8_lossy(&bytes);
        if truncated {
            logging::log_forwarded(&format!("{text} [truncated]\n"));
        } else {
            logging::log_forwarded(&text);
        }
    }
}

struct SpawnedRenderer {
    child: Child,
    reader: Box<dyn tokio::io::AsyncRead + Send + Unpin>,
    writer: Box<dyn tokio::io::AsyncWrite + Send + Unpin>,
    #[cfg(windows)]
    job: Option<crate::child::sandbox::ProcessJob>,
}

#[cfg(unix)]
fn spawn_transport(sandbox: RendererSandbox) -> io::Result<SpawnedRenderer> {
    let mut command = renderer_command(sandbox)?;
    let (host, child_end) = std::os::unix::net::UnixStream::pair()?;
    command
        .stdin(Stdio::from(std::os::fd::OwnedFd::from(child_end)))
        .stdout(Stdio::null());
    let child = command.spawn()?;
    let writer_std = host.try_clone()?;
    host.set_nonblocking(true)?;
    writer_std.set_nonblocking(true)?;
    let reader = tokio::net::UnixStream::from_std(host)?;
    let writer = tokio::net::UnixStream::from_std(writer_std)?;
    Ok(SpawnedRenderer {
        child,
        reader: Box::new(reader),
        writer: Box::new(writer),
    })
}

#[cfg(not(unix))]
fn spawn_transport(sandbox: RendererSandbox) -> io::Result<SpawnedRenderer> {
    let mut command = renderer_command(sandbox)?;
    command.stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut child = command.spawn()?;
    #[cfg(windows)]
    let job = match child
        .raw_handle()
        .ok_or_else(|| io::Error::other("renderer process handle missing"))
        .and_then(|handle| crate::child::sandbox::ProcessJob::assign(handle, sandbox))
    {
        Ok(job) => Some(job),
        Err(error) => {
            let _ = child.start_kill();
            return Err(error);
        }
    };
    let Some(stdin) = child.stdin.take() else {
        let _ = child.start_kill();
        return Err(io::Error::other("renderer stdin missing"));
    };
    let Some(stdout) = child.stdout.take() else {
        let _ = child.start_kill();
        return Err(io::Error::other("renderer stdout missing"));
    };
    Ok(SpawnedRenderer {
        child,
        reader: Box::new(stdout),
        writer: Box::new(stdin),
        #[cfg(windows)]
        job,
    })
}

fn renderer_command(sandbox: RendererSandbox) -> io::Result<Command> {
    let mut command = Command::new(std::env::current_exe()?);
    command.arg("--renderer");
    match sandbox {
        RendererSandbox::Enabled => {}
        RendererSandbox::Disabled => {
            command.arg("--no-sandbox");
        }
    }
    command
        .env_clear()
        .env("TINYBROWSER_LOG", logging::level().as_str())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    command.process_group(0);
    #[cfg(target_os = "linux")]
    {
        static LINUX_FONT_DIRS: std::sync::OnceLock<Option<std::ffi::OsString>> =
            std::sync::OnceLock::new();
        if let Some(joined) = LINUX_FONT_DIRS.get_or_init(|| {
            let dirs = renderer::linux_system_font_dirs();
            if dirs.is_empty() {
                None
            } else {
                std::env::join_paths(dirs).ok()
            }
        }) {
            command.env("TINYBROWSER_FONT_DIRS", joined);
        }
    }
    for key in [
        "FONTCONFIG_FILE",
        "FONTCONFIG_PATH",
        "XDG_DATA_DIRS",
        "LANG",
        "LC_ALL",
        "TZ",
        "SYSTEMROOT",
    ] {
        if let Ok(value) = std::env::var(key) {
            command.env(key, value);
        }
    }
    Ok(command)
}

async fn child_task(
    mut child: Child,
    mut kill: watch::Receiver<bool>,
    #[cfg(windows)] _job: Option<crate::child::sandbox::ProcessJob>,
) {
    if *kill.borrow() {
        let _ = child.start_kill();
        let _ = child.wait().await;
        return;
    }
    tokio::select! {
        _ = kill.changed() => {
            let _ = child.start_kill();
            let _ = child.wait().await;
        }
        status = child.wait() => match status {
            Ok(status) if status.success() => {}
            Ok(status) => {
                logging::error!(target: "browser::link", "renderer exited: {status}");
            }
            Err(error) => {
                logging::error!(target: "browser::link", "renderer wait failed: {error}");
            }
        },
    }
}

fn renderer_process_limit() -> usize {
    if let Some(limit) = std::env::var_os("TINYBROWSER_RENDERER_PROCESS_LIMIT")
        .and_then(|value| value.to_str()?.parse::<usize>().ok())
        .filter(|limit| *limit > 0)
    {
        return limit;
    }
    if let Some(available_kib) = system_memory_kib() {
        return (available_kib / (64 * 1024)).clamp(1, 128);
    }
    std::thread::available_parallelism()
        .map_or(1, std::num::NonZeroUsize::get)
        .saturating_mul(2)
        .clamp(1, 128)
}

fn system_memory_kib() -> Option<usize> {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        let text = std::fs::read_to_string("/proc/meminfo").ok()?;
        parse_meminfo_kib(&text, "MemAvailable:").or_else(|| parse_meminfo_kib(&text, "MemTotal:"))
    }
    #[cfg(target_os = "macos")]
    {
        let output = std::process::Command::new("sysctl")
            .args(["-n", "hw.memsize"])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let bytes = std::str::from_utf8(&output.stdout)
            .ok()?
            .trim()
            .parse::<u64>()
            .ok()?;
        usize::try_from(bytes / 1024).ok()
    }
    #[cfg(not(any(target_os = "linux", target_os = "android", target_os = "macos")))]
    {
        None
    }
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn parse_meminfo_kib(text: &str, prefix: &str) -> Option<usize> {
    text.lines().find_map(|line| {
        line.strip_prefix(prefix)?
            .split_whitespace()
            .next()?
            .parse::<usize>()
            .ok()
    })
}

#[cfg(test)]
mod tests {
    use super::MAX_STDERR_LINE_BYTES;
    use super::read_bounded_line;

    #[tokio::test]
    async fn read_bounded_line_caps_unbounded_stderr_and_recovers() {
        let mut input = vec![b'a'; MAX_STDERR_LINE_BYTES + 4096];
        input.push(b'\n');
        input.extend_from_slice(b"next line\n");
        let mut reader = tokio::io::BufReader::new(std::io::Cursor::new(input));
        let mut buf = Vec::new();
        assert_eq!(
            read_bounded_line(&mut reader, &mut buf)
                .await
                .expect("first line"),
            Some(true)
        );
        assert_eq!(buf.len(), MAX_STDERR_LINE_BYTES);
        assert_eq!(
            read_bounded_line(&mut reader, &mut buf)
                .await
                .expect("second line"),
            Some(false)
        );
        assert_eq!(buf, b"next line\n");
        assert_eq!(
            read_bounded_line(&mut reader, &mut buf).await.expect("eof"),
            None
        );
    }
}
