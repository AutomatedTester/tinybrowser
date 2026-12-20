import * as Schema from "effect/Schema";

import type {
  LogLevel,
  RawBindError,
  RawPrepareSnapshotOptions,
  RawRestoreSnapshotOptions,
  RawRngRestorePolicy,
  RawSnapshotError,
  RawSnapshotManifest,
} from "./types.js";

export const WASM_PAGE_BYTES = 65_536;
export const SNAPSHOT_FORMAT_VERSION = 2;
export const BUILD_ID_SECTION = "tinybrowser:build-id";
export const BUILD_ID_BYTES = 32;

const U64_MAX = (1n << 64n) - 1n;

export const SnapshotModeSchema = Schema.Literals(["boot-only", "live-tabs"]);
export type SnapshotMode = typeof SnapshotModeSchema.Type;

export const InFlightIoPolicySchema = Schema.Literals([
  "fail-if-pending",
  "abort-pending",
]);
export type InFlightIoPolicy = typeof InFlightIoPolicySchema.Type;

export const ClockRestorePolicySchema = Schema.Union([
  Schema.Struct({
    kind: Schema.Literal("keep-frozen"),
  }),
  Schema.Struct({
    kind: Schema.Literal("advance-to-host"),
  }),
  Schema.Struct({
    kind: Schema.Literal("set-explicit"),
    epochMillis: Schema.Number,
  }),
]);
export type ClockRestorePolicy = typeof ClockRestorePolicySchema.Type;

// https://tc39.es/ecma262/#sec-math.random — reseeds Math.random() only; crypto.getRandomValues() always reads host entropy
export const RngRestorePolicySchema = Schema.Union([
  Schema.Struct({
    kind: Schema.Literal("keep-frozen"),
  }),
  Schema.Struct({
    kind: Schema.Literal("reseed-from-host"),
  }),
  Schema.Struct({
    kind: Schema.Literal("set-seed"),
    seed: Schema.BigInt,
  }),
]);
export type RngRestorePolicy = typeof RngRestorePolicySchema.Type;

export const PrepareSnapshotOptionsSchema = Schema.Struct({
  mode: SnapshotModeSchema,
  inFlightIo: InFlightIoPolicySchema,
  dropRenderCaches: Schema.Boolean,
});
export type PrepareSnapshotOptions = typeof PrepareSnapshotOptionsSchema.Type;

export interface RestoreSnapshotOptions {
  readonly clock: ClockRestorePolicy;
  readonly rng: RngRestorePolicy;
  readonly logLevel?: LogLevel;
}

export const InFlightIoCountsSchema = Schema.Struct({
  fetches: Schema.Number,
  websockets: Schema.Number,
  fileReads: Schema.Number,
  extensionReads: Schema.Number,
});
export type InFlightIoCounts = typeof InFlightIoCountsSchema.Type;

export const SnapshotUserContextSchema = Schema.Struct({
  id: Schema.String,
  tabs: Schema.Array(Schema.BigInt),
});
export type SnapshotUserContext = typeof SnapshotUserContextSchema.Type;

export const SnapshotManifestSchema = Schema.Struct({
  formatVersion: Schema.Number,
  mode: SnapshotModeSchema,
  memoryBytes: Schema.Number,
  extensionCount: Schema.Number,
  fontFamilyCount: Schema.Number,
  userContexts: Schema.Array(SnapshotUserContextSchema),
  abortedIo: InFlightIoCountsSchema,
});
export type SnapshotManifest = typeof SnapshotManifestSchema.Type;

export const GuestClockReadingSchema = Schema.Struct({
  monotonicNs: Schema.BigInt,
  wallMs: Schema.Number,
});
export type GuestClockReading = typeof GuestClockReadingSchema.Type;

export interface BrowserSnapshot {
  readonly manifest: SnapshotManifest;
  readonly memory: Uint8Array;
  readonly buildId: Uint8Array;
  readonly clock: GuestClockReading;
}

export const OpenResourcesCountsSchema = Schema.Struct({
  userContexts: Schema.Number,
  tabs: Schema.Number,
  cdpSessions: Schema.Number,
  webdriverSessions: Schema.Number,
});
export type OpenResourcesCounts = typeof OpenResourcesCountsSchema.Type;

