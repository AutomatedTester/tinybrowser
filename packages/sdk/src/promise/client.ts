import { Cdp } from "../service.ts"
import { makeClient } from "./generated/cdp.ts";
import type { Interface } from "./generated/cdp.ts";
import { connectService, type ConnectOptions, type Target } from "./internal/connect.ts"

export type { ConnectOptions }

export type CdpTarget = Target

export function connect(target: CdpTarget): Promise<Interface> {
  return connectService(target, Cdp.layer, async (runtime) =>
    makeClient(await runtime.runPromise(Cdp), runtime),
  )
}
