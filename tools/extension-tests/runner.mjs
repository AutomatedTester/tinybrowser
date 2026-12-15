import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

import {
  forkWorker,
  globPattern,
  installSignalHandlers,
  parsePositiveInteger,
  runWorkers,
  superviseWorker,
} from "../lib/test-runner.mjs";
import { discoverCases } from "./cases.mjs";

const TOOLS = dirname(fileURLToPath(import.meta.url));
const ROOT = resolve(TOOLS, "../..");
const VENDOR = join(ROOT, "third_party/chromium-extension-tests");
const API_TEST = join(VENDOR, "api_test");
const APITEST = join(VENDOR, "apitest");
const WORKER = process.env.TINYBROWSER_EXTENSION_TEST_WORKER ?? join(TOOLS, "worker.mjs");
const STATUSES = [
  "PASS",
  "FAIL",
  "TIMEOUT",
  "CRASH",
  "MANIFEST_V2",
  "HARNESS_UNSUPPORTED",
  "MISSING_API",
  "HARNESS_FAILURE",
];

let temporaryRoot = null;

function parseArguments(args) {
  const options = {
    all: false,
    binary: null,
    jobs: null,
    list: false,
    out: null,
    patterns: [],
    timeoutMs: 15_000,
  };
  const valueFor = (argument, name, index) => {
    if (argument.startsWith(`${name}=`)) {
      const value = argument.slice(name.length + 1);
      if (!value) throw new Error(`${name} needs a value`);
      return { value, index };
    }
    const next = args[index + 1];
    if (next === undefined || next.startsWith("-")) {
      throw new Error(`${name} needs a value`);
    }
    return { value: next, index: index + 1 };
  };
  for (let index = 0; index < args.length; index += 1) {
    const argument = args[index];
    if (argument === "--all") options.all = true;
    else if (argument === "--list") options.list = true;
    else if (argument === "--out" || argument.startsWith("--out=")) {
      const parsed = valueFor(argument, "--out", index);
      options.out = parsed.value;
      index = parsed.index;
    } else if (argument === "--binary" || argument.startsWith("--binary=")) {
      const parsed = valueFor(argument, "--binary", index);
      options.binary = parsed.value;
      index = parsed.index;
    } else if (argument.startsWith("--jobs=")) {
      options.jobs = parsePositiveInteger(argument.slice("--jobs=".length), "--jobs");
    } else if (argument.startsWith("--timeout=")) {
      options.timeoutMs = parsePositiveInteger(argument.slice("--timeout=".length), "--timeout");
    } else if (argument.startsWith("-")) {
      throw new Error(`unknown option: ${argument}`);
    } else {
      options.patterns.push(argument);
    }
  }
  options.jobs ??= options.all ? 4 : 1;
  return options;
}

function selectCases(cases, options) {
  if (options.all && options.patterns.length === 0) return cases;
  if (options.patterns.length === 0) throw new Error("pass test path patterns or --all");
  const matchers = options.patterns.map(globPattern);
  const selected = cases.filter((test) => matchers.some((matcher) => matcher.test(test.id)));
  if (selected.length === 0) throw new Error(`no extension tests matched: ${options.patterns.join(", ")}`);
  return selected;
}

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, "")
    .replace(/(^|[^:"'`])\/\/[^\n]*/g, "$1");
}

function manifestFacts(directory) {
  const path = join(directory, "manifest.json");
  if (!existsSync(path)) return null;
  const source = stripComments(readFileSync(path, "utf8"));
  const version = /"manifest_version"\s*:\s*(\d+)/.exec(source);
  return {
    background: /"background"\s*:/.test(source),
    version: version ? Number(version[1]) : null,
  };
}

function filesBelow(directory) {
  const files = [];
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) files.push(...filesBelow(path));
    else if (entry.isFile() && /\.(?:js|html?)$/i.test(entry.name)) files.push(path);
  }
  return files;
}

function hasTestEntryPoint(directory) {
  return filesBelow(directory).some((file) =>
    /chrome\.test\.(?:runTests|notifyPass|notifyFail)\b/.test(readFileSync(file, "utf8")),
  );
}

