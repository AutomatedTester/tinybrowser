import { gunzipSync, gzipSync } from "fflate"
import type { BrowserSnapshot, SnapshotManifest } from "@tinybrowser/wasm"

const MAGIC = new Uint8Array([0x54, 0x42, 0x53, 0x4e]) // "TBSN"
const HEADER_BYTES = 8

interface SerializedUserContext {
  id: string
  tabs: Array<string>
}

interface SerializedManifest {
  formatVersion: number
  mode: SnapshotManifest["mode"]
  memoryBytes: number
  extensionCount: number
  fontFamilyCount: number
  userContexts: Array<SerializedUserContext>
  abortedIo: SnapshotManifest["abortedIo"]
}

interface SnapshotFileHeader {
  fileVersion: 1
  manifest: SerializedManifest
  buildIdBase64: string
  clock: {
    monotonicNs: string
    wallMs: number
  }
}

function bytesToBase64(bytes: Uint8Array): string {
  let binary = ""
  for (const byte of bytes) {
    binary += String.fromCharCode(byte)
  }
  return btoa(binary)
}

function base64ToBytes(encoded: string): Uint8Array {
  const binary = atob(encoded)
  const out = new Uint8Array(binary.length)
  for (let i = 0; i < binary.length; i += 1) {
    out[i] = binary.charCodeAt(i)
  }
  return out
}

export function encodeSnapshotFile(snapshot: BrowserSnapshot): Uint8Array {
  const header: SnapshotFileHeader = {
    fileVersion: 1,
    manifest: {
      formatVersion: snapshot.manifest.formatVersion,
      mode: snapshot.manifest.mode,
      memoryBytes: snapshot.manifest.memoryBytes,
      extensionCount: snapshot.manifest.extensionCount,
      fontFamilyCount: snapshot.manifest.fontFamilyCount,
      userContexts: snapshot.manifest.userContexts.map((context) => ({
        id: context.id,
        tabs: context.tabs.map((id) => id.toString()),
      })),
      abortedIo: snapshot.manifest.abortedIo,
    },
    buildIdBase64: bytesToBase64(snapshot.buildId),
    clock: {
      monotonicNs: snapshot.clock.monotonicNs.toString(),
      wallMs: snapshot.clock.wallMs,
    },
  }
  const headerBytes = new TextEncoder().encode(JSON.stringify(header))
  const compressedMemory = gzipSync(snapshot.memory, { level: 1 })
  const out = new Uint8Array(HEADER_BYTES + headerBytes.byteLength + compressedMemory.byteLength)
  out.set(MAGIC, 0)
  const view = new DataView(out.buffer, out.byteOffset, out.byteLength)
  view.setUint32(4, headerBytes.byteLength, false)
  out.set(headerBytes, HEADER_BYTES)
  out.set(compressedMemory, HEADER_BYTES + headerBytes.byteLength)
  return out
}

export function decodeSnapshotFile(bytes: Uint8Array): BrowserSnapshot {
  if (bytes.byteLength < HEADER_BYTES) {
    throw new Error("Invalid snapshot file: file is too small")
  }
  for (let i = 0; i < MAGIC.byteLength; i += 1) {
    if (bytes[i] !== MAGIC[i]) {
      throw new Error("Invalid snapshot file: bad magic header")
    }
  }
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength)
  const headerLen = view.getUint32(4, false)
  if (headerLen === 0 || HEADER_BYTES + headerLen >= bytes.byteLength) {
    throw new Error("Invalid snapshot file: malformed metadata header")
  }
  const headerSlice = bytes.subarray(HEADER_BYTES, HEADER_BYTES + headerLen)
  const parsed: unknown = JSON.parse(new TextDecoder().decode(headerSlice))
  if (typeof parsed !== "object" || parsed === null) {
    throw new Error("Invalid snapshot file: header must be an object")
  }
  const header = parsed as Partial<SnapshotFileHeader>
  if (
    header.fileVersion !== 1 ||
    header.manifest === undefined ||
    typeof header.buildIdBase64 !== "string" ||
    header.clock === undefined
  ) {
    throw new Error("Invalid snapshot file: unsupported snapshot format")
  }
  const compressed = bytes.subarray(HEADER_BYTES + headerLen)
  const memory = gunzipSync(compressed)
  const manifest: SnapshotManifest = {
    formatVersion: header.manifest.formatVersion,
    mode: header.manifest.mode,
    memoryBytes: header.manifest.memoryBytes,
    extensionCount: header.manifest.extensionCount,
    fontFamilyCount: header.manifest.fontFamilyCount,
    userContexts: header.manifest.userContexts.map((context) => ({
      id: context.id,
      tabs: context.tabs.map((id) => BigInt(id)),
    })),
    abortedIo: header.manifest.abortedIo,
  }
  return {
    manifest,
    memory,
    buildId: base64ToBytes(header.buildIdBase64),
    clock: {
      monotonicNs: BigInt(header.clock.monotonicNs),
      wallMs: header.clock.wallMs,
    },
  }
}
