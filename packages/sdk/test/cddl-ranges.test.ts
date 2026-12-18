import { describe, expect, test } from "vitest"

import * as Schema from "effect/Schema"

import { BidiBrowsingContextImageFormat, BidiEmulationGeolocationCoordinates } from "../src/generated/bidi.ts"

// https://www.rfc-editor.org/rfc/rfc8610#section-2.2.2.1
describe("CDDL numeric ranges", () => {
  test("a float range accepts a fraction", () => {
    const decode = Schema.decodeUnknownSync(BidiBrowsingContextImageFormat)
    expect(decode({ type: "image/jpeg", quality: 0.5 })).toEqual({ type: "image/jpeg", quality: 0.5 })
    expect(() => decode({ type: "image/jpeg", quality: 1.5 })).toThrow()
  })

  test("an exclusive range keeps its lower bound and drops its upper bound", () => {
    const decode = Schema.decodeUnknownSync(BidiEmulationGeolocationCoordinates)
    expect(decode({ latitude: 0, longitude: 0, heading: 0 })).toEqual({ latitude: 0, longitude: 0, heading: 0 })
    expect(() => decode({ latitude: 0, longitude: 0, heading: 360 })).toThrow()
  })
})