function usesServiceWorker(directory) {
  return filesBelow(directory).some((file) =>
    /navigator\.serviceWorker|serviceWorker\.register\s*\(/.test(readFileSync(file, "utf8")),
  );
}

function apiName(test) {
  if (test.dir !== null) return test.dir.split("/")[0];
  const file = test.file.slice(test.file.lastIndexOf("/") + 1);
  return file.replace(/_apitest\.cc$/i, "").replace(/\.cc$/i, "");
}

function classify(test) {
  const api = apiName(test);
  const withApi = { ...test, api };
  if (test.unsupported !== null) {
    return { ...withApi, status: "HARNESS_UNSUPPORTED", message: test.unsupported };
  }
  if (test.dir === null) {
    return { ...withApi, status: "HARNESS_UNSUPPORTED", message: "no extension directory literal" };
  }
  if (test.options.load_as_component === true) {
    return {
      ...withApi,
      status: "HARNESS_UNSUPPORTED",
      message: "load_as_component requires the component extension loader",
    };
  }
  const extensionRoot = join(API_TEST, test.dir);
  if (!existsSync(extensionRoot) || !statSync(extensionRoot).isDirectory()) {
    return {
      ...withApi,
      status: "HARNESS_UNSUPPORTED",
      message: `test data directory is missing: ${test.dir}`,
    };
  }
  const manifest = manifestFacts(extensionRoot);
  if (manifest === null) {
    return { ...withApi, status: "HARNESS_UNSUPPORTED", message: "the extension has no manifest.json" };
  }
  if (manifest.version === 2) {
    return { ...withApi, status: "MANIFEST_V2", message: "the extension uses manifest version 2" };
  }
  if (manifest.version !== 3) {
    return {
      ...withApi,
      status: "HARNESS_UNSUPPORTED",
      message: `unsupported manifest version: ${manifest.version ?? "missing"}`,
    };
  }
  const extensionUrl = test.options.extension_url ?? null;
  const pageUrl = test.options.page_url ?? null;
  if (pageUrl !== null) {
    return {
      ...withApi,
      status: "HARNESS_UNSUPPORTED",
      message: "the harness does not open a page_url page",
    };
  }
  if (extensionUrl !== null) {
    const target = join(extensionRoot, extensionUrl.split(/[?#]/, 1)[0]);
    if (!existsSync(target)) {
      return {
        ...withApi,
        status: "HARNESS_UNSUPPORTED",
        message: `extension_url does not exist: ${extensionUrl}`,
      };
    }
  } else if (!manifest.background) {
    return {
      ...withApi,
      status: "HARNESS_UNSUPPORTED",
      message: "RunExtensionTest has no extension_url to drive",
    };
  }
  if (usesServiceWorker(extensionRoot)) {
    return {
      ...withApi,
      status: "HARNESS_UNSUPPORTED",
      message: "the test runs its assertions inside a page-registered service worker",
    };
  }
  if (!hasTestEntryPoint(extensionRoot)) {
    return {
      ...withApi,
      status: "HARNESS_UNSUPPORTED",
      message: "the extension never calls chrome.test.runTests or notifies a result",
    };
  }
  return {
    ...withApi,
    extensionRoot,
    extensionUrl,
    status: "RUN",
  };
}

const MISSING_NAMESPACE =
  /(?:chrome|browser)\.([A-Za-z_$][\w$]*) is (?:not defined|undefined)/;
const MISSING_MEMBER =
  /cannot read propert(?:y|ies) (?:'([^']+)'(?: of| from) undefined|of undefined \(reading '([^']+)'\))/i;
const NOT_A_FUNCTION = /\bnot a function\b/i;
const TYPE_ERROR = /\bTypeError\b/;

function classifyResult(result) {
  if (result.status !== "FAIL") return result;
  const text = [result.message, result.detail].filter(Boolean).join("\n");
  const missing = MISSING_NAMESPACE.exec(text);
  if (missing !== null) {
    return {
      ...result,
      status: "MISSING_API",
      message: `the extension uses chrome.${missing[1]}, which is not exposed`,
    };
  }
  const member = MISSING_MEMBER.exec(text);
  if (member !== null) {
    return {
      ...result,
      status: "MISSING_API",
      message: `the test read ${member[1] ?? member[2]} from an undefined chrome.* object`,
    };
  }
  if (NOT_A_FUNCTION.test(text)) {
    return {
      ...result,
      status: "MISSING_API",
      message: "the test called a chrome.* function that is not exposed",
    };
  }
  if (TYPE_ERROR.test(text)) {
    return {
      ...result,
      status: "MISSING_API",
      message: "the test threw a TypeError, which usually means a chrome.* member is missing",
    };
  }
  return result;
}

function runOne(test, input) {
  const worker = forkWorker(WORKER, {
    inputVariable: "TINYBROWSER_EXTENSION_TEST_INPUT",
    input: {
      binary: input.binary,
      customArg: test.options.custom_arg ?? null,
      extensionRoot: test.extensionRoot,
      extensionUrl: test.extensionUrl,
      id: test.id,
      protocolTimeout: Math.max(100, Math.floor(input.timeoutMs * 0.8)),
      resolve: test.options.resolve ?? [],
      responses: input.responses,
      testDataRoot: API_TEST,
      testRoot: API_TEST,
      timeoutMs: Math.max(100, input.timeoutMs - 200),
    },
    temporaryRoot: input.temporaryRoot,
  });
  return superviseWorker(worker, {
    expectedId: test.id,
    timeoutMs: input.timeoutMs,
    timeoutResult: {
      id: test.id,
      message: `${test.id} exceeded ${input.timeoutMs} ms`,
      status: "TIMEOUT",
    },
    finalize: (result) => classifyResult({ api: test.api, dir: test.dir, ...result }),
  });
}

function printHarnessHistogram(classified) {
  const counts = new Map();
  for (const test of classified) {
    if (test.status !== "HARNESS_UNSUPPORTED") continue;
    const key = test.offending ?? test.message;
    counts.set(key, (counts.get(key) ?? 0) + 1);
  }
  if (counts.size === 0) return;
  const rows = [...counts].sort((left, right) => right[1] - left[1]);
  console.log("\nHARNESS_UNSUPPORTED statements (top 30)");
  for (const [statement, count] of rows.slice(0, 30)) {
    console.log(`${String(count).padStart(5)} ${statement}`);
  }
  if (rows.length > 30) console.log(`      ... ${rows.length - 30} more statements`);
}

function printSummary(results) {
  const apis = [...new Set(results.map((result) => result.api))].sort();
  const counts = new Map();
  for (const result of results) {
    const row = counts.get(result.api) ?? new Map();
    row.set(result.status, (row.get(result.status) ?? 0) + 1);
    counts.set(result.api, row);
  }
  const statuses = STATUSES.filter((status) => results.some((result) => result.status === status));
  const width = Math.max(8, ...apis.map((api) => api.length));
  console.log("\nExtension API summary");
  console.log(`${"API".padEnd(width)} ${statuses.map((status) => status.padStart(18)).join(" ")}`);
  for (const api of apis) {
    const row = counts.get(api);
    console.log(
      `${api.padEnd(width)} ${statuses
        .map((status) => String(row.get(status) ?? 0).padStart(18))
        .join(" ")}`,
    );
  }
  const totals = new Map();
  for (const result of results) totals.set(result.status, (totals.get(result.status) ?? 0) + 1);
  console.log("\nTotals");
  for (const [status, count] of [...totals].sort()) console.log(`${status.padEnd(20)} ${count}`);
  const passed = results.filter((result) => result.status === "PASS").map((result) => result.id);
  console.log(`\nPASS (${passed.length})`);
  for (const id of passed) console.log(id);
}

async function main() {
  const options = parseArguments(process.argv.slice(2));
  const cases = discoverCases(APITEST);
  const selected = selectCases(cases, options);
  const classified = selected.map(classify);
  if (options.list) {
    for (const test of classified) {
      const detail = test.status === "RUN" ? "" : ` [${test.status}]`;
      console.log(`${test.id}${detail}`);
    }
    printHarnessHistogram(classified);
    return;
  }

  const binary = options.binary ?? process.env.TINYBROWSER_BINARY;
  if (!binary) throw new Error("TINYBROWSER_BINARY is not set; run ./tools/extension-tests/run");
  const runnable = classified.filter((test) => test.status === "RUN");
  console.log(
    `Running ${runnable.length} of ${classified.length} Chromium extension API tests using ${options.jobs} worker(s)`,
  );
  temporaryRoot = join(ROOT, "target/extension-test-tmp");
  rmSync(temporaryRoot, { recursive: true, force: true });
  mkdirSync(temporaryRoot, { recursive: true });
  try {
    const input = {
      binary,
      responses: {},
      temporaryRoot,
      timeoutMs: options.timeoutMs,
    };
    const results = await runWorkers(runnable, options.jobs, (test) => runOne(test, input));
    const skipped = classified
      .filter((test) => test.status !== "RUN")
      .map((test) => ({
        api: test.api,
        dir: test.dir,
        id: test.id,
        message: test.message,
        status: test.status,
      }));
    const all = [...skipped, ...results].sort((left, right) => left.id.localeCompare(right.id));
    printHarnessHistogram(classified);
    printSummary(all);
    const resultsFile =
      options.out ??
      process.env.TINYBROWSER_EXTENSION_TEST_RESULTS ??
      join(ROOT, "target/extension-test-results.json");
    mkdirSync(dirname(resultsFile), { recursive: true });
    writeFileSync(resultsFile, `${JSON.stringify(all, null, 2)}\n`);
    if (all.some((result) => result.status !== "PASS")) process.exitCode = 1;
  } finally {
    rmSync(temporaryRoot, { recursive: true, force: true });
  }
}

installSignalHandlers(() => {
  if (temporaryRoot) rmSync(temporaryRoot, { recursive: true, force: true });
});

await main();