export const SnapshotErrorReasonSchema = Schema.Union([
  Schema.Struct({
    _tag: Schema.Literal("OpenResources"),
    counts: OpenResourcesCountsSchema,
  }),
  Schema.Struct({
    _tag: Schema.Literal("InFlightIo"),
    counts: InFlightIoCountsSchema,
  }),
  Schema.Struct({
    _tag: Schema.Literal("AlreadyFrozen"),
  }),
  Schema.Struct({
    _tag: Schema.Literal("NotFrozen"),
  }),
  Schema.Struct({
    _tag: Schema.Literal("NoSnapshotRoot"),
  }),
  Schema.Struct({
    _tag: Schema.Literal("FormatVersionMismatch"),
    expected: Schema.Number,
    actual: Schema.Number,
  }),
  Schema.Struct({
    _tag: Schema.Literal("BuildMismatch"),
    expected: Schema.String,
    actual: Schema.String,
  }),
  Schema.Struct({
    _tag: Schema.Literal("BuildIdUnavailable"),
    detail: Schema.String,
  }),
  Schema.Struct({
    _tag: Schema.Literal("ClockWentBackwards"),
    regressionNs: Schema.BigInt,
  }),
  Schema.Struct({
    _tag: Schema.Literal("ReseedFailed"),
    detail: Schema.String,
  }),
  Schema.Struct({
    _tag: Schema.Literal("Unsupported"),
    detail: Schema.String,
  }),
  Schema.Struct({
    _tag: Schema.Literal("InvalidOption"),
    detail: Schema.String,
  }),
  Schema.Struct({
    _tag: Schema.Literal("MemoryUnavailable"),
    detail: Schema.String,
  }),
  Schema.Struct({
    _tag: Schema.Literal("MemoryUnaligned"),
    byteLength: Schema.Number,
  }),
  Schema.Struct({
    _tag: Schema.Literal("MemorySizeMismatch"),
    manifestBytes: Schema.Number,
    actualBytes: Schema.Number,
  }),
  Schema.Struct({
    _tag: Schema.Literal("BrowserFrozen"),
  }),
]);
export type SnapshotErrorReason = typeof SnapshotErrorReasonSchema.Type;

export class SnapshotError extends Schema.TaggedError<
  SnapshotError,
  { readonly brand: unique symbol }
>()(
  "SnapshotError",
  {
    reason: SnapshotErrorReasonSchema,
    message: Schema.String,
  },
) {}

export function prepareOptionsToWit(
  options: PrepareSnapshotOptions,
): RawPrepareSnapshotOptions {
  return {
    mode: options.mode,
    inFlightIo: options.inFlightIo,
    dropRenderCaches: options.dropRenderCaches,
  };
}

function rngPolicyToWit(policy: RngRestorePolicy): RawRngRestorePolicy {
  switch (policy.kind) {
    case "keep-frozen":
      return { tag: "keep-frozen" };
    case "reseed-from-host":
      return { tag: "reseed-from-host" };
    case "set-seed":
      return { tag: "set-seed", val: policy.seed };
  }
}

export function restoreOptionsToWit(
  manifest: SnapshotManifest,
  options: RestoreSnapshotOptions,
): RawRestoreSnapshotOptions {
  return {
    expectedFormatVersion: manifest.formatVersion,
    rng: rngPolicyToWit(options.rng),
    ...(options.logLevel === undefined ? {} : { logLevel: options.logLevel }),
  };
}

export function manifestFromWit(
  raw: RawSnapshotManifest,
  memoryBytes: number,
): SnapshotManifest {
  return {
    formatVersion: raw.formatVersion,
    mode: raw.mode,
    memoryBytes,
    extensionCount: raw.extensionCount,
    fontFamilyCount: raw.fontFamilyCount,
    userContexts: raw.userContexts.map((context) => ({
      id: context.id,
      tabs: Array.from(context.tabs),
    })),
    abortedIo: { ...raw.abortedIo },
  };
}

function isRawSnapshotError(value: unknown): value is RawSnapshotError {
  return (
    typeof value === "object" &&
    value !== null &&
    "tag" in value &&
    typeof value.tag === "string"
  );
}

