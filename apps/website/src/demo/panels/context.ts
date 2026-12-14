import type { DomRect } from "@tinybrowser/wasm"

import type { WorkerTab } from "../worker/client"

export interface WorkerOpenedTab {
  tabId: number
  tab: WorkerTab
  url: string
}

export interface DemoContext {
  ready: () => boolean
  tab: () => WorkerTab | null
  sessionLabel: () => string
  revision: () => number
  viewport: () => { width: number; height: number }
  highlight: (rect: DomRect | null, label?: string) => void
  overlayRefs?: (items: Array<{ rect: DomRect; label: string }> | null) => void
  repaint: () => Promise<void>
  settle: () => void
  setOpenedTabClaim: (
    claim: ((opened: WorkerOpenedTab) => Promise<boolean> | boolean) | null,
  ) => void
  navigate: (url: string) => Promise<boolean>
  mountHtml: (url: string, html: string) => Promise<boolean>
  clickAt: (x: number, y: number) => void
  picking: () => boolean
  setPicking: (on: boolean) => void
  pickHover: () => { x: number; y: number } | null
  pickCommit: () => { x: number; y: number; seq: number } | null
}
