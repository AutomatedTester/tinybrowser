import { createHash } from "node:crypto";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";

const BUILD_FROM_SOURCE =
  "https://github.com/tinybrowser-dev/tinybrowser#building-from-source";

const ARM64 = new Set(["arm64", "aarch64"]);

function describeTarget(triple, archiveExtension, binaryName) {
  return Object.freeze({ triple, archiveExtension, binaryName });
}

export function detectTarget(
  platform = process.platform,
  arch = process.arch,
  env = process.env,
) {
  if (platform === "linux" && arch === "x64") {
    return describeTarget("x86_64-unknown-linux-musl", "tar.gz", "tinybrowser");
  }
  if (platform === "darwin" && ARM64.has(arch)) {
    return describeTarget("aarch64-apple-darwin", "tar.gz", "tinybrowser");
  }
  if (platform === "win32" && arch === "x64") {
    return describeTarget("x86_64-pc-windows-msvc", "zip", "tinybrowser.exe");
  }
  const termux =
    platform === "linux" && ARM64.has(arch) && Boolean(env.TERMUX_VERSION);
  if ((platform === "android" && ARM64.has(arch)) || termux) {
    return describeTarget("aarch64-linux-android", "tar.gz", "tinybrowser");
  }
  throw new Error(
    `no prebuilt tinybrowser binary for ${platform}/${arch} ` +
      "(supported: Linux x64, macOS arm64, Windows x64, Android/Termux arm64). " +
      `Build from source: ${BUILD_FROM_SOURCE}`,
  );
}

export function parseSha256Sums(text) {
  const sums = new Map();
  for (const rawLine of text.split(/\r?\n/)) {
    const line = rawLine.trim();
    if (!line) {
      continue;
    }
    const match = /^([0-9a-fA-F]{64})\s+\*?(.+)$/.exec(line);
    if (!match) {
      continue;
    }
    sums.set(match[2].trim(), match[1].toLowerCase());
  }
  return sums;
}

export function verifySha256(data, sums, filename) {
  const expected = sums.get(filename);
  if (!expected) {
    throw new Error(`checksum entry not found for ${filename}`);
  }
  const actual = createHash("sha256").update(data).digest("hex");
  if (actual !== expected) {
    throw new Error(
      `checksum mismatch for ${filename} (expected ${expected}, got ${actual})`,
    );
  }
  return actual;
}

export function cachePathFor({
  version,
  target,
  binaryName,
  platform = process.platform,
  env = process.env,
  home = homedir(),
}) {
  const cacheRoot =
    platform === "win32"
      ? env.LOCALAPPDATA || tmpdir()
      : env.XDG_CACHE_HOME || join(home, ".cache");
  return join(cacheRoot, "tinybrowser", `v${version}`, target, binaryName);
}
