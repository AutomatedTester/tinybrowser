import {
  For,
  Show,
  Switch,
  Match,
  createEffect,
  createMemo,
  createSignal,
  onSettled,
} from "solid-js"
import { formatError } from "../engine"
import {
  buildAgentRefs,
  buildAgentSnapshot,
  readNodeBox,
  rectInViewport,
  rowNameText,
  rowRoleText,
  type AgentRefTarget,
  type AgentRow,
  type AgentSnapshot,
} from "./agent"
import type { DemoContext } from "./context"
import "./agent.css"

type AgentView = "snapshot" | "text"

const VIEWS: ReadonlyArray<{ id: AgentView; label: string }> = [
  { id: "snapshot", label: "Snapshot" },
  { id: "text", label: "Text" },
]

interface PanelData {
  snapshot: AgentSnapshot
  text: string
}

export function AgentPanel(props: {
  ctx: DemoContext
  active?: () => boolean
  showRefs?: () => boolean
}) {
  const [view, setView] = createSignal<AgentView>("snapshot")
  const [ready, setReady] = createSignal(false)
  const [data, setData] = createSignal<PanelData | null>(null)
  const [error, setError] = createSignal<string | null>(null)
  const [copied, setCopied] = createSignal(false)

  let bodyEl: HTMLDivElement | undefined
  let refreshTimer: ReturnType<typeof setTimeout> | undefined
  let copyTimer: ReturnType<typeof setTimeout> | undefined
  let lastRevision = -1
  let rebuildSeq = 0
  let hoverSeq = 0
  let activateSeq = 0

  const rows = createMemo(() => data()?.snapshot.rows ?? [])
  const text = createMemo(() => data()?.text ?? "")

  function isActive(): boolean {
    return props.active === undefined || props.active()
  }

  function showRefs(): boolean {
    return props.showRefs !== undefined && props.showRefs()
  }

  function clearRefs(): void {
    props.ctx.overlayRefs?.(null)
  }

  function publishRefs(refs: Array<AgentRefTarget>): void {
    if (!showRefs()) {
      clearRefs()
      return
    }
    props.ctx.overlayRefs?.(refs.map((item) => ({ rect: item.rect, label: item.ref })))
  }

  function schedule(delay: number): void {
    if (refreshTimer !== undefined) clearTimeout(refreshTimer)
    refreshTimer = setTimeout(() => {
      refreshTimer = undefined
      if (!isActive()) return
      void rebuild()
    }, delay)
  }

  async function rebuild(): Promise<void> {
    const seq = ++rebuildSeq
    const ctx = props.ctx
    const isReady = ctx.ready()
    setReady(isReady)
    if (!isReady) {
      setData(null)
      setError(null)
      clearRefs()
      lastRevision = -1
      return
    }
    const tab = ctx.tab()
    if (tab === null) {
      setData(null)
      clearRefs()
      return
    }
    if (data() !== null && bodyEl !== undefined && bodyEl.offsetParent === null) return

    const scrollTop = bodyEl?.scrollTop ?? 0
    try {
      const snapshot = await buildAgentSnapshot(tab)
      if (seq !== rebuildSeq) return
      const landedText = await tab.text()
      if (seq !== rebuildSeq) return
      const refs = showRefs() ? await buildAgentRefs(tab, snapshot.rows, ctx.viewport()) : []
      if (seq !== rebuildSeq) return
      setData({ snapshot, text: landedText })
      publishRefs(refs)
      setError(null)
      lastRevision = ctx.revision()
      if (bodyEl !== undefined) bodyEl.scrollTop = scrollTop
    } catch (failure: unknown) {
      if (seq !== rebuildSeq) return
      setError(formatError(failure))
      clearRefs()
    }
  }

  function selectView(next: AgentView): void {
    if (view() === next) return
    setView(next)
    props.ctx.highlight(null)
    schedule(30)
  }

  async function hoverRow(row: AgentRow): Promise<void> {
    const seq = ++hoverSeq
    const tab = props.ctx.tab()
    const handle = row.boxHandle
    if (tab === null || handle === null) {
      props.ctx.highlight(null)
      return
    }
    const rect = await readNodeBox(tab, handle)
    if (seq !== hoverSeq) return
    if (rect === null) {
      props.ctx.highlight(null)
      return
    }
    props.ctx.highlight(rect, row.ref === null ? row.role : `${row.ref} ${row.role}`)
  }

  async function activateRow(row: AgentRow): Promise<void> {
    const seq = ++activateSeq
    const tab = props.ctx.tab()
    const handle = row.boxHandle
    if (tab === null || row.ref === null || handle === null) return
    try {
      let rect = await readNodeBox(tab, handle)
      if (seq !== activateSeq) return
      if (rect !== null && !rectInViewport(rect, props.ctx.viewport())) {
        await tab.scrollIntoView(row.handle)
        if (seq !== activateSeq) return
        await props.ctx.repaint()
        if (seq !== activateSeq) return
        rect = await readNodeBox(tab, handle)
        if (seq !== activateSeq) return
      }
      if (rect === null || rect.width <= 0 || rect.height <= 0) {
        return
      }
      props.ctx.clickAt(rect.x + rect.width / 2, rect.y + rect.height / 2)
    } catch (failure: unknown) {
      if (seq !== activateSeq) return
      setError(formatError(failure))
    }
  }

  function copyPayload(): string {
    if (view() === "text") return text()
    return data()?.snapshot.plain ?? ""
  }

  async function copyVisible(): Promise<void> {
    const payload = copyPayload()
    if (payload.length === 0) return
    let ok = false
    try {
      await navigator.clipboard.writeText(payload)
      ok = true
    } catch {
      ok = legacyCopy(payload)
    }
    if (!ok) return
    setCopied(true)
    if (copyTimer !== undefined) clearTimeout(copyTimer)
    copyTimer = setTimeout(() => setCopied(false), 1500)
  }

  createEffect(
    () => ({ ready: props.ctx.ready(), revision: props.ctx.revision() }),
    (state) => {
      setReady(state.ready)
      if (!state.ready) {
        setData(null)
        clearRefs()
        lastRevision = -1
        return
      }
      if (state.revision !== lastRevision || data() === null) schedule(250)
    },
  )

  createEffect(
    () => isActive(),
    (active, previous) => {
      if (active && previous === false) schedule(0)
    },
  )

  createEffect(
    () => showRefs(),
    (show) => {
      if (!show) {
        clearRefs()
        return
      }
      schedule(0)
    },
  )

  onSettled(() => {
    schedule(0)
    const poll = setInterval(() => {
      const ctx = props.ctx
      const isReady = ctx.ready()
      setReady(isReady)
      if (!isReady) {
        if (data() !== null) setData(null)
        lastRevision = -1
        return
      }
      if (ctx.revision() !== lastRevision || data() === null) schedule(250)
    }, 600)
    return () => {
      rebuildSeq += 1
      hoverSeq += 1
      activateSeq += 1
      clearInterval(poll)
      if (refreshTimer !== undefined) clearTimeout(refreshTimer)
      if (copyTimer !== undefined) clearTimeout(copyTimer)
      props.ctx.highlight(null)
      clearRefs()
    }
  })

  return (
    <div class="ag-panel">
      <div class="ag-bar">
        <div class="ag-seg" role="tablist" aria-label="Agent view">
          <For each={VIEWS}>
            {(item) => (
              <button
                type="button"
                role="tab"
                aria-selected={item.id === view() ? "true" : "false"}
                onClick={() => selectView(item.id)}
              >
                {item.label}
              </button>
            )}
          </For>
        </div>
        <span class="ag-actions">
          <button
            type="button"
            class="ag-btn"
            disabled={!ready() || copyPayload().length === 0}
            onClick={() => void copyVisible()}
          >
            {copied() ? "Copied" : "Copy"}
          </button>
          <button
            type="button"
            class="ag-btn"
            disabled={!ready()}
            onClick={() => {
              props.ctx.highlight(null)
              schedule(0)
            }}
          >
            Refresh
          </button>
        </span>
      </div>

      <Show when={view() === "snapshot" && data()?.snapshot.truncated}>
        <p class="ag-warn">truncated at 2000 nodes</p>
      </Show>

      <Show when={error()}>{(message) => <p class="ag-error">engine error: {message()}</p>}</Show>

      <Show when={ready()}>
        <Show when={data() !== null}>
          <div
            class="ag-body"
            ref={(el) => {
              bodyEl = el
            }}
          >
            <Switch>
              <Match when={view() === "snapshot"}>
                <Show
                  when={rows().length > 0}
                  fallback={<p class="ag-empty">No accessibility nodes.</p>}
                >
                  <div class="ag-rows">
                    <For each={rows()}>
                      {(row) => (
                        <div
                          class="ag-row"
                          style={{ "padding-left": `${6 + row.depth * 13}px` }}
                          title={`${row.line.trimStart()}${row.url === null ? "" : `\n${row.url}`}`}
                          onMouseEnter={() => void hoverRow(row)}
                          onMouseLeave={() => props.ctx.highlight(null)}
                        >
                          <span class="ag-dash">-</span>
                          <Show
                            when={row.role === "text"}
                            fallback={
                              <>
                                <span class="ag-role">{rowRoleText(row)}</span>
                                <Show when={row.name.length > 0}>
                                  <span class="ag-name">{rowNameText(row)}</span>
                                </Show>
                                <For each={row.states}>
                                  {(state) => <span class="ag-state">{`[${state}]`}</span>}
                                </For>
                                <Show when={row.ref}>
                                  {(ref) => (
                                    <button
                                      type="button"
                                      class="ag-ref"
                                      aria-label={`Click ${ref()} ${row.role}`}
                                      onClick={(event) => {
                                        event.stopPropagation()
                                        void activateRow(row)
                                      }}
                                    >
                                      {ref()}
                                    </button>
                                  )}
                                </Show>
                              </>
                            }
                          >
                            <span class="ag-role">text:</span>
                            <span class="ag-textname">{row.name}</span>
                          </Show>
                        </div>
                      )}
                    </For>
                  </div>
                </Show>
              </Match>

              <Match when={view() === "text"}>
                <Show
                  when={text().length > 0}
                  fallback={<p class="ag-empty">No readable text in the current page.</p>}
                >
                  <pre class="ag-text">{text()}</pre>
                </Show>
              </Match>
            </Switch>
          </div>
        </Show>
      </Show>
    </div>
  )
}

function legacyCopy(value: string): boolean {
  const area = document.createElement("textarea")
  area.value = value
  area.setAttribute("readonly", "")
  area.style.position = "fixed"
  area.style.inset = "0"
  area.style.opacity = "0"
  document.body.appendChild(area)
  area.select()
  let ok = false
  try {
    ok = document.execCommand("copy")
  } catch {
    ok = false
  }
  area.remove()
  return ok
}
