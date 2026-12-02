use crate::fixture::Fixture;

fn run(fixture: &Fixture, args: &[&str]) -> std::process::Output {
    use std::process::Stdio;
    use std::time::{Duration, Instant};

    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_tinybrowser"))
        .args(args)
        .env("XDG_RUNTIME_DIR", fixture.runtime())
        .env("XDG_DATA_HOME", fixture.data())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn");
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if child.try_wait().expect("wait").is_some() {
            return child.wait_with_output().expect("output");
        }
        if Instant::now() >= deadline {
            child.kill().expect("kill");
            let output = child.wait_with_output().expect("output");
            panic!(
                "{args:?} did not exit within 10s; stderr: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn short_v_prints_the_version() {
    let fixture = Fixture::new("tinybrowser-version");
    let output = run(&fixture, &["-v"]);
    assert!(output.status.success());
    let out = String::from_utf8_lossy(&output.stdout);
    assert!(out.contains("tinybrowser"), "{out}");
    assert!(out.contains(env!("CARGO_PKG_VERSION")), "{out}");
}

#[test]
fn version_short_circuits_anywhere() {
    let fixture = Fixture::new("tinybrowser-version-global");
    for args in [
        &["daemon", "start", "--profile=default", "-v"][..],
        &["daemon", "-V"],
        &["extension", "--version"],
        &["--renderer", "--version"],
        &["daemon", "serve", "--port=0", "-V"],
        &["daemon", "stop", "-v"],
    ] {
        let output = run(&fixture, args);
        assert!(output.status.success(), "{args:?}");
        let out = String::from_utf8_lossy(&output.stdout);
        assert!(out.contains("tinybrowser"), "{args:?}: {out}");
        assert!(out.contains(env!("CARGO_PKG_VERSION")), "{args:?}: {out}");
    }
}

#[test]
fn bare_invocation_prints_help() {
    let fixture = Fixture::new("tinybrowser-bare-help");
    let output = run(&fixture, &[]);
    assert!(output.status.success());
    let out = String::from_utf8_lossy(&output.stdout);
    assert!(
        out.contains("Usage: tinybrowser <COMMAND> [OPTIONS]"),
        "{out}"
    );
}

#[test]
fn bare_daemon_prints_daemon_help() {
    let fixture = Fixture::new("tinybrowser-bare-daemon-help");
    let output = run(&fixture, &["daemon"]);
    assert!(output.status.success());
    let out = String::from_utf8_lossy(&output.stdout);
    assert!(
        out.contains("Usage: tinybrowser daemon <COMMAND> [OPTIONS]"),
        "{out}"
    );
    assert!(out.contains("start"), "{out}");
    assert!(out.contains("serve"), "{out}");
}

#[test]
fn flags_without_command_are_rejected() {
    let fixture = Fixture::new("tinybrowser-missing-cmd");
    let output = run(&fixture, &["--port=0"]);
    assert_eq!(output.status.code(), Some(2));
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(err.contains("missing command"), "{err}");

    let daemon_output = run(&fixture, &["daemon", "--port=0"]);
    assert_eq!(daemon_output.status.code(), Some(2));
    let daemon_err = String::from_utf8_lossy(&daemon_output.stderr);
    assert!(daemon_err.contains("missing subcommand"), "{daemon_err}");
}

#[test]
fn rejects_unknown_log_level() {
    let fixture = Fixture::new("tinybrowser-log-level");
    let output = run(&fixture, &["daemon", "serve", "--log-level=noisy"]);
    assert_eq!(output.status.code(), Some(2));
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(err.contains("unknown log level"), "{err}");
}

#[test]
fn help_documents_root_and_subcommands() {
    let fixture = Fixture::new("tinybrowser-help");
    for flag in ["--help", "-h"] {
        let root = run(&fixture, &[flag]);
        assert!(root.status.success(), "{flag}");
        let out = String::from_utf8_lossy(&root.stdout);
        assert!(
            out.contains("Usage: tinybrowser <COMMAND> [OPTIONS]"),
            "{out}"
        );
        assert!(out.contains("Commands:"), "{out}");
        assert!(
            out.contains("\n  daemon     Manage the profile-locked browser daemon"),
            "{out}"
        );
        assert!(
            out.contains("\n  extension  Manage web extensions from the Chrome Web Store"),
            "{out}"
        );
        assert!(out.contains("Workflow:"), "{out}");
        assert!(out.contains("tinybrowser daemon start"), "{out}");
        assert!(out.contains("--renderer"), "{out}");

        let daemon = run(&fixture, &["daemon", flag]);
        assert!(daemon.status.success(), "daemon {flag}");
        let daemon_out = String::from_utf8_lossy(&daemon.stdout);
        assert!(
            daemon_out.contains("Usage: tinybrowser daemon <COMMAND> [OPTIONS]"),
            "{daemon_out}"
        );
        assert!(
            daemon_out.contains(
                "\n  start   Start the browser daemon in the background and wait until ready"
            ),
            "{daemon_out}"
        );
        assert!(
            daemon_out.contains(
                "\n  status  Report daemon status and endpoint as JSON (exits 1 when stopped)"
            ),
            "{daemon_out}"
        );
        assert!(
            daemon_out.contains("\n  stop    Gracefully stop the running daemon for a profile"),
            "{daemon_out}"
        );
        assert!(
            daemon_out.contains(
                "\n  serve   Run the browser daemon in the foreground (for supervisors / containers)"
            ),
            "{daemon_out}"
        );
        assert!(
            daemon_out.contains("Endpoints (http://127.0.0.1:<port>):"),
            "{daemon_out}"
        );
        assert!(daemon_out.contains("daemon.json"), "{daemon_out}");

        let start = run(&fixture, &["daemon", "start", flag]);
        assert!(start.status.success(), "daemon start {flag}");
        let start_out = String::from_utf8_lossy(&start.stdout);
        assert!(
            start_out.contains("Usage: tinybrowser daemon start [OPTIONS]"),
            "{start_out}"
        );
        assert!(start_out.contains("--port <PORT>"), "{start_out}");
        assert!(start_out.contains("--profile <NAME>"), "{start_out}");
        assert!(start_out.contains("--no-sandbox"), "{start_out}");

        let status = run(&fixture, &["daemon", "status", flag]);
        assert!(status.status.success(), "daemon status {flag}");
        let status_out = String::from_utf8_lossy(&status.stdout);
        assert!(
            status_out.contains("Usage: tinybrowser daemon status [OPTIONS]"),
            "{status_out}"
        );
        assert!(status_out.contains("--profile <NAME>"), "{status_out}");
        assert!(!status_out.contains("--port <PORT>"), "{status_out}");

        let stop = run(&fixture, &["daemon", "stop", flag]);
        assert!(stop.status.success(), "daemon stop {flag}");
        let stop_out = String::from_utf8_lossy(&stop.stdout);
        assert!(
            stop_out.contains("Usage: tinybrowser daemon stop [OPTIONS]"),
            "{stop_out}"
        );
        assert!(stop_out.contains("--profile <NAME>"), "{stop_out}");
        assert!(!stop_out.contains("--port <PORT>"), "{stop_out}");

        let serve = run(&fixture, &["daemon", "serve", flag]);
        assert!(serve.status.success(), "daemon serve {flag}");
        let serve_out = String::from_utf8_lossy(&serve.stdout);
        assert!(
            serve_out.contains("Usage: tinybrowser daemon serve [OPTIONS]"),
            "{serve_out}"
        );
        assert!(serve_out.contains("--port <PORT>"), "{serve_out}");

        let ext = run(&fixture, &["extension", flag]);
        assert!(ext.status.success(), "extension {flag}");
        let ext_out = String::from_utf8_lossy(&ext.stdout);
        assert!(
            ext_out.contains("Usage: tinybrowser extension [OPTIONS]"),
            "{ext_out}"
        );
        assert!(ext_out.contains("Chrome Web Store"), "{ext_out}");
    }
}

#[test]
fn extension_command_is_reserved() {
    let fixture = Fixture::new("tinybrowser-extension-reserved");
    let output = run(&fixture, &["extension"]);
    assert_eq!(output.status.code(), Some(1));
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(err.contains("not yet implemented"), "{err}");

    for args in [
        &["extension", "install"][..],
        &["extension", "--profile=default"],
        &["extension", "--port=4444"],
    ] {
        let bad = run(&fixture, args);
        assert_eq!(bad.status.code(), Some(2), "{args:?}");
        let bad_err = String::from_utf8_lossy(&bad.stderr);
        assert!(
            bad_err.contains("unexpected argument"),
            "{args:?}: {bad_err}"
        );
    }
}

#[test]
fn unknown_subcommands_and_positionals_are_rejected() {
    let fixture = Fixture::new("tinybrowser-bad-subcommands");
    for args in [
        &["start"][..],
        &["stop"],
        &["status"],
        &["serve"],
        &["webdriver"],
        &["renderer"],
        &["help"],
        &["daemon", "help"],
        &["daemon", "start", "stop"],
        &["--daemon"],
        &["--webdriver=9"],
        &["--", "daemon"],
        &["--", "nonsense"],
    ] {
        let output = run(&fixture, args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        let err = String::from_utf8_lossy(&output.stderr);
        assert!(err.contains("unexpected argument"), "{args:?}: {err}");
    }
}

#[test]
fn stop_and_status_reject_daemon_only_flags() {
    let fixture = Fixture::new("tinybrowser-control-flags");
    for args in [
        &["daemon", "stop", "--port=4444"][..],
        &["daemon", "status", "--port=4444"],
        &["daemon", "stop", "--no-sandbox"],
        &["daemon", "status", "--verbose"],
        &["daemon", "stop", "--proxy=http://127.0.0.1:1"],
        &["daemon", "status", "--resolve=*.test=127.0.0.1"],
    ] {
        let output = run(&fixture, args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        let err = String::from_utf8_lossy(&output.stderr);
        assert!(err.contains("unexpected argument"), "{args:?}: {err}");
    }
}

#[test]
fn repeated_single_value_flags_are_rejected() {
    let fixture = Fixture::new("tinybrowser-repeated-flags");
    for args in [
        &["daemon", "serve", "--verbose", "--verbose"][..],
        &["daemon", "serve", "--log-level=info", "--log-level=debug"],
        &["daemon", "serve", "--profile=a", "--profile=b"],
        &["daemon", "serve", "--port=1", "--port=2"],
        &["daemon", "serve", "--no-sandbox", "--no-sandbox"],
        &["--renderer", "--renderer"],
    ] {
        let output = run(&fixture, args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
    }
}

#[test]
fn rejects_an_invalid_proxy_before_starting() {
    let fixture = Fixture::new("tinybrowser-proxy");
    let output = run(
        &fixture,
        &[
            "daemon",
            "start",
            "--port=0",
            "--proxy=http://proxy.test/path",
        ],
    );
    assert_eq!(output.status.code(), Some(2));
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(err.contains("proxy URI"), "{err}");
}

#[test]
fn rejects_an_invalid_resolve_spec_before_starting() {
    let fixture = Fixture::new("tinybrowser-resolve");
    let output = run(
        &fixture,
        &["daemon", "start", "--port=0", "--resolve=not-a-spec"],
    );
    assert_eq!(output.status.code(), Some(2));
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(err.contains("resolve spec"), "{err}");
}

#[test]
fn rejects_an_unparseable_tls_ca_before_starting() {
    let fixture = Fixture::new("tinybrowser-tls-ca");
    let ca = fixture.data().join("not-a-cert.pem");
    std::fs::write(&ca, b"not a certificate").expect("write CA");
    let output = run(
        &fixture,
        &[
            "daemon",
            "start",
            "--port=0",
            &format!("--tls-ca={}", ca.display()),
        ],
    );
    assert_eq!(output.status.code(), Some(2));
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(
        err.contains(&format!("--tls-ca {}:", ca.display())),
        "{err}"
    );
    assert!(!err.contains("unexpected argument"), "{err}");
}

#[test]
fn rejects_a_missing_tls_ca_file_before_starting() {
    let fixture = Fixture::new("tinybrowser-tls-ca-missing");
    let missing = fixture.data().join("missing/test-ca.pem");
    let output = run(
        &fixture,
        &[
            "daemon",
            "start",
            "--port=0",
            &format!("--tls-ca={}", missing.display()),
        ],
    );
    assert_eq!(output.status.code(), Some(2));
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(
        err.contains(&format!("--tls-ca {}:", missing.display())),
        "{err}"
    );
    assert!(!err.contains("unexpected argument"), "{err}");
}

#[test]
fn help_wins_over_an_unreadable_tls_ca() {
    let fixture = Fixture::new("tinybrowser-help-tls-ca");
    let output = run(
        &fixture,
        &["daemon", "start", "--tls-ca=/missing", "--help"],
    );
    assert!(output.status.success(), "{output:?}");
    let out = String::from_utf8_lossy(&output.stdout);
    assert!(
        out.contains("Usage: tinybrowser daemon start [OPTIONS]"),
        "{out}"
    );
}

#[test]
fn renderer_rejects_daemon_flags_and_commands_in_either_order() {
    let fixture = Fixture::new("tinybrowser-renderer-flag-conflict");
    for args in [
        &["--renderer", "daemon"][..],
        &["daemon", "--renderer"],
        &["daemon", "start", "--renderer"],
        &["daemon", "serve", "--renderer"],
        &["extension", "--renderer"],
        &["--renderer", "--profile=default"],
        &["--profile=default", "--renderer"],
        &["--renderer", "--port=9"],
        &["--port=9", "--renderer"],
        &["--renderer", "--resolve=*.test=127.0.0.1"],
        &["--resolve=*.test=127.0.0.1", "--renderer"],
        &["--renderer", "--proxy=http://127.0.0.1:1"],
        &["--proxy=http://127.0.0.1:1", "--renderer"],
        &["--renderer", "--tls-ca=/missing"],
        &["--tls-ca=/missing", "--renderer"],
    ] {
        let output = run(&fixture, args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        let err = String::from_utf8_lossy(&output.stderr);
        assert!(err.contains("unexpected argument"), "{args:?}: {err}");
    }
}

#[test]
fn log_file_flag_names_the_log_file() {
    let fixture = Fixture::new("tinybrowser-log-file");
    let path = fixture.data().join("explicit.log");
    let output = run(
        &fixture,
        &[
            "--log-file",
            path.to_str().expect("utf-8 path"),
            "--renderer",
        ],
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let logged = std::fs::read_to_string(&path).expect("log file created");
    assert!(logged.contains("INFO renderer ready"), "{logged}");
}

#[test]
fn no_sandbox_rejects_inline_value() {
    let fixture = Fixture::new("tinybrowser-no-sandbox-value");
    let output = run(&fixture, &["daemon", "serve", "--no-sandbox=true"]);
    assert_eq!(output.status.code(), Some(2));
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(err.contains("unexpected value for '--no-sandbox'"), "{err}");
}

#[cfg(target_os = "linux")]
fn proc_seccomp_mode(pid: u32) -> Option<u32> {
    let status = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("Seccomp:") {
            return rest.trim().parse().ok();
        }
    }
    None
}

#[cfg(target_os = "linux")]
#[test]
fn renderer_processes_run_with_seccomp_by_default() {
    let mut fixture = Fixture::new("tinybrowser-seccomp-default");
    let daemon_pid = fixture.spawn_daemon();
    let mut client = fixture.connect();
    let _session = crate::fixture::load_page(
        &mut client,
        "data:text/html,<p>sandbox</p>",
        std::time::Duration::from_secs(10),
    );
    let children = crate::fixture::poll_until("renderer children", || {
        let pids = crate::fixture::renderer_children(daemon_pid);
        (!pids.is_empty()).then_some(pids)
    });
    for pid in children {
        assert_eq!(
            proc_seccomp_mode(pid),
            Some(2),
            "default renderer pid {pid} must run in seccomp filter mode"
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn no_sandbox_disables_renderer_seccomp_and_logs_warning() {
    let mut fixture = Fixture::new("tinybrowser-seccomp-disabled");
    let log_path = fixture.data().join("no-sandbox.log");
    let daemon = std::process::Command::new(env!("CARGO_BIN_EXE_tinybrowser"))
        .args([
            "daemon",
            "serve",
            "--profile=default",
            "--no-sandbox",
            "--log-file",
            log_path.to_str().expect("utf-8 path"),
        ])
        .env("XDG_RUNTIME_DIR", fixture.runtime())
        .env("XDG_DATA_HOME", fixture.data())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("spawn serve --no-sandbox");
    let daemon_pid = daemon.id();
    fixture.append_child(daemon);
    let mut client = fixture.connect();
    let _session = crate::fixture::load_page(
        &mut client,
        "data:text/html,<p>nosandbox</p>",
        std::time::Duration::from_secs(10),
    );
    let children = crate::fixture::poll_until("renderer children", || {
        let pids = crate::fixture::renderer_children(daemon_pid);
        (!pids.is_empty()).then_some(pids)
    });
    for pid in children {
        assert_eq!(
            proc_seccomp_mode(pid),
            Some(0),
            "--no-sandbox renderer pid {pid} must not engage seccomp"
        );
    }
    drop(client);
    let logged = crate::fixture::poll_until("sandbox warning logs", || {
        let text = std::fs::read_to_string(&log_path).ok()?;
        (text.contains("WARN browser::sandbox renderer OS sandbox disabled via --no-sandbox")
            && text
                .contains("WARN renderer::sandbox renderer OS sandbox disabled via --no-sandbox"))
        .then_some(text)
    });
    assert!(
        logged.contains("WARN browser::sandbox renderer OS sandbox disabled via --no-sandbox"),
        "{logged}"
    );
    assert!(
        logged.contains("WARN renderer::sandbox renderer OS sandbox disabled via --no-sandbox"),
        "{logged}"
    );
}

#[test]
fn log_file_rejects_missing_and_repeated_values() {
    let fixture = Fixture::new("tinybrowser-log-file-bad");
    for args in [
        &["daemon", "serve", "--log-file"][..],
        &["daemon", "serve", "--log-file="],
        &["daemon", "serve", "--log-file=a.log", "--log-file=b.log"],
    ] {
        let output = run(&fixture, args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
    }
}