function formatSnapshotReason(reason: SnapshotErrorReason): string {
  switch (reason._tag) {
    case "OpenResources": {
      const { userContexts, tabs, cdpSessions, webdriverSessions } =
        reason.counts;
      return `snapshot refused: open resources remain (userContexts=${userContexts}, tabs=${tabs}, cdpSessions=${cdpSessions}, webdriverSessions=${webdriverSessions})`;
    }
    case "InFlightIo": {
      const { fetches, websockets, fileReads, extensionReads } = reason.counts;
      return `snapshot refused: in-flight I/O remains (fetches=${fetches}, websockets=${websockets}, fileReads=${fileReads}, extensionReads=${extensionReads})`;
    }
    case "AlreadyFrozen":
      return "browser is already frozen for snapshot";
    case "NotFrozen":
      return "browser is not frozen for snapshot";
    case "NoSnapshotRoot":
      return "no prepared snapshot root found in linear memory";
    case "FormatVersionMismatch":
      return `snapshot format version mismatch: expected ${reason.expected}, actual ${reason.actual}`;
    case "BuildMismatch":
      return `snapshot was taken by build ${reason.expected}, this engine is build ${reason.actual}`;
    case "BuildIdUnavailable":
      return `engine build id unavailable: ${reason.detail}`;
    case "ClockWentBackwards":
      return `guest monotonic clock went backwards by ${reason.regressionNs}ns across restore`;
    case "ReseedFailed":
      return `reseeding Math.random() failed: ${reason.detail}`;
    case "Unsupported":
      return `unsupported snapshot option: ${reason.detail}`;
    case "InvalidOption":
      return `invalid snapshot option: ${reason.detail}`;
    case "MemoryUnavailable":
      return `snapshot linear memory unavailable: ${reason.detail}`;
    case "MemoryUnaligned":
      return `snapshot linear memory length ${reason.byteLength} is not a positive multiple of ${WASM_PAGE_BYTES}`;
    case "MemorySizeMismatch":
      return `snapshot memory length mismatch: manifest declares ${reason.manifestBytes} bytes, buffer has ${reason.actualBytes} bytes`;
    case "BrowserFrozen":
      return "browser is frozen for snapshot; call unfreezeSnapshot() or dispose()";
  }
}

export function makeSnapshotError(reason: SnapshotErrorReason): SnapshotError {
  return new SnapshotError({
    reason,
    message: formatSnapshotReason(reason),
  });
}

export function snapshotErrorFromRaw(cause: unknown): SnapshotError {
  if (cause instanceof SnapshotError) return cause;
  const payload =
    typeof cause === "object" && cause !== null && "payload" in cause
      ? cause.payload
      : cause;
  if (isRawSnapshotError(payload)) {
    switch (payload.tag) {
      case "open-resources":
        return makeSnapshotError({
          _tag: "OpenResources",
          counts: { ...payload.val },
        });
      case "in-flight-io":
        return makeSnapshotError({
          _tag: "InFlightIo",
          counts: { ...payload.val },
        });
      case "already-frozen":
        return makeSnapshotError({ _tag: "AlreadyFrozen" });
      case "not-frozen":
        return makeSnapshotError({ _tag: "NotFrozen" });
      case "no-snapshot-root":
        return makeSnapshotError({ _tag: "NoSnapshotRoot" });
      case "format-version-mismatch":
        return makeSnapshotError({
          _tag: "FormatVersionMismatch",
          expected: payload.val.expected,
          actual: payload.val.actual,
        });
      case "clock-went-backwards":
        return makeSnapshotError({
          _tag: "ClockWentBackwards",
          regressionNs: payload.val,
        });
      case "reseed-failed":
        return makeSnapshotError({
          _tag: "ReseedFailed",
          detail: payload.val,
        });
      case "unsupported":
        return makeSnapshotError({
          _tag: "Unsupported",
          detail: payload.val,
        });
      case "invalid-option":
        return makeSnapshotError({
          _tag: "InvalidOption",
          detail: payload.val,
        });
    }
  }
  return makeSnapshotError({
    _tag: "InvalidOption",
    detail: cause instanceof Error ? cause.message : String(cause),
  });
}

export function validateSnapshotMemory(
  snapshot: BrowserSnapshot,
): SnapshotError | undefined {
  const { byteLength } = snapshot.memory;
  if (byteLength === 0 || byteLength % WASM_PAGE_BYTES !== 0) {
    return makeSnapshotError({
      _tag: "MemoryUnaligned",
      byteLength,
    });
  }
  if (byteLength !== snapshot.manifest.memoryBytes) {
    return makeSnapshotError({
      _tag: "MemorySizeMismatch",
      manifestBytes: snapshot.manifest.memoryBytes,
      actualBytes: byteLength,
    });
  }
  return undefined;
}

export function writeSnapshotMemory(
  target: WebAssembly.Memory,
  bytes: Uint8Array,
): SnapshotError | undefined {
  const currentBytes = target.buffer.byteLength;
  if (bytes.byteLength < currentBytes) {
    return makeSnapshotError({
      _tag: "MemorySizeMismatch",
      manifestBytes: currentBytes,
      actualBytes: bytes.byteLength,
    });
  }
  if (bytes.byteLength > currentBytes) {
    const deltaPages = (bytes.byteLength - currentBytes) / WASM_PAGE_BYTES;
    target.grow(deltaPages);
  }
  new Uint8Array(target.buffer).set(bytes);
  return undefined;
}

