/**
 * Host side of the `tinybrowser:browser/host` WIT contract.
 *
 * The Wasm component runs the real fetch core (redirects, cookies, CORS,
 * `Sec-Fetch-*`) and calls `startFetch` for one raw HTTP hop at a time. This
 * module relays each hop to `/api/hop`, applies any active Lab chaos knobs
 * below the engine's fetch stack, and delivers the result back via
 * `completeFetch`.
 */

import { decodeHopFrame } from "../lib/hop-wire"

export interface FetchHeader {
  name: string
  value: string
}

export interface FetchRequest {
  id: bigint
  owner: bigint
  method: string
  url: string
  headers: Array<FetchHeader>
  body?: Uint8Array
  timeoutMs?: bigint
  maxBodyBytes: bigint
}

export type FetchOutcome =
  | {
      tag: "ok"
      val: {
        status: number
        http2: boolean
        headers: Array<FetchHeader>
        body: Uint8Array
      }
    }
  | { tag: "err"; val: string }

export interface HopRecord {
  id: number
  owner: number
  method: string
  url: string
  requestHeaders: Array<FetchHeader>
  outcome: FetchOutcome
  durationMs: number
  chaosNote?: string
}

export interface HopStart {
  id: number
  owner: number
  method: string
  url: string
}

export interface ChaosConfig {
  offline: boolean
  latencyMs: number
  blockCss: boolean
  blockJs: boolean
  blockImages: boolean
  stripCors: boolean
  force500: boolean
}

interface HostHooks {
  completeFetch: (id: bigint, outcome: FetchOutcome) => boolean
  onStart: (request: HopStart) => void
  onSettled: (record: HopRecord) => void
  onWake: (owner: number) => void
  hopUrl?: string
}

interface Exchange {
  controller: AbortController
  owner: number
}

const exchanges = new Map<number, Exchange>()
const inFlightByOwner = new Map<number, number>()
let hopUrl = "/api/hop"
let chaos: ChaosConfig = {
  offline: false,
  latencyMs: 0,
  blockCss: false,
  blockJs: false,
  blockImages: false,
  stripCors: false,
  force500: false,
}
let hooks: HostHooks = {
  completeFetch: () => false,
  onStart: () => {},
  onSettled: () => {},
  onWake: () => {},
}

export function configure(next: Partial<HostHooks>): void {
  hooks = { ...hooks, ...next }
  if (next.hopUrl !== undefined) {
    hopUrl = next.hopUrl
  }
}

export function setChaos(next: Partial<ChaosConfig>): ChaosConfig {
  chaos = { ...chaos, ...next }
  return { ...chaos }
}

export function getChaos(): ChaosConfig {
  return { ...chaos }
}

export function inFlightFor(owner: bigint | number): number {
  return inFlightByOwner.get(Number(owner)) ?? 0
}

export function startFetch(request: FetchRequest): boolean {
  const id = Number(request.id)
  const owner = Number(request.owner)
  const started = performance.now()
  const controller = new AbortController()
  exchanges.set(id, { controller, owner })
  inFlightByOwner.set(owner, (inFlightByOwner.get(owner) ?? 0) + 1)
  hooks.onStart({ id, owner, method: request.method, url: request.url })

  void exchangeWithChaos(request, controller.signal).then(({ outcome, chaosNote }) => {
    settle({
      id,
      owner,
      method: request.method,
      url: request.url,
      requestHeaders: request.headers,
      outcome,
      durationMs: Math.round(performance.now() - started),
      chaosNote,
    })
  })

  return true
}

export type PromptKind = "alert" | "confirm" | "prompt"

export type PromptOutcome = { tag: "accepted"; val: string | undefined } | { tag: "dismissed" }

export function userPrompt(
  ...[_frame, _kind, _message, _defaultValue]: [bigint, PromptKind, string, string | undefined]
): PromptOutcome {
  return { tag: "dismissed" }
}

export function cancelFetch(id: bigint): void {
  const key = Number(id)
  const exchange = exchanges.get(key)
  if (exchange === undefined) return
  exchanges.delete(key)
  decrementInFlight(exchange.owner)
  exchange.controller.abort()
}

function decrementInFlight(owner: number): void {
  const remaining = (inFlightByOwner.get(owner) ?? 0) - 1
  if (remaining > 0) {
    inFlightByOwner.set(owner, remaining)
  } else {
    inFlightByOwner.delete(owner)
  }
}

