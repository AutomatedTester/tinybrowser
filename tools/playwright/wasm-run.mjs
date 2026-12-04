#!/usr/bin/env node
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { spawn } from "node:child_process";
import { cpus, tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));
const ROOT = resolve(__dirname, "../..");
const PW_DIR = resolve(ROOT, ".playwright");
const WASM_DIST = resolve(ROOT, "packages/wasm/dist");
const TESTS_PATH = resolve(__dirname, "pw-wasm-tests.json");
const EXPECTATIONS_PATH = resolve(__dirname, "pw-wasm-expectations.json");

function parseArgs(argv) {
  const opts = { specs: [], update: false, jobs: Math.min(8, cpus().length || 4), timeout: null };
  for (let i = 0; i < argv.length; i++) {
    if (argv[i] === "--update-expectations") {
      opts.update = true;
    } else if (argv[i] === "--spec" && argv[i + 1]) {
      opts.specs.push(argv[++i]);
    } else if ((argv[i] === "--jobs" || argv[i] === "-j") && argv[i + 1]) {
      opts.jobs = Math.max(1, Number(argv[++i]) || 1);
    } else if (argv[i] === "--timeout" && argv[i + 1]) {
      opts.timeout = Number(argv[++i]) || null;
    } else if (!argv[i].startsWith("-")) {
      opts.specs.push(argv[i]);
    } else {
      console.error(
        "usage: wasm-run.mjs [--spec <file>]... [--jobs <n>] [--timeout <ms>] [--update-expectations]",
      );
      process.exit(2);
    }
  }
  return opts;
}

function verifyWasmDist() {
  const required = [join(WASM_DIST, "wasm", "tinybrowser.js"), join(WASM_DIST, "playwright.js")];
  const missing = required.filter((file) => !existsSync(file));
  if (missing.length === 0) {
    return;
  }
  for (const file of missing) {
    console.error(`[pw-wasm] missing ${file}`);
  }
  console.error("[pw-wasm] build the package with: cd packages/wasm && bun run build");
  process.exit(1);
}

