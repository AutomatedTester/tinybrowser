import { For, Show } from "solid-js"
import type { StorageCookie, StorageEntry } from "@tinybrowser/wasm"

interface StoragePanelProps {
  ready: boolean
  cookies: ReadonlyArray<StorageCookie>
  localEntries: ReadonlyArray<StorageEntry>
  sessionEntries: ReadonlyArray<StorageEntry>
  onInjectCookie: () => void
  onClear: () => void
  onRefresh: () => void
}

export function StoragePanel(props: StoragePanelProps) {
  return (
    <>
      <div class="lab-storage-bar">
        <button type="button" disabled={!props.ready} onClick={() => props.onInjectCookie()}>
          + HttpOnly cookie
        </button>
        <button type="button" disabled={!props.ready} onClick={() => props.onClear()}>
          Clear all
        </button>
        <button type="button" disabled={!props.ready} onClick={() => props.onRefresh()}>
          Refresh
        </button>
      </div>
      <div class="lab-storage-body">
        <div class="lab-storage-section">
          <h3>Cookies ({props.cookies.length})</h3>
          <For each={props.cookies} fallback={<p class="muted">(empty)</p>}>
            {(cookie) => (
              <div class="lab-cookie-row">
                <span>
                  {cookie.name}={cookie.value}
                </span>
                <Show when={cookie.httpOnly}>
                  <span class="lab-pill">HttpOnly</span>
                </Show>
                <Show when={cookie.secure}>
                  <span class="lab-pill">Secure</span>
                </Show>
                <span class="muted">
                  {cookie.domain}
                  {cookie.path} · SameSite={cookie.sameSite}
                </span>
              </div>
            )}
          </For>
        </div>
        <div class="lab-storage-section">
          <h3>localStorage ({props.localEntries.length})</h3>
          <For each={props.localEntries} fallback={<p class="muted">(empty)</p>}>
            {(entry) => (
              <div class="lab-cookie-row">
                {entry.key} = {entry.value}
              </div>
            )}
          </For>
        </div>
        <div class="lab-storage-section">
          <h3>sessionStorage ({props.sessionEntries.length})</h3>
          <For each={props.sessionEntries} fallback={<p class="muted">(empty)</p>}>
            {(entry) => (
              <div class="lab-cookie-row">
                {entry.key} = {entry.value}
              </div>
            )}
          </For>
        </div>
      </div>
    </>
  )
}
