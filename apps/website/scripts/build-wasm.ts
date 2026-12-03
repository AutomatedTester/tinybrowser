/**
 * Transpiles the compiled `tinybrowser-wasm` component into `public/wasm/`,
 * bundles the host driver (`src/demo/host.ts`), and emits one minified ESM
 * entry that already contains every WASI shim.
 *
 * jco points WASI imports at the bare `@bytecodealliance/preview2-shim/*`
 * specifiers, which only resolve through an import map. Every shim is mapped
 * to `./shims/*.js` during transpilation, then Bun inlines those modules so the
 * browser fetches one `tinybrowser.<hash>.js` instead of ten shim files in
 * sequential waterfall waves.
 *
 * The component is optimized with vendored Binaryen before transpilation, and
 * every emitted asset gets a content hash so `/wasm/*` can be cached as
 * immutable. `manifest.json` is read by `demo.astro` for preloads.
 *
 * When `tinybrowser_wasm.wasm` has not been built yet, the script warns and
 * exits 0 so `bun run check` still succeeds without a Rust toolchain.
 */
import { execFileSync } from "node:child_process"
import { createHash } from "node:crypto"
import {
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  renameSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs"
import { tmpdir } from "node:os"
import { join, resolve } from "node:path"

import { IS_CI, TINYBROWSER_WASM_PATH, WASM_PUBLIC_DIR, WEBSITE_DIR } from "../src/lib/env.ts"

const REPO_DIR = resolve(WEBSITE_DIR, "../..")

function firstExisting(candidates: Array<string>): string | undefined {
  for (const candidate of candidates) {
    if (existsSync(candidate)) return candidate
  }
  return undefined
}

const jcoBin = firstExisting([
  join(WEBSITE_DIR, "node_modules/.bin/jco"),
  join(REPO_DIR, "node_modules/.bin/jco"),
])
const wasmOptBin = firstExisting([
  join(WEBSITE_DIR, "node_modules/.bin/wasm-opt"),
  join(WEBSITE_DIR, "node_modules/binaryen/bin/wasm-opt"),
  join(REPO_DIR, "node_modules/.bin/wasm-opt"),
  join(REPO_DIR, "node_modules/binaryen/bin/wasm-opt"),
])
const shimSrc = firstExisting([
  join(WEBSITE_DIR, "node_modules/@bytecodealliance/preview2-shim/dist/browser"),
  join(REPO_DIR, "node_modules/@bytecodealliance/preview2-shim/dist/browser"),
])

if (jcoBin === undefined) {
  throw new Error("build-wasm: missing jco; run bun install at the repository root")
}
if (shimSrc === undefined) {
  throw new Error(
    "build-wasm: missing @bytecodealliance/preview2-shim; run bun install at the repository root",
  )
}

const WASI_SHIMS = ["cli", "clocks", "filesystem", "http", "io", "random", "sockets"] as const
const wasiShimMaps = WASI_SHIMS.flatMap((name) => ["--map", `wasi:${name}/*=./shims/${name}.js#*`])

const OPT_LEVEL = process.env.WASM_OPT_LEVEL ?? "-O2"
const SKIP_OPT = new Set(["", "0", "none", "off"]).has(OPT_LEVEL.trim().toLowerCase())
// jco replaces its default wasm-opt flags with whatever follows `--`, and
// wasm-opt rejects the Rust core module's memory.copy/trunc_sat instructions
// unless every feature it can use is enabled. Compact imports are disabled
// again because jco's transpiler cannot read that encoding.
const WASM_OPT_FLAGS = ["--all-features", "--disable-compact-imports", "--strip-debug"]

if (!existsSync(TINYBROWSER_WASM_PATH)) {
  if (IS_CI) {
    console.error(`build-wasm: missing ${TINYBROWSER_WASM_PATH} in CI`)
    process.exit(1)
  }
  console.warn(`build-wasm: missing ${TINYBROWSER_WASM_PATH}; skipping Wasm bundle for /demo`)
  console.warn("  build with: cargo build -p tinybrowser-wasm --target wasm32-wasip2 --release")
  process.exit(0)
}

rmSync(WASM_PUBLIC_DIR, { recursive: true, force: true })
mkdirSync(WASM_PUBLIC_DIR, { recursive: true })

const workDir = mkdtempSync(join(tmpdir(), "tinybrowser-wasm-"))
try {
  let componentPath = TINYBROWSER_WASM_PATH
  if (SKIP_OPT) {
    console.warn("build-wasm: WASM_OPT_LEVEL disables wasm-opt; shipping the unoptimized component")
  } else if (wasmOptBin === undefined) {
    if (IS_CI) {
      throw new Error("build-wasm: missing binaryen wasm-opt in CI")
    }
    console.warn("build-wasm: missing binaryen wasm-opt; shipping the unoptimized component")
  } else {
    const optimizedPath = join(workDir, "tinybrowser_wasm_opt.wasm")
    console.log(`build-wasm: optimizing component with wasm-opt ${OPT_LEVEL} (this takes ~1 min)…`)
    execFileSync(
      jcoBin,
      [
        "opt",
        TINYBROWSER_WASM_PATH,
        "-o",
        optimizedPath,
        "--wasm-opt-bin",
        wasmOptBin,
        "--",
        OPT_LEVEL,
        ...WASM_OPT_FLAGS,
      ],
      { stdio: "inherit" },
    )
    componentPath = optimizedPath
  }

  const transpiledDir = join(workDir, "transpiled")
  execFileSync(
    jcoBin,
    [
      "transpile",
      componentPath,
      "-o",
      transpiledDir,
      "--name",
      "tinybrowser",
      "-m",
      "--map",
      "tinybrowser:browser/host=./host.js",
      ...wasiShimMaps,
    ],
    { stdio: "inherit" },
  )

  const bundledPath = join(workDir, "tinybrowser.bundle.js")
  cpSync(shimSrc, join(transpiledDir, "shims"), { recursive: true })
  execFileSync(
    "bun",
    [
      "build",
      "tinybrowser.js",
      "--outfile",
      bundledPath,
      "--format",
      "esm",
      "--target",
      "browser",
      "--minify",
      "--external",
      "./host.js",
    ],
    { stdio: "inherit", cwd: transpiledDir },
  )

  const hostPath = join(workDir, "host.js")
  execFileSync(
    "bun",
    [
      "build",
      join(WEBSITE_DIR, "src/demo/host.ts"),
      "--outfile",
      hostPath,
      "--format",
      "esm",
      "--target",
      "browser",
      "--minify",
    ],
    { stdio: "inherit" },
  )
  const hostName = `host.${contentHash(hostPath)}.js`
  renameSync(hostPath, join(workDir, hostName))

  let entry = readFileSync(bundledPath, "utf8")
  if (!entry.includes("./host.js")) {
    throw new Error("build-wasm: bundled entry no longer imports ./host.js")
  }
  entry = entry.replaceAll("./host.js", `./${hostName}`)

  const corePath = join(transpiledDir, "tinybrowser.core.wasm")
  const coreName = `tinybrowser.core.${contentHash(corePath)}.wasm`
  renameSync(corePath, join(transpiledDir, coreName))
  if (!entry.includes("tinybrowser.core.wasm")) {
    throw new Error("build-wasm: bundled entry no longer references tinybrowser.core.wasm")
  }
  entry = entry.replaceAll("tinybrowser.core.wasm", coreName)

  const bareSpecifiers = entry.match(/(?:from|import)\s*["']@[^"']+["']/g)
  if (bareSpecifiers) {
    throw new Error(
      `build-wasm: entry still imports bare specifiers, which need an import map:\n${bareSpecifiers.join("\n")}`,
    )
  }
  if (entry.includes("./shims/")) {
    throw new Error("build-wasm: WASI shims were not inlined into the entry")
  }

  const entryPath = join(workDir, "tinybrowser.js")
  writeFileSync(entryPath, entry)
  const entryName = `tinybrowser.${contentHash(entryPath)}.js`
  renameSync(entryPath, join(workDir, entryName))

  cpSync(join(workDir, entryName), join(WASM_PUBLIC_DIR, entryName))
  cpSync(join(workDir, hostName), join(WASM_PUBLIC_DIR, hostName))
  cpSync(join(transpiledDir, coreName), join(WASM_PUBLIC_DIR, coreName))
  cpSync(join(transpiledDir, "tinybrowser.d.ts"), join(WASM_PUBLIC_DIR, "tinybrowser.d.ts"))
  cpSync(join(transpiledDir, "interfaces"), join(WASM_PUBLIC_DIR, "interfaces"), {
    recursive: true,
  })

  const manifest = { entry: entryName, host: hostName, coreWasm: coreName }
  writeFileSync(join(WASM_PUBLIC_DIR, "manifest.json"), `${JSON.stringify(manifest, null, 2)}\n`)

  const entrySize = statSync(join(WASM_PUBLIC_DIR, entryName)).size
  const hostSize = statSync(join(WASM_PUBLIC_DIR, hostName)).size
  const coreSize = statSync(join(WASM_PUBLIC_DIR, coreName)).size
  console.log(
    `build-wasm: ready in public/wasm/ (entry ${(entrySize / 1024).toFixed(0)} KiB, host ${(hostSize / 1024).toFixed(1)} KiB, core wasm ${(coreSize / 1024 / 1024).toFixed(2)} MiB)`,
  )
} finally {
  rmSync(workDir, { recursive: true, force: true })
}

function contentHash(path: string): string {
  return createHash("sha256").update(readFileSync(path)).digest("hex").slice(0, 12)
}
