import { describe, expect, test } from "bun:test";

import type { NavigationResult } from "@tinybrowser/wasm";

import {
  evalNavigationOptions,
  evalPage,
  pageOutput,
  type EvalTarget,
} from "../navigation.js";

function navigationResult(
  overrides: Partial<NavigationResult> = {},
): NavigationResult {
  return {
    ok: true,
    reason: "load",
    url: "https://example.com/",
    steps: 2,
    idleSteps: 1,
    elapsedMs: 10,
    ...overrides,
  };
}

function recordingTarget(): {
  calls: Array<{ source: string; timeoutMs: number }>;
  target: EvalTarget;
} {
  const calls: Array<{ source: string; timeoutMs: number }> = [];
  return {
    calls,
    target: {
      evalBounded(source, timeoutMs) {
        calls.push({ source, timeoutMs });
        return `${source}:${timeoutMs}`;
      },
    },
  };
}

describe("browse eval", () => {
  test("maps waitUntil and navigationTimeoutMs without the eval budget", () => {
    const controller = new AbortController();
    const options = evalNavigationOptions(
      {
        waitUntil: "networkidle",
        evalTimeoutMs: 9,
        navigationTimeoutMs: 1_234,
      },
      controller.signal,
    );

    expect(options).toEqual({
      waitUntil: "networkidle",
      timeoutMs: 1_234,
      signal: controller.signal,
    });
  });

  test("leaves the navigation budget unset when only an eval budget is given", () => {
    const controller = new AbortController();
    const options = evalNavigationOptions(
      { evalTimeoutMs: 9 },
      controller.signal,
    );

    expect("timeoutMs" in options).toBe(false);
    expect("waitUntil" in options).toBe(false);
    expect(options.signal).toBe(controller.signal);
  });

  test("evaluates with the default budget when no navigation happened", () => {
    const { calls, target } = recordingTarget();

    const output = evalPage(target, { script: "1 + 1" }, undefined);

    expect(calls).toEqual([{ source: "1 + 1", timeoutMs: 5000 }]);
    expect(output).toEqual({ result: "1 + 1:5000" });
  });

  test("evaluates with the eval budget and keeps a successful navigation", () => {
    const { calls, target } = recordingTarget();

    const output = evalPage(
      target,
      { script: "document.title", evalTimeoutMs: 250 },
      navigationResult({ idleSteps: 7 }),
    );

    expect(calls).toEqual([{ source: "document.title", timeoutMs: 250 }]);
    expect(output.result).toBe("document.title:250");
    expect(output.navigation).toEqual({
      ok: true,
      reason: "load",
      url: "https://example.com/",
      steps: 2,
      idleSteps: 7,
      elapsedMs: 10,
    });
  });

  test("skips evaluation when navigation fails and keeps the navigation error", () => {
    const { calls, target } = recordingTarget();

    const output = evalPage(
      target,
      { script: "document.title" },
      navigationResult({
        ok: false,
        reason: "navigation-failed",
        error: "boom",
      }),
    );

    expect(calls).toEqual([]);
    expect("result" in output).toBe(false);
    expect(output.navigation?.ok).toBe(false);
    expect(output.navigation?.reason).toBe("navigation-failed");
    expect(output.navigation?.error).toBe("boom");
  });

  test("passes idleSteps through the page output", () => {
    const output = pageOutput(
      "session",
      "main",
      { url: "https://example.com/", title: "Example", text: "Hello" },
      navigationResult({ idleSteps: 5 }),
    );

    expect(output.idleSteps).toBe(5);
    expect(output.steps).toBe(2);
  });
});
