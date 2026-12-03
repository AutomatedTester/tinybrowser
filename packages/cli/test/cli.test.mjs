import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

import {
  cachePathFor,
  detectTarget,
  parseSha256Sums,
  verifySha256,
} from "../bin/lib.mjs";

const LAUNCHER = fileURLToPath(
  new URL("../bin/tinybrowser.mjs", import.meta.url),
);
const HELLO_SHA256 =
  "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

function assertTarget(platform, arch, env, triple, archiveExtension, binaryName) {
  assert.deepEqual(detectTarget(platform, arch, env), {
    triple,
    archiveExtension,
    binaryName,
  });
}

test("detectTarget maps Linux x64", () => {
  assertTarget(
    "linux",
    "x64",
    {},
    "x86_64-unknown-linux-musl",
    "tar.gz",
    "tinybrowser",
  );
});

test("detectTarget maps macOS arm64", () => {
  assertTarget(
    "darwin",
    "arm64",
    {},
    "aarch64-apple-darwin",
    "tar.gz",
    "tinybrowser",
  );
});

test("detectTarget maps Windows x64", () => {
  assertTarget(
    "win32",
    "x64",
    {},
    "x86_64-pc-windows-msvc",
    "zip",
    "tinybrowser.exe",
  );
});

test("detectTarget maps Android arm64", () => {
  assertTarget(
    "android",
    "arm64",
    {},
    "aarch64-linux-android",
    "tar.gz",
    "tinybrowser",
  );
});

test("detectTarget maps Termux arm64", () => {
  assertTarget(
    "linux",
    "arm64",
    { TERMUX_VERSION: "0.118.3" },
    "aarch64-linux-android",
    "tar.gz",
    "tinybrowser",
  );
});

test("detectTarget ignores TERMUX_VERSION on Linux x64", () => {
  assertTarget(
    "linux",
    "x64",
    { TERMUX_VERSION: "0.118.3" },
    "x86_64-unknown-linux-musl",
    "tar.gz",
    "tinybrowser",
  );
});

