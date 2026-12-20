import { describe, expect, it } from "vitest"
import type { BrowserSnapshot } from "@tinybrowser/wasm"

import { decodeSnapshotFile, encodeSnapshotFile } from "../src/demo/snapshot-file"

function sampleSnapshot(): BrowserSnapshot {
  const memory = new Uint8Array(65536)
  memory.set([1, 2, 3, 4, 42, 99], 128)
  const buildId = new Uint8Array(32)
  for (let i = 0; i < buildId.length; i += 1) buildId[i] = i
  return {
    manifest: {
      formatVersion: 2,
      mode: "live-tabs",
      memoryBytes: memory.byteLength,
      extensionCount: 0,
      fontFamilyCount: 1,
      userContexts: [{ id: "ctx-1", tabs: [1n, 2n] }],
      abortedIo: { fetches: 0, websockets: 0, fileReads: 0, extensionReads: 0 },
    },
    memory,
    buildId,
    clock: { monotonicNs: 123_456_789n, wallMs: 1_766_200_000_000 },
  }
}

describe("snapshot-file", () => {
  it("round-trips a BrowserSnapshot with gzip compression", () => {
    const original = sampleSnapshot()
    const encoded = encodeSnapshotFile(original)
    expect(encoded.byteLength).toBeLessThan(original.memory.byteLength / 10)
    const decoded = decodeSnapshotFile(encoded)
    expect(decoded.manifest).toEqual(original.manifest)
    expect(decoded.clock).toEqual(original.clock)
    expect(Array.from(decoded.buildId)).toEqual(Array.from(original.buildId))
    expect(decoded.memory.byteLength).toBe(original.memory.byteLength)
    expect(decoded.memory[132]).toBe(42)
    expect(decoded.memory[133]).toBe(99)
  })

  it("rejects files with a bad magic header", () => {
    expect(() => decodeSnapshotFile(new Uint8Array([0, 1, 2, 3, 4, 5, 6, 7, 8]))).toThrow(
      /bad magic/i,
    )
  })
})
