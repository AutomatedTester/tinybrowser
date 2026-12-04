import { For, Show } from "solid-js"
import { formatHopDetail, type HopEntry, type HopRecord } from "../engine"
import { formatBytes } from "./console"

function hopType(record: HopRecord | undefined): string {
  if (record === undefined) return "—"
  if (record.outcome.tag === "err") return "error"
  const contentType =
    record.outcome.val.headers
      .find((header) => header.name.toLowerCase() === "content-type")
      ?.value.toLowerCase() ?? ""
  if (contentType.includes("text/html")) return "document"
  if (contentType.includes("text/css")) return "stylesheet"
  if (contentType.includes("javascript") || contentType.includes("ecmascript")) return "script"
  if (contentType.startsWith("image/")) return "image"
  if (contentType.startsWith("font/")) return "font"
  if (contentType.includes("json")) return "json"
  return contentType.split(";")[0]?.trim() || "other"
}

function hopStatus(record: HopRecord | undefined): string {
  if (record === undefined) return "…"
  if (record.outcome.tag === "err") return "ERR"
  return String(record.outcome.val.status)
}

function hopSize(record: HopRecord | undefined): string {
  if (record === undefined) return "—"
  if (record.outcome.tag === "err") return "—"
  return formatBytes(record.outcome.val.body.byteLength)
}

// Chrome names a request after the last path segment, or the host for the
// root document, and keeps the query string attached to the name.
function hopName(url: string): string {
  try {
    const parsed = new URL(url)
    const segments = parsed.pathname.split("/").filter((segment) => segment.length > 0)
    const last = segments[segments.length - 1]
    const base = last === undefined ? parsed.host : last
    return `${base}${parsed.search}`
  } catch {
    return url
  }
}

export function NetworkPanel(props: { hops: ReadonlyArray<HopEntry> }) {
  return (
    <>
      <div class="net-table">
        <div class="net-head" aria-hidden="true">
          <span>Method</span>
          <span>Status</span>
          <span>Name</span>
          <span class="net-type">Type</span>
          <span class="net-size num">Size</span>
          <span class="net-ms num">ms</span>
        </div>
        <For each={props.hops} fallback={<p class="console-empty">No requests yet.</p>}>
          {(entry) => (
            <details class="net-row">
              <summary>
                <span class="net-method">{entry.method}</span>
                <span
                  class={[
                    "net-status",
                    { "net-status-error": entry.record?.outcome.tag === "err" },
                  ]}
                >
                  {hopStatus(entry.record)}
                </span>
                <span class="net-name" title={entry.url}>
                  {hopName(entry.url)}
                </span>
                <span class="net-type">{hopType(entry.record)}</span>
                <span class="net-size num">{hopSize(entry.record)}</span>
                <span class="net-ms num">
                  {entry.record === undefined ? "—" : String(entry.record.durationMs)}
                </span>
              </summary>
              <div class="net-detail">
                <p class="net-full-url">{entry.url}</p>
                <Show
                  when={entry.record}
                  fallback={<p class="muted">Waiting for the hop to settle…</p>}
                >
                  {(record) => (
                    <>
                      <pre>{formatHopDetail(record())}</pre>
                    </>
                  )}
                </Show>
              </div>
            </details>
          )}
        </For>
      </div>
    </>
  )
}
