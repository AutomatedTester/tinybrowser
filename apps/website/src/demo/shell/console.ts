export type ConsoleKind = "page" | "eval" | "system"

export interface ConsoleEntry {
  id: number
  kind: ConsoleKind
  level: string
  text: string
  at: number
}

interface RemoteObject {
  type?: string
  subtype?: string
  value?: unknown
  unserializableValue?: string
  description?: string
}

function formatRemoteObject(entry: unknown): string {
  if (entry === null || typeof entry !== "object") return String(entry)
  const remote = entry as RemoteObject
  if (remote.unserializableValue !== undefined) return remote.unserializableValue
  if (remote.type === "undefined") return "undefined"
  if (remote.type === "string") return String(remote.value ?? "")
  if (remote.value !== undefined) {
    if (typeof remote.value === "object") return JSON.stringify(remote.value)
    return String(remote.value)
  }
  if (remote.description !== undefined) return remote.description
  return remote.type ?? "…"
}

/**
 * The engine serializes console arguments as a JSON array of
 * `Runtime.RemoteObject`-shaped records, one per argument.
 */
export function formatConsoleArgs(raw: string): string {
  try {
    const args = JSON.parse(raw) as Array<unknown>
    if (!Array.isArray(args)) return raw
    return args.map(formatRemoteObject).join(" ")
  } catch {
    return raw
  }
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KiB`
  return `${(bytes / (1024 * 1024)).toFixed(1)} MiB`
}
