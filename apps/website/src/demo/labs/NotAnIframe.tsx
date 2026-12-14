import { createEffect, createSignal } from "solid-js"
import type { DemoContext } from "../panels/context"
import "./labs.css"

export const NOT_AN_IFRAME_URL = "https://news.ycombinator.com/"

function isFramable(url: string): boolean {
  const parsed = URL.parse(url)
  return (
    parsed !== null &&
    (parsed.protocol === "https:" || parsed.protocol === "http:") &&
    !parsed.hostname.endsWith(".invalid")
  )
}

async function loadedUrl(ctx: DemoContext): Promise<string | null> {
  const tab = ctx.tab()
  if (!ctx.ready() || tab === null) return null
  try {
    return (await tab.lastResponse()) === null ? null : await tab.url()
  } catch {
    return null
  }
}

export function NotAnIframe(props: { ctx: DemoContext }) {
  let frameEl: HTMLIFrameElement | undefined
  let frameSrc = ""
  let requestSeq = 0

  const [url, setUrl] = createSignal<string | null>(null)

  createEffect(
    () => {
      const revision = props.ctx.revision()
      const ready = props.ctx.ready()
      return { revision, ready }
    },
    (state) => {
      const seq = ++requestSeq
      void (async (): Promise<void> => {
        const next = state.ready ? await loadedUrl(props.ctx) : null
        if (seq !== requestSeq) return
        setUrl(next)
      })()
    },
  )

  createEffect(url, (next) => {
    if (next === null || frameEl === undefined || frameSrc === next || !isFramable(next)) return
    frameSrc = next
    frameEl.src = next
  })

  return (
    <section class="lab-x-pane" aria-label="Native iframe">
      <iframe
        ref={(el) => {
          frameEl = el
          frameSrc = el.src
        }}
        src={NOT_AN_IFRAME_URL}
        title="Native browser iframe"
      />
    </section>
  )
}
