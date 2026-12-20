import type * as Clock from "effect/Clock";

import type { ClockRestorePolicy, GuestClockReading } from "./snapshot.js";

const NANOS_PER_MILLI = 1_000_000n;

function advanceNanos(fromWallMs: number, toWallMs: number): bigint {
  const deltaMs = toWallMs - fromWallMs;
  if (deltaMs <= 0) return 0n;
  return BigInt(Math.floor(deltaMs)) * NANOS_PER_MILLI;
}

export class GuestClock {
  readonly #host: Clock.Clock;
  #monotonicOffsetNs = 0n;
  #wallOffsetMs = 0;

  constructor(host: Clock.Clock) {
    this.#host = host;
  }

  rebaseForRestore(frozen: GuestClockReading, policy: ClockRestorePolicy): void {
    const hostMonotonicNs = this.#host.monotonicTimeNanosUnsafe();
    const hostWallMs = this.#host.currentTimeMillisUnsafe();
    const targetWallMs =
      policy.kind === "keep-frozen"
        ? frozen.wallMs
        : policy.kind === "advance-to-host"
          ? hostWallMs
          : policy.epochMillis;
    const targetMonotonicNs =
      frozen.monotonicNs + advanceNanos(frozen.wallMs, targetWallMs);
    this.#monotonicOffsetNs = targetMonotonicNs - hostMonotonicNs;
    this.#wallOffsetMs = targetWallMs - hostWallMs;
  }

  monotonicNs(): bigint {
    return this.#host.monotonicTimeNanosUnsafe() + this.#monotonicOffsetNs;
  }

  wallMs(): number {
    return this.#host.currentTimeMillisUnsafe() + this.#wallOffsetMs;
  }

  read(): GuestClockReading {
    return { monotonicNs: this.monotonicNs(), wallMs: this.wallMs() };
  }
}
