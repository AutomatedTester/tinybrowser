#!/usr/bin/env node
import { spawn } from "node:child_process";
import {
  chmod,
  copyFile,
  cp,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  stat,
  writeFile,
} from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { PLATFORM_TARGETS } from "../bin/lib.mjs";

const PACKAGE_JSON_PATH = fileURLToPath(
  new URL("../package.json", import.meta.url),
);
const PACKAGE_DIR = dirname(PACKAGE_JSON_PATH);
const REPO_DIR = resolve(PACKAGE_DIR, "../..");
const SHARED_FILES = ["LICENSE", "NOTICE", "CREDITS.md"];
const PLATFORM_FILES = ["bin/", "README.md", ...SHARED_FILES];
const USAGE = "usage: pack-cli.mjs --binaries-dir <dir> --out-dir <dir>";

function parseArguments(argv) {
  let binariesDir = null;
  let outDir = null;
  for (let index = 0; index < argv.length; index += 1) {
    const argument = argv[index];
    if (argument !== "--binaries-dir" && argument !== "--out-dir") {
      throw new Error(`unknown argument: ${argument}\n${USAGE}`);
    }
    const value = argv[index + 1];
    if (!value || value.startsWith("--")) {
      throw new Error(`missing value for ${argument}\n${USAGE}`);
    }
    if (argument === "--binaries-dir") {
      binariesDir = value;
    } else {
      outDir = value;
    }
    index += 1;
  }
  if (!binariesDir) {
    throw new Error(`missing required --binaries-dir\n${USAGE}`);
  }
  if (!outDir) {
    throw new Error(`missing required --out-dir\n${USAGE}`);
  }
  return { binariesDir, outDir };
}

async function readPackageMetadata() {
  const pkg = JSON.parse(await readFile(PACKAGE_JSON_PATH, "utf8"));
  return {
    version: pkg.version,
    license: pkg.license,
    publishConfig: pkg.publishConfig,
    repository: pkg.repository,
  };
}

async function binaryPathFor(binariesDir, target) {
  const path = join(binariesDir, target.triple, target.binaryName);
  const info = await stat(path).catch(() => null);
  if (!info || !info.isFile() || info.size === 0) {
    throw new Error(`missing or empty ${target.label} binary: ${path}`);
  }
  return path;
}

async function copySharedFiles(destination) {
  for (const file of SHARED_FILES) {
    await copyFile(join(REPO_DIR, file), join(destination, file));
  }
}

function platformReadme(target) {
  return `# ${target.packageName}

Prebuilt tinybrowser binary for ${target.label} (\`${target.triple}\`).

Install the launcher package instead of installing this package directly:

\`\`\`sh
npm install -g tinybrowser
\`\`\`

The launcher selects this package automatically on ${target.label}. When this
package is unavailable, the launcher downloads the same binary from GitHub
Releases and verifies its SHA-256 checksum.

## Documentation

- [tinybrowser CLI documentation](https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/cli/README.md)
- [Full documentation](https://tinybrowser.ericc.ch/#documentation)
`;
}

function pack(stageDir, outDir) {
  return new Promise((resolvePack, rejectPack) => {
    const child = spawn("npm", ["pack", "--pack-destination", outDir], {
      cwd: stageDir,
      stdio: ["ignore", "pipe", "inherit"],
      shell: process.platform === "win32",
    });
    let stdout = "";
    child.stdout.setEncoding("utf8");
    child.stdout.on("data", (chunk) => {
      stdout += chunk;
    });
    child.once("error", rejectPack);
    child.once("close", (code, signal) => {
      if (code !== 0) {
        rejectPack(
          new Error(
            signal
              ? `npm pack failed with signal ${signal} in ${stageDir}`
              : `npm pack failed with exit code ${code} in ${stageDir}`,
          ),
        );
        return;
      }
      const tarball = stdout
        .split(/\r?\n/)
        .map((line) => line.trim())
        .find((line) => line.endsWith(".tgz"));
      if (!tarball) {
        rejectPack(
          new Error(`npm pack did not report a tarball in ${stageDir}`),
        );
        return;
      }
      process.stdout.write(`${tarball}\n`);
      resolvePack(tarball);
    });
  });
}

async function packPlatform(target, context) {
  const sourceBinary = await binaryPathFor(context.binariesDir, target);
  const stageDir = join(context.stagingRoot, target.packageName.split("/")[1]);
  const binDir = join(stageDir, "bin");
  await mkdir(binDir, { recursive: true });

  const packageJson = {
    name: target.packageName,
    version: context.metadata.version,
    description: `tinybrowser native binary for ${target.label} (${target.triple})`,
    license: context.metadata.license,
    publishConfig: context.metadata.publishConfig,
    repository: context.metadata.repository,
    os: [target.os],
    cpu: [target.cpu],
    files: PLATFORM_FILES,
  };
  await writeFile(
    join(stageDir, "package.json"),
    `${JSON.stringify(packageJson, null, 2)}\n`,
  );

  const stagedBinary = join(binDir, target.binaryName);
  await copyFile(sourceBinary, stagedBinary);
  await chmod(stagedBinary, 0o755);
  await writeFile(join(stageDir, "README.md"), platformReadme(target));
  await copySharedFiles(stageDir);

  return pack(stageDir, context.outDir);
}

async function packLauncher(context) {
  const stageDir = join(context.stagingRoot, "tinybrowser");
  await mkdir(stageDir, { recursive: true });

  const packageJson = JSON.parse(await readFile(PACKAGE_JSON_PATH, "utf8"));
  packageJson.optionalDependencies = Object.fromEntries(
    PLATFORM_TARGETS.map((target) => [
      target.packageName,
      context.metadata.version,
    ]),
  );
  await writeFile(
    join(stageDir, "package.json"),
    `${JSON.stringify(packageJson, null, 2)}\n`,
  );

  await cp(join(PACKAGE_DIR, "bin"), join(stageDir, "bin"), {
    recursive: true,
  });
  await copyFile(join(PACKAGE_DIR, "README.md"), join(stageDir, "README.md"));
  await copySharedFiles(stageDir);

  return pack(stageDir, context.outDir);
}

async function main() {
  const options = parseArguments(process.argv.slice(2));
  const metadata = await readPackageMetadata();
  const binariesDir = resolve(options.binariesDir);
  const outDir = resolve(options.outDir);
  await mkdir(outDir, { recursive: true });

  for (const target of PLATFORM_TARGETS) {
    await binaryPathFor(binariesDir, target);
  }

  const stagingRoot = await mkdtemp(join(tmpdir(), "tinybrowser-pack-"));
  try {
    const context = { binariesDir, outDir, stagingRoot, metadata };
    for (const target of PLATFORM_TARGETS) {
      await packPlatform(target, context);
    }
    await packLauncher(context);
  } finally {
    await rm(stagingRoot, { recursive: true, force: true });
  }
}

main().catch((error) => {
  process.stderr.write(
    `pack-cli: ${error instanceof Error ? error.message : String(error)}\n`,
  );
  process.exitCode = 1;
});