export function validateRestoreOptions(
  options: RestoreSnapshotOptions,
): SnapshotError | undefined {
  if (
    options.clock.kind === "set-explicit" &&
    !(Number.isFinite(options.clock.epochMillis) && options.clock.epochMillis >= 0)
  ) {
    return makeSnapshotError({
      _tag: "InvalidOption",
      detail: `clock.epochMillis must be non-negative finite Unix milliseconds, got ${options.clock.epochMillis}`,
    });
  }
  if (
    options.rng.kind === "set-seed" &&
    (options.rng.seed < 0n || options.rng.seed > U64_MAX)
  ) {
    return makeSnapshotError({
      _tag: "InvalidOption",
      detail: `rng.seed must fit in an unsigned 64-bit integer, got ${options.rng.seed}`,
    });
  }
  return undefined;
}

function buildIdHex(buildId: Uint8Array): string {
  return Array.from(buildId, (byte) => byte.toString(16).padStart(2, "0")).join("");
}

export function checkBuildId(
  snapshotBuildId: Uint8Array,
  engineBuildId: Uint8Array,
): SnapshotError | undefined {
  const expected = buildIdHex(snapshotBuildId);
  const actual = buildIdHex(engineBuildId);
  if (expected === actual) return undefined;
  return makeSnapshotError({ _tag: "BuildMismatch", expected, actual });
}

export function readBuildId(
  module: WebAssembly.Module,
): Uint8Array | SnapshotError {
  const sections = WebAssembly.Module.customSections(module, BUILD_ID_SECTION);
  const [section] = sections;
  if (sections.length !== 1 || section === undefined) {
    return makeSnapshotError({
      _tag: "BuildIdUnavailable",
      detail: `core module has ${sections.length} "${BUILD_ID_SECTION}" custom sections, expected 1`,
    });
  }
  if (section.byteLength !== BUILD_ID_BYTES) {
    return makeSnapshotError({
      _tag: "BuildIdUnavailable",
      detail: `"${BUILD_ID_SECTION}" custom section has ${section.byteLength} bytes, expected ${BUILD_ID_BYTES}`,
    });
  }
  return new Uint8Array(section.slice(0));
}

export const BindErrorReasonSchema = Schema.Union([
  Schema.Struct({
    _tag: Schema.Literal("NoSuchUserContext"),
    id: Schema.String,
  }),
  Schema.Struct({
    _tag: Schema.Literal("NoSuchTab"),
    id: Schema.BigInt,
  }),
  Schema.Struct({
    _tag: Schema.Literal("Frozen"),
  }),
]);
export type BindErrorReason = typeof BindErrorReasonSchema.Type;

export class BindError extends Schema.TaggedError<
  BindError,
  { readonly brand: unique symbol }
>()(
  "BindError",
  {
    reason: BindErrorReasonSchema,
    message: Schema.String,
  },
) {}

function formatBindReason(reason: BindErrorReason): string {
  switch (reason._tag) {
    case "NoSuchUserContext":
      return `no open user context with id ${reason.id}`;
    case "NoSuchTab":
      return `no open tab with id ${reason.id}`;
    case "Frozen":
      return "browser is frozen for snapshot; call unfreezeSnapshot() first";
  }
}

function makeBindError(reason: BindErrorReason): BindError {
  return new BindError({ reason, message: formatBindReason(reason) });
}

function isRawBindError(value: unknown): value is RawBindError {
  return (
    typeof value === "object" &&
    value !== null &&
    "tag" in value &&
    (value.tag === "no-such-user-context" ||
      value.tag === "no-such-tab" ||
      value.tag === "frozen")
  );
}

export function bindErrorFromRaw(cause: unknown): BindError {
  if (cause instanceof BindError) return cause;
  const payload =
    typeof cause === "object" && cause !== null && "payload" in cause
      ? cause.payload
      : cause;
  if (!isRawBindError(payload)) throw cause;
  switch (payload.tag) {
    case "no-such-user-context":
      return makeBindError({ _tag: "NoSuchUserContext", id: payload.val });
    case "no-such-tab":
      return makeBindError({ _tag: "NoSuchTab", id: payload.val });
    case "frozen":
      return makeBindError({ _tag: "Frozen" });
  }
}