test("detectTarget rejects unsupported platforms with an actionable message", () => {
  const unsupported = [
    ["linux", "arm64"],
    ["linux", "ia32"],
    ["darwin", "x64"],
    ["win32", "arm64"],
    ["android", "x64"],
    ["freebsd", "x64"],
  ];
  for (const [platform, arch] of unsupported) {
    assert.throws(
      () => detectTarget(platform, arch, {}),
      (error) => {
        assert.match(error.message, /no prebuilt tinybrowser binary/);
        assert.match(error.message, new RegExp(`${platform}/${arch}`));
        assert.match(error.message, /Linux x64/);
        assert.match(error.message, /macOS arm64/);
        assert.match(error.message, /Windows x64/);
        assert.match(error.message, /Android\/Termux arm64/);
        assert.match(error.message, /#building-from-source/);
        return true;
      },
    );
  }
});

test("parseSha256Sums parses text, binary, CRLF, and blank lines", () => {
  const sums = parseSha256Sums(
    [
      `${HELLO_SHA256.toUpperCase()}  tinybrowser-0.0.9-x86_64-unknown-linux-musl.tar.gz`,
      "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef *tinybrowser-0.0.9-x86_64-pc-windows-msvc.zip",
      "",
      "not a checksum line",
    ].join("\r\n"),
  );
  assert.equal(sums.size, 2);
  assert.equal(
    sums.get("tinybrowser-0.0.9-x86_64-unknown-linux-musl.tar.gz"),
    HELLO_SHA256,
  );
  assert.equal(
    sums.get("tinybrowser-0.0.9-x86_64-pc-windows-msvc.zip"),
    "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
  );
});

test("verifySha256 accepts a matching checksum", () => {
  const filename = "tinybrowser-0.0.9-aarch64-apple-darwin.tar.gz";
  const sums = parseSha256Sums(`${HELLO_SHA256}  ${filename}\n`);
  assert.equal(
    verifySha256(Buffer.from("hello"), sums, filename),
    HELLO_SHA256,
  );
});

test("verifySha256 rejects a mismatched checksum", () => {
  const filename = "tinybrowser-0.0.9-aarch64-apple-darwin.tar.gz";
  const sums = parseSha256Sums(`${HELLO_SHA256}  ${filename}\n`);
  assert.throws(
    () => verifySha256(Buffer.from("tampered"), sums, filename),
    /checksum mismatch/,
  );
});

test("verifySha256 rejects a missing checksum entry", () => {
  const sums = parseSha256Sums(`${HELLO_SHA256}  other.tar.gz\n`);
  assert.throws(
    () => verifySha256(Buffer.from("hello"), sums, "missing.tar.gz"),
    /checksum entry not found/,
  );
});

test("cachePathFor uses XDG_CACHE_HOME on Unix", () => {
  assert.equal(
    cachePathFor({
      version: "0.0.9",
      target: "x86_64-unknown-linux-musl",
      binaryName: "tinybrowser",
      platform: "linux",
      env: { XDG_CACHE_HOME: "/tmp/tinybrowser-xdg" },
      home: "/home/tester",
    }),
    join(
      "/tmp/tinybrowser-xdg",
      "tinybrowser",
      "v0.0.9",
      "x86_64-unknown-linux-musl",
      "tinybrowser",
    ),
  );
});

test("cachePathFor falls back to ~/.cache on Unix", () => {
  assert.equal(
    cachePathFor({
      version: "0.0.9",
      target: "aarch64-apple-darwin",
      binaryName: "tinybrowser",
      platform: "darwin",
      env: {},
      home: "/Users/tester",
    }),
    join(
      "/Users/tester",
      ".cache",
      "tinybrowser",
      "v0.0.9",
      "aarch64-apple-darwin",
      "tinybrowser",
    ),
  );
});

test("cachePathFor uses LOCALAPPDATA on Windows", () => {
  assert.equal(
    cachePathFor({
      version: "0.0.9",
      target: "x86_64-pc-windows-msvc",
      binaryName: "tinybrowser.exe",
      platform: "win32",
      env: { LOCALAPPDATA: "C:\\Users\\tester\\AppData\\Local" },
    }),
    join(
      "C:\\Users\\tester\\AppData\\Local",
      "tinybrowser",
      "v0.0.9",
      "x86_64-pc-windows-msvc",
      "tinybrowser.exe",
    ),
  );
});

test("cachePathFor falls back to the OS temp directory on Windows", () => {
  assert.equal(
    cachePathFor({
      version: "0.0.9",
      target: "x86_64-pc-windows-msvc",
      binaryName: "tinybrowser.exe",
      platform: "win32",
      env: {},
    }),
    join(
      tmpdir(),
      "tinybrowser",
      "v0.0.9",
      "x86_64-pc-windows-msvc",
      "tinybrowser.exe",
    ),
  );
});

test("TINYBROWSER_BINARY forwards arguments and the exit status", (t) => {
  if (process.platform === "win32") {
    t.skip("the fixture binary uses a POSIX shebang");
    return;
  }
  const directory = mkdtempSync(join(tmpdir(), "tinybrowser-cli-test-"));
  try {
    const binary = join(directory, "fake-tinybrowser");
    writeFileSync(
      binary,
      [
        "#!/usr/bin/env node",
        "process.stdout.write(JSON.stringify(process.argv.slice(2)));",
        "process.exit(Number(process.env.FAKE_EXIT_CODE ?? '0'));",
        "",
      ].join("\n"),
    );
    chmodSync(binary, 0o755);

    const args = ["daemon", "start", "two words", "--port=4444"];
    const success = spawnSync(process.execPath, [LAUNCHER, ...args], {
      encoding: "utf8",
      env: { ...process.env, TINYBROWSER_BINARY: binary, FAKE_EXIT_CODE: "0" },
    });
    assert.equal(success.status, 0, success.stderr);
    assert.deepEqual(JSON.parse(success.stdout), args);

    const failure = spawnSync(process.execPath, [LAUNCHER, ...args], {
      encoding: "utf8",
      env: { ...process.env, TINYBROWSER_BINARY: binary, FAKE_EXIT_CODE: "7" },
    });
    assert.equal(failure.status, 7, failure.stderr);
    assert.deepEqual(JSON.parse(failure.stdout), args);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
});
