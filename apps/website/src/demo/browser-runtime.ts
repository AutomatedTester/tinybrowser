import * as Effect from "effect/Effect"
import * as Layer from "effect/Layer"
import * as Atom from "effect/reactivity/Atom"
import * as AtomRegistry from "effect/reactivity/AtomRegistry"

import { hopsAtom } from "./hops"
import { createWorkerBrowser, type WorkerExtension } from "./worker/client"

export const browserRuntime = Atom.runtime(Layer.empty)

export const browserAtom = browserRuntime
  .atom(
    Effect.gen(function* () {
      const registry = yield* AtomRegistry.AtomRegistry
      const browser = createWorkerBrowser({
        onHopStart: (info) => {
          registry.update(hopsAtom, (hops) =>
            new Map(hops).set(info.id, {
              id: info.id,
              owner: info.owner,
              method: info.method,
              url: info.url,
            }),
          )
        },
        onHopSettled: (record) => {
          registry.update(hopsAtom, (hops) =>
            new Map(hops).set(record.id, {
              id: record.id,
              owner: record.owner,
              method: record.method,
              url: record.url,
              record,
            }),
          )
        },
      })
      const fontUrl = document.querySelector<HTMLLinkElement>(
        'link[rel="preload"][as="font"]',
      )?.href
      yield* Effect.tryPromise({
        try: () => (fontUrl === undefined ? browser.init() : browser.init({ fontUrl })),
        catch: (cause: unknown) => cause,
      })
      return browser
    }),
  )
  .pipe(Atom.keepAlive)

export const ubolAtom = browserRuntime
  .fn<boolean>()((enabled, get) =>
    Effect.gen(function* () {
      const browser = yield* get.result(browserAtom)
      return yield* Effect.tryPromise({
        try: (): Promise<WorkerExtension | null> => browser.setUbolEnabled(enabled),
        catch: (cause: unknown) => cause,
      })
    }),
  )
  .pipe(Atom.keepAlive)
