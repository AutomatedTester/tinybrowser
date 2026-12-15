import { Bidi } from "../../bidi-service.ts"
import { makeBidiPromiseClient } from "../generated/bidi.ts";
import type { BidiInterface } from "../generated/bidi.ts";
import { connectService, type ConnectOptions, type Target } from "../internal/connect.ts"

export type { ConnectOptions }

export type BidiTarget = Target

export function connect(target: BidiTarget): Promise<BidiInterface> {
  return connectService(target, Bidi.layer, async (runtime) =>
    makeBidiPromiseClient(await runtime.runPromise(Bidi), runtime),
  )
}
