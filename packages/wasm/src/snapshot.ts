import * as Schema from "effect/Schema";

import type {
  LogLevel,
  RawClockRestorePolicy,
  RawPrepareSnapshotOptions,
  RawRestoreSnapshotOptions,
  RawRngRestorePolicy,
  RawSnapshotError,
  RawSnapshotManifest,
} from "./types.js";

export const WASM_PAGE_BYTES = 65_536;
export const SNAPSHOT_FORMAT_VERSION = 1;

export const SnapshotModeSchema = Schema.Literals(["boot-only", "live"]);
export type SnapshotMode = typeof SnapshotModeSchema.Type;

export const InFlightIoPolicySchema = Schema.Literals(["refuse", "cancel-all"]);
export type InFlightIoPolicy = typeof InFlightIoPolicySchema.Type;

export const ClockRestorePolicySchema = Schema.Union([
  Schema.Struct({
    kind: Schema.Literal("real-time"),
  }),
  Schema.Struct({
    kind: Schema.Literal("deterministic"),
    epochMillis: Schema.BigInt,
  }),
]);
export type ClockRestorePolicy = typeof ClockRestorePolicySchema.Type;

export const RngRestorePolicySchema = Schema.Union([
  Schema.Struct({
    kind: Schema.Literal("host-entropy"),
  }),
  Schema.Struct({
    kind: Schema.Literal("deterministic-seed"),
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

export const SnapshotManifestSchema = Schema.Struct({
  formatVersion: Schema.Number,
  buildFingerprint: Schema.BigInt,
  mode: SnapshotModeSchema,
  memoryBytes: Schema.BigInt,
  extensionCount: Schema.Number,
  fontFamilyCount: Schema.Number,
});
export type SnapshotManifest = typeof SnapshotManifestSchema.Type;

export interface BrowserSnapshot {
  readonly manifest: SnapshotManifest;
  readonly memory: Uint8Array;
}

export const OpenResourcesCountsSchema = Schema.Struct({
  userContexts: Schema.Number,
  tabs: Schema.Number,
  cdpSessions: Schema.Number,
  webdriverSessions: Schema.Number,
});
export type OpenResourcesCounts = typeof OpenResourcesCountsSchema.Type;

export const InFlightIoCountsSchema = Schema.Struct({
  fetches: Schema.Number,
  websockets: Schema.Number,
  fileReads: Schema.Number,
  extensionReads: Schema.Number,
});
export type InFlightIoCounts = typeof InFlightIoCountsSchema.Type;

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
    expected: Schema.BigInt,
    actual: Schema.BigInt,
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
    manifestBytes: Schema.BigInt,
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

function clockPolicyToWit(policy: ClockRestorePolicy): RawClockRestorePolicy {
  if (policy.kind === "real-time") {
    return { tag: "real-time" };
  }
  return { tag: "deterministic", val: policy.epochMillis };
}

function rngPolicyToWit(policy: RngRestorePolicy): RawRngRestorePolicy {
  if (policy.kind === "host-entropy") {
    return { tag: "host-entropy" };
  }
  return { tag: "deterministic-seed", val: policy.seed };
}

export function restoreOptionsToWit(
  manifest: SnapshotManifest,
  options: RestoreSnapshotOptions,
): RawRestoreSnapshotOptions {
  return {
    expectedFormatVersion: manifest.formatVersion,
    expectedBuildFingerprint: manifest.buildFingerprint,
    clock: clockPolicyToWit(options.clock),
    rng: rngPolicyToWit(options.rng),
    ...(options.logLevel === undefined ? {} : { logLevel: options.logLevel }),
  };
}

export function manifestFromWit(raw: RawSnapshotManifest): SnapshotManifest {
  return {
    formatVersion: raw.formatVersion,
    buildFingerprint: raw.buildFingerprint,
    mode: raw.mode,
    memoryBytes: raw.memoryBytes,
    extensionCount: raw.extensionCount,
    fontFamilyCount: raw.fontFamilyCount,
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
      return `snapshot build fingerprint mismatch: expected 0x${reason.expected.toString(16)}, actual 0x${reason.actual.toString(16)}`;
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
      case "build-mismatch":
        return makeSnapshotError({
          _tag: "BuildMismatch",
          expected: payload.val.expected,
          actual: payload.val.actual,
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
  if (BigInt(byteLength) !== snapshot.manifest.memoryBytes) {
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
      manifestBytes: BigInt(currentBytes),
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
