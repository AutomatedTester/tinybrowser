import { For, createEffect } from "solid-js"
import { DARK_CSS_SCRIPT, HIGHLIGHT_SCRIPT } from "../engine"
import type { ConsoleEntry } from "./console"

interface ConsolePanelProps {
  ready: boolean
  entries: ReadonlyArray<ConsoleEntry>
  evalSource: string
  onEvalSource: (value: string) => void
  onRun: (source?: string, label?: string) => void
  onBoundedLoop: () => void
  onBenchmark: () => void
}

const CHIPS: ReadonlyArray<{ label: string; source: string; name: string }> = [
  { label: "Highlight", name: "highlight", source: HIGHLIGHT_SCRIPT },
  { label: "Dark CSS", name: "dark-css", source: DARK_CSS_SCRIPT },
]

export function ConsolePanel(props: ConsolePanelProps) {
  let listEl: HTMLDivElement | undefined

  createEffect(
    () => props.entries,
    () => {
      if (listEl) listEl.scrollTop = listEl.scrollHeight
    },
  )

  return (
    <>
      <div class="demo-row">
        <input
          type="text"
          spellcheck={false}
          aria-label="JavaScript expression"
          placeholder="document.title"
          value={props.evalSource}
          onInput={(event) => props.onEvalSource(event.currentTarget.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") props.onRun()
          }}
        />
        <button
          class="demo-action"
          type="button"
          disabled={!props.ready}
          onClick={() => props.onRun()}
        >
          Run
        </button>
      </div>
      <div class="lab-chips">
        <For each={CHIPS}>
          {(chip) => (
            <button
              type="button"
              disabled={!props.ready}
              onClick={() => props.onRun(chip.source, chip.name)}
            >
              {chip.label}
            </button>
          )}
        </For>
        <button type="button" disabled={!props.ready} onClick={() => props.onBoundedLoop()}>
          {"while(true){}"}
        </button>
        <button type="button" disabled={!props.ready} onClick={() => props.onBenchmark()}>
          Spawn 8 tabs
        </button>
      </div>
      <div
        class="console-list"
        ref={(el) => {
          listEl = el
        }}
        role="log"
        aria-label="Console output"
      >
        <For
          each={props.entries}
          fallback={<p class="console-empty">No console output yet. Run an expression above.</p>}
        >
          {(entry) => (
            <div
              class={[
                "console-row",
                {
                  "console-row-error": entry.level === "error",
                  "console-row-eval": entry.kind === "eval",
                },
              ]}
            >
              <span class="console-level">{entry.kind === "eval" ? "»" : entry.level}</span>
              <span class="console-text">{entry.text}</span>
            </div>
          )}
        </For>
      </div>
    </>
  )
}