function stripAnsi(text) {
  return String(text).replace(/\u001b\[[0-9;]*m/g, "");
}

function escapeRegExp(text) {
  return text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

function skippedTests(spec, expectations) {
  const prefix = `${spec}::`;
  return Object.entries(expectations)
    .filter(([id, entry]) => id.startsWith(prefix) && entry.expected === "SKIP")
    .map(([id]) => id.slice(prefix.length));
}

function grepPattern(title) {
  return escapeRegExp(title.split(" › ").join(" "));
}

function collectResults(report) {
  const results = {};
  const reasons = {};
  function walk(suite, parents) {
    const file = suite.file || parents[0] || "";
    const nextParents =
      suite.title && suite.title !== suite.file ? [...parents, suite.title] : parents;
    for (const spec of suite.specs ?? []) {
      const id = `${spec.file || file}::${[...nextParents, spec.title].join(" › ")}`;
      const test = spec.tests?.[0];
      const last = test?.results?.[test.results.length - 1];
      const status = last?.status ?? test?.status ?? "skipped";
      if (status === "passed") {
        results[id] = "PASS";
      } else if (status === "skipped") {
        results[id] = "SKIP";
        reasons[id] = "skipped";
      } else {
        results[id] = "FAIL";
        const msg = last?.error?.message || last?.errors?.[0]?.message || status;
        reasons[id] = stripAnsi(msg).split("\n")[0].slice(0, 160);
      }
    }
    for (const child of suite.suites ?? []) {
      walk(child, suite.file ? [] : nextParents);
    }
  }
  for (const suite of report.suites ?? []) {
    walk(suite, []);
  }
  return { results, reasons };
}

async function runOneSpec(spec, timeout, portBase, skipped) {
  const reportDir = mkdtempSync(join(tmpdir(), "tb-pw-wasm-report-"));
  const outputDir = mkdtempSync(join(tmpdir(), "tb-pw-wasm-output-"));
  const reportFile = join(reportDir, "report.json");
  const pwArgs = [
    "playwright",
    "test",
    "--config=tests/tinybrowser/playwright-wasm.config.ts",
    "--workers=1",
    ...(timeout ? [`--timeout=${timeout}`] : []),
    ...(skipped.length > 0
      ? [`--grep-invert=${skipped.map(grepPattern).join("|")}`]
      : []),
    spec,
  ];
  let stderr = "";
  await new Promise((resolvePromise) => {
    const proc = spawn("npx", pwArgs, {
      cwd: PW_DIR,
      stdio: ["ignore", "pipe", "pipe"],
      env: {
        ...process.env,
        TINYBROWSER_WASM_DIST: WASM_DIST,
        PWTEST_JSON_OUTPUT: reportFile,
        PWTEST_OUTPUT_DIR: outputDir,
        PWTEST_PORT_BASE: String(portBase),
      },
    });
    proc.stderr.on("data", (chunk) => {
      stderr += chunk.toString();
    });
    proc.stdin?.end();
    proc.stdout.resume();
    proc.on("close", () => resolvePromise());
    proc.on("error", () => resolvePromise());
  });

  if (!existsSync(reportFile)) {
    rmSync(reportDir, { recursive: true, force: true });
    rmSync(outputDir, { recursive: true, force: true });
    return { spec, results: {}, reasons: {}, missingReport: true, stderr };
  }
  const report = JSON.parse(readFileSync(reportFile, "utf8"));
  rmSync(reportDir, { recursive: true, force: true });
  rmSync(outputDir, { recursive: true, force: true });
  const { results, reasons } = collectResults(report);
  const total = Object.keys(results).length;
  const pass = Object.values(results).filter((v) => v === "PASS").length;
  const fail = Object.values(results).filter((v) => v === "FAIL").length;
  const skip = Object.values(results).filter((v) => v === "SKIP").length;
  console.log(`  ${spec}: ${pass}/${total} passed (${fail} fail, ${skip} skip)`);
  return { spec, results, reasons, missingReport: false, stderr };
}

async function main() {
  const opts = parseArgs(process.argv.slice(2));
  if (!existsSync(PW_DIR)) {
    console.error("[pw-wasm] .playwright/ not found; run: node tools/playwright/upstream-setup.mjs");
    process.exit(1);
  }
  verifyWasmDist();

  const allSpecs = JSON.parse(readFileSync(TESTS_PATH, "utf8"));
  const specs = opts.specs.length > 0 ? opts.specs : allSpecs;

  const results = {};
  const reasons = {};
  const crashed = [];
  const existing = existsSync(EXPECTATIONS_PATH)
    ? JSON.parse(readFileSync(EXPECTATIONS_PATH, "utf8"))
    : {};
  let index = 0;
  const workerCount = Math.min(opts.jobs, specs.length);
  await Promise.all(
    Array.from({ length: workerCount }, async () => {
      while (index < specs.length) {
        const spec = specs[index++];
        const portBase = 10000 + (index % 56) * 400;
        const skipped = skippedTests(spec, existing);
        const outcome = await runOneSpec(spec, opts.timeout, portBase, skipped);
        if (outcome.missingReport) {
          crashed.push({ spec, stderr: outcome.stderr });
          continue;
        }
        Object.assign(results, outcome.results);
        Object.assign(reasons, outcome.reasons);
        for (const title of skipped) {
          const id = `${spec}::${title}`;
          if (!(id in results)) {
            results[id] = "SKIP";
            reasons[id] = "skipped";
          }
        }
      }
    }),
  );

  for (const crash of crashed) {
    console.error(`  CRASHED ${crash.spec}: no JSON report written`);
    if (crash.stderr.trim()) {
      console.error(crash.stderr.trim().split("\n").slice(-20).join("\n"));
    }
  }

  if (opts.update) {
    const next = opts.specs.length > 0 ? { ...existing } : {};
    for (const id of Object.keys(results).sort()) {
      if (results[id] === "PASS") {
        delete next[id];
      } else if (results[id] === "SKIP" && existing[id]?.expected === "SKIP") {
        next[id] = existing[id];
      } else {
        next[id] = { expected: results[id], reason: reasons[id] };
      }
    }
    const sorted = Object.fromEntries(Object.keys(next).sort().map((k) => [k, next[k]]));
    writeFileSync(EXPECTATIONS_PATH, `${JSON.stringify(sorted, null, 2)}\n`);
  }

  const expectations = existsSync(EXPECTATIONS_PATH)
    ? JSON.parse(readFileSync(EXPECTATIONS_PATH, "utf8"))
    : {};

  let passed = 0;
  let expectedNonPass = 0;
  const regressions = [];
  const unexpectedPasses = [];

  for (const id of Object.keys(results).sort()) {
    const actual = results[id];
    const expected = expectations[id]?.expected ?? "PASS";
    if (actual === expected) {
      if (actual === "PASS") passed++;
      else expectedNonPass++;
    } else if (actual === "PASS") {
      unexpectedPasses.push({ id, expected });
    } else {
      regressions.push({ id, expected, actual, reason: reasons[id] });
    }
  }

  console.log(
    `\n[pw-wasm-gate] total=${Object.keys(results).length} pass=${passed} expected-non-pass=${expectedNonPass} regressions=${regressions.length} unexpected-pass=${unexpectedPasses.length} crashed=${crashed.length}`,
  );
  for (const r of regressions) {
    console.error(`  REGRESSION ${r.id}: expected ${r.expected}, got ${r.actual} (${r.reason})`);
  }
  for (const u of unexpectedPasses) {
    console.error(
      `  UNEXPECTED PASS ${u.id}: expected ${u.expected}, got PASS (run --update-expectations)`,
    );
  }
  if (!opts.update && (regressions.length > 0 || unexpectedPasses.length > 0 || crashed.length > 0)) {
    process.exit(1);
  }
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