function settle(record: HopRecord): void {
  if (!exchanges.delete(record.id)) return
  decrementInFlight(record.owner)
  hooks.onSettled(record)
  hooks.completeFetch(BigInt(record.id), record.outcome)
  hooks.onWake(record.owner)
}

async function exchange(request: FetchRequest, signal: AbortSignal): Promise<FetchOutcome> {
  let bytes: Uint8Array
  try {
    const response = await fetch(hopUrl, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        method: request.method,
        url: request.url,
        headers: request.headers.map(({ name, value }) => [name, value]),
        body: request.body === undefined ? null : request.body.toBase64(),
        timeoutMs: request.timeoutMs === undefined ? null : Number(request.timeoutMs),
        maxBodyBytes: Number(request.maxBodyBytes),
      }),
      signal,
    })
    if (!response.ok) {
      return { tag: "err", val: "connect" }
    }
    const contentType = response.headers.get("content-type") ?? ""
    if (!contentType.startsWith("application/octet-stream")) {
      return { tag: "err", val: "connect" }
    }
    bytes = new Uint8Array(await response.arrayBuffer())
  } catch {
    return { tag: "err", val: "connect" }
  }

  const frame = decodeHopFrame(bytes)
  if (frame === null) {
    return { tag: "err", val: "connect" }
  }
  if ("error" in frame.metadata) {
    return { tag: "err", val: frame.metadata.error }
  }

  return {
    tag: "ok",
    val: {
      status: frame.metadata.status,
      http2: frame.metadata.http2,
      headers: frame.metadata.headers.map(([name, value]) => ({ name, value })),
      body: frame.body,
    },
  }
}

function headerValue(headers: Array<FetchHeader>, target: string): string {
  for (const header of headers) {
    if (header.name.toLowerCase() === target) return header.value.toLowerCase()
  }
  return ""
}

function classifyBlockedSubresource(request: FetchRequest): string | null {
  const dest = headerValue(request.headers, "sec-fetch-dest")
  const pathname = URL.parse(request.url)?.pathname.toLowerCase() ?? ""
  if (chaos.blockCss && (dest === "style" || pathname.endsWith(".css"))) {
    return "blocked CSS"
  }
  if (
    chaos.blockJs &&
    (dest === "script" || pathname.endsWith(".js") || pathname.endsWith(".mjs"))
  ) {
    return "blocked JS"
  }
  if (
    chaos.blockImages &&
    (dest === "image" || /\.(png|jpe?g|gif|webp|svg|ico|avif)$/i.test(pathname))
  ) {
    return "blocked image"
  }
  return null
}

function delay(ms: number, signal: AbortSignal): Promise<void> {
  if (ms <= 0) return Promise.resolve()
  return new Promise((resolve) => {
    const timer = setTimeout(() => {
      signal.removeEventListener("abort", onAbort)
      resolve()
    }, ms)
    function onAbort(): void {
      clearTimeout(timer)
      resolve()
    }
    signal.addEventListener("abort", onAbort, { once: true })
  })
}

async function exchangeWithChaos(
  request: FetchRequest,
  signal: AbortSignal,
): Promise<{ outcome: FetchOutcome; chaosNote?: string }> {
  if (chaos.latencyMs > 0) {
    await delay(chaos.latencyMs, signal)
    if (signal.aborted) {
      return { outcome: { tag: "err", val: "cancelled" } }
    }
  }

  if (chaos.offline) {
    return { outcome: { tag: "err", val: "connect" }, chaosNote: "offline" }
  }

  const blocked = classifyBlockedSubresource(request)
  if (blocked !== null) {
    return { outcome: { tag: "err", val: "connect" }, chaosNote: blocked }
  }

  if (chaos.force500) {
    return {
      outcome: {
        tag: "ok",
        val: {
          status: 500,
          http2: true,
          headers: [{ name: "content-type", value: "text/plain; charset=utf-8" }],
          body: new TextEncoder().encode("500 injected by tinybrowser lab chaos mode"),
        },
      },
      chaosNote: "forced 500",
    }
  }

  const outcome = await exchange(request, signal)
  if (chaos.stripCors && outcome.tag === "ok") {
    const filtered = outcome.val.headers.filter(
      (header) => !header.name.toLowerCase().startsWith("access-control-"),
    )
    const stripped = filtered.length !== outcome.val.headers.length
    return {
      outcome: {
        tag: "ok",
        val: { ...outcome.val, headers: filtered },
      },
      chaosNote: stripped ? "stripped CORS" : undefined,
    }
  }

  return { outcome }
}
