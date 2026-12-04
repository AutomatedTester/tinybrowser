import { describe, expect, test } from "bun:test";

import {
  BrowserDisposedError,
  createTinyBrowser,
  storageStateToWit,
  tabStateToWit,
} from "../src/index";
import type {
  FetchOutcome,
  StorageState,
  TabState,
  Transport,
} from "../src/index";
import {
  createMockModule,
  unusedModuleLoader,
} from "./mock-engine";
import type { MockScenario } from "./mock-engine";

function okOutcome(): FetchOutcome {
  return {
    tag: "ok",
    val: {
      status: 200,
      http2: false,
      headers: [],
      body: new Uint8Array(0),
    },
  };
}

function immediateTransport(): Transport {
  return { exchange: async () => okOutcome() };
}

function hangingTransport(onAbort: () => void): Transport {
  return {
    exchange: (_request, signal) =>
      new Promise((resolve) => {
        signal.addEventListener(
          "abort",
          () => {
            onAbort();
            resolve({ tag: "err", val: "cancelled" });
          },
          { once: true },
        );
      }),
  };
}

function delayedTransport(delayMs: number): Transport {
  return {
    exchange: async () => {
      await new Promise((resolve) => setTimeout(resolve, delayMs));
      return okOutcome();
    },
  };
}

interface CreateBrowserOptions {
  transport?: Transport;
  fonts?: readonly Uint8Array[];
  loadFonts?: () => Promise<readonly Uint8Array[]>;
}

async function createBrowser(
  scenario: MockScenario = {},
  options: CreateBrowserOptions = {},
) {
  const module = createMockModule(scenario);
  const browser = await createTinyBrowser({
    instantiate: module.instantiate,
    module: unusedModuleLoader,
    transport: options.transport ?? immediateTransport(),
    ...(options.fonts === undefined ? {} : { fonts: options.fonts }),
    ...(options.loadFonts === undefined
      ? {}
      : { loadFonts: options.loadFonts }),
  });
  return { browser, module };
}

describe("driver navigation", () => {
  test("pumps a new tab until load", async () => {
    const { browser, module } = await createBrowser();
    const context = browser.createContext({ userAgent: "test-agent" });
    const tab = context.openTab("http://tinybrowser.invalid/", "");

    const result = await tab.goto("https://example.com/");

    expect(result.ok).toBe(true);
    expect(result.reason).toBe("load");
    expect(result.url).toBe("https://example.com/");
    expect(result.steps).toBeGreaterThan(0);
    expect(context.userAgent()).toBe("test-agent");
    expect(module.state.tabs).toHaveLength(1);

    browser.dispose();
  });

  test("drains stale document events before a fresh navigation", async () => {
    const { browser, module } = await createBrowser({ staleEvents: true });
    const tab = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");

    await tab.goto("https://example.com/");

    expect(module.state.gotoSawPendingEvents).toBe(false);
    browser.dispose();
  });

  test("reports the last navigation response and clears it on mount", async () => {
    const headers = [
      { name: "content-type", value: "text/html" },
      { name: "x-trace", value: "abc" },
    ];
    const { browser } = await createBrowser({
      response: { status: 201, headers },
    });
    const tab = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");

    expect(tab.lastResponse()).toBeNull();

    const result = await tab.goto("https://example.com/");

    expect(result.ok).toBe(true);
    expect(result.status).toBe(201);
    expect(result.headers).toEqual(headers);
    expect(tab.lastResponse()).toEqual({
      url: "https://example.com/",
      status: 201,
      headers,
    });

    const mounted = await tab.mount("https://example.com/local", "<p>local</p>");

    expect(mounted.ok).toBe(true);
    expect(mounted.status).toBeUndefined();
    expect(mounted.headers).toBeUndefined();
    expect(tab.lastResponse()).toBeNull();
    browser.dispose();
  });

  test("can stop at DOMContentLoaded", async () => {
    const { browser } = await createBrowser();
    const tab = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");

    const result = await tab.goto("https://example.com/", {
      waitUntil: "domcontentloaded",
    });

    expect(result.reason).toBe("domcontentloaded");
    expect(result.ok).toBe(true);
    browser.dispose();
  });

  test("waits for an in-flight fetch before load settles", async () => {
    const { browser, module } = await createBrowser({ network: true });
    const tab = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");

    const result = await tab.goto("https://example.com/");

    expect(result.reason).toBe("load");
    expect(module.state.startFetchCalls).toHaveLength(1);
    expect(module.state.completions).toHaveLength(1);
    expect(browser.bridge.inFlightFor(tab.owner())).toBe(0);
    browser.dispose();
  });

  test("reports networkidle after a quiet network window", async () => {
    const { browser } = await createBrowser({ network: true });
    const tab = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");
    await tab.goto("https://example.com/");

    const idle = await tab.waitForIdle({
      waitUntil: "networkidle",
      timeoutMs: 3_000,
    });

    expect(idle.ok).toBe(true);
    expect(idle.reason).toBe("networkidle");
    browser.dispose();
  });

  test("reports quiet when load happened before the idle pump", async () => {
    const { browser } = await createBrowser();
    const tab = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");
    await tab.goto("https://example.com/");

    const idle = await tab.waitForIdle({ timeoutMs: 2_000 });

    expect(idle.ok).toBe(true);
    expect(idle.reason).toBe("quiet");
    browser.dispose();
  });

  test("times out and cancels in-flight fetches", async () => {
    let aborted = false;
    const { browser } = await createBrowser(
      { network: true, neverLoad: true, stepDelay: 5n },
      { transport: hangingTransport(() => { aborted = true; }) },
    );
    const tab = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");
    const owner = tab.owner();

    const result = await tab.goto("https://example.com/", { timeoutMs: 25 });

    expect(result.ok).toBe(false);
    expect(result.reason).toBe("timeout");
    expect(aborted).toBe(true);
    expect(browser.bridge.inFlightFor(owner)).toBe(0);
    browser.dispose();
  });

  test("aborts and cancels in-flight fetches on AbortSignal", async () => {
    let aborted = false;
    const { browser } = await createBrowser(
      { network: true, neverLoad: true, stepDelay: 5n },
      { transport: hangingTransport(() => { aborted = true; }) },
    );
    const tab = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");
    const owner = tab.owner();
    const controller = new AbortController();
    const pending = tab.goto("https://example.com/", {
      signal: controller.signal,
      timeoutMs: 1_000,
    });
    setTimeout(() => controller.abort(), 10);

    const result = await pending;

    expect(result.reason).toBe("aborted");
    expect(aborted).toBe(true);
    expect(browser.bridge.inFlightFor(owner)).toBe(0);
    browser.dispose();
  });

  test("stops at maxSteps", async () => {
    const { browser } = await createBrowser({
      neverLoad: true,
      stepDelay: 0n,
      htmlText: "",
    });
    const tab = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");

    const result = await tab.goto("https://example.com/", { maxSteps: 5 });

    expect(result.ok).toBe(false);
    expect(result.reason).toBe("step-cap");
    expect(result.steps).toBe(5);
    browser.dispose();
  });

  test("stops at maxIdleSteps", async () => {
    const { browser } = await createBrowser({
      neverLoad: true,
      stepDelay: 0n,
    });
    const tab = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");

    const result = await tab.goto("https://example.com/", {
      maxIdleSteps: 3,
    });

    expect(result.ok).toBe(false);
    expect(result.reason).toBe("step-cap");
    expect(result.steps).toBe(4);
    browser.dispose();
  });

  test("settles networkidle without exhausting maxIdleSteps", async () => {
    const { browser } = await createBrowser({ network: true });
    const tab = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");
    await tab.goto("https://example.com/");

    const result = await tab.waitForIdle({
      waitUntil: "networkidle",
      maxIdleSteps: 3,
      timeoutMs: 5_000,
    });

    expect(result.ok).toBe(true);
    expect(result.reason).toBe("networkidle");
    expect(result.idleSteps).toBeGreaterThan(0);
    browser.dispose();
  });

  test("settles networkidle with zero-delay steps and a small idle budget", async () => {
    const { browser } = await createBrowser({
      network: true,
      stepDelay: 0n,
    });
    const tab = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");

    const result = await tab.goto("https://example.com/", {
      waitUntil: "networkidle",
      maxIdleSteps: 3,
      timeoutMs: 5_000,
    });

    expect(result.ok).toBe(true);
    expect(result.reason).toBe("networkidle");
    expect(result.idleSteps).toBeGreaterThan(0);
    browser.dispose();
  });

  test("a committed load that never fires load stops at the step cap", async () => {
    const { browser } = await createBrowser({
      neverLoad: true,
      stepDelay: 1n,
      htmlText: "content",
    });
    const tab = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");

    const result = await tab.goto("https://example.com/", {
      maxIdleSteps: 3,
      timeoutMs: 2_000,
    });

    expect(result.ok).toBe(false);
    expect(result.reason).toBe("step-cap");
    browser.dispose();
  });

  test("yields to a pending fetch instead of exhausting maxSteps at zero delay", async () => {
    const { browser } = await createBrowser(
      { network: true, neverLoad: true, stepDelay: 0n },
      { transport: hangingTransport(() => {}) },
    );
    const tab = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");

    const result = await tab.goto("https://example.com/", {
      maxSteps: 100,
      timeoutMs: 200,
    });

    expect(result.ok).toBe(false);
    expect(result.reason).toBe("timeout");
    expect(result.steps).toBeLessThan(100);
    browser.dispose();
  });

  test("a settled fetch wakes the pump before the poll slice ends", async () => {
    const { browser } = await createBrowser(
      { network: true },
      { transport: delayedTransport(30) },
    );
    const tab = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");

    const result = await tab.goto("https://example.com/", {
      timeoutMs: 5_000,
    });

    expect(result.ok).toBe(true);
    expect(result.reason).toBe("load");
    expect(result.elapsedMs).toBeLessThan(200);
    browser.dispose();
  });

  test("starts the networkidle window when a delayed fetch finishes", async () => {
    const { browser } = await createBrowser(
      { network: true },
      { transport: delayedTransport(400) },
    );
    const tab = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");

    const result = await tab.goto("https://example.com/", {
      waitUntil: "networkidle",
      timeoutMs: 5_000,
    });

    expect(result.ok).toBe(true);
    expect(result.reason).toBe("networkidle");
    expect(result.elapsedMs).toBeGreaterThanOrEqual(900);
    browser.dispose();
  });

  test("surfaces navigation-failed events", async () => {
    const { browser } = await createBrowser({ navigationError: "boom" });
    const tab = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");

    const result = await tab.goto("https://example.com/");

    expect(result.ok).toBe(false);
    expect(result.reason).toBe("navigation-failed");
    expect(result.error).toBe("boom");
    browser.dispose();
  });

  test("reports a missing history entry from back", async () => {
    const { browser } = await createBrowser();
    const tab = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");

    const result = await tab.back();

    expect(result.ok).toBe(false);
    expect(result.reason).toBe("navigation-failed");
    expect(result.error).toBe("no previous history entry");
    browser.dispose();
  });
});

describe("driver lifecycle", () => {
  test("isolates in-flight fetches per tab owner", async () => {
    let aborts = 0;
    const { browser } = await createBrowser(
      { network: true, neverLoad: true, stepDelay: 5n },
      { transport: hangingTransport(() => { aborts += 1; }) },
    );
    const first = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");
    const second = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");
    const firstOwner = first.owner();
    const secondOwner = second.owner();

    first.raw.goto("https://one.example/");
    second.raw.goto("https://two.example/");

    expect(browser.bridge.inFlightFor(firstOwner)).toBe(1);
    expect(browser.bridge.inFlightFor(secondOwner)).toBe(1);

    first.dispose();

    expect(aborts).toBe(1);
    expect(browser.bridge.inFlightFor(firstOwner)).toBe(0);
    expect(browser.bridge.inFlightFor(secondOwner)).toBe(1);

    browser.dispose();
    expect(aborts).toBe(2);
    expect(browser.bridge.inFlightFor(secondOwner)).toBe(0);
  });

  test("loads lazy fonts once before the first render", async () => {
    let loads = 0;
    const { browser, module } = await createBrowser(
      {},
      {
        fonts: [new Uint8Array([1])],
        loadFonts: async () => {
          loads += 1;
          return [new Uint8Array([2])];
        },
      },
    );
    const tab = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");

    expect(module.state.fonts).toHaveLength(1);

    await tab.render(2, 2);

    expect(loads).toBe(1);
    expect(module.state.fonts).toHaveLength(2);

    await tab.render(2, 2);

    expect(loads).toBe(1);
    expect(module.state.fonts).toHaveLength(2);
    expect(module.state.renderCalls).toBe(2);
    browser.dispose();
  });

  test("dispose stops the engine and rejects later use", async () => {
    let aborted = false;
    const { browser, module } = await createBrowser(
      { network: true, neverLoad: true, stepDelay: 5n },
      { transport: hangingTransport(() => { aborted = true; }) },
    );
    const tab = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");
    const owner = tab.owner();
    tab.raw.goto("https://example.com/");

    browser.dispose();

    expect(aborted).toBe(true);
    expect(browser.bridge.inFlightFor(owner)).toBe(0);
    expect(module.state.stopCalls).toBe(1);
    expect(() => browser.createContext()).toThrow(BrowserDisposedError);
    expect(() => tab.url()).toThrow(BrowserDisposedError);
  });

  test("tracks disposal on the browser, context, and tab", async () => {
    const { browser } = await createBrowser();
    const firstContext = browser.createContext();
    const firstTab = firstContext.openTab();
    const secondContext = browser.createContext();
    const secondTab = secondContext.openTab();

    expect(browser.isDisposed()).toBe(false);
    expect(firstContext.isDisposed()).toBe(false);
    expect(firstTab.isDisposed()).toBe(false);
    expect(secondContext.isDisposed()).toBe(false);
    expect(secondTab.isDisposed()).toBe(false);

    firstTab.dispose();

    expect(firstTab.isDisposed()).toBe(true);
    expect(firstContext.isDisposed()).toBe(false);

    firstContext.dispose();

    expect(firstContext.isDisposed()).toBe(true);

    browser.dispose();

    expect(browser.isDisposed()).toBe(true);
    expect(secondContext.isDisposed()).toBe(true);
    expect(secondTab.isDisposed()).toBe(true);
  });

  test("forwards init scripts to the raw context and tab", async () => {
    const { browser, module } = await createBrowser();
    const context = browser.createContext();
    const tab = context.openTab();

    context.addInitScript("window.context = 1;");
    tab.addInitScript("window.tab = 1;");

    expect(module.state.contextInitScripts).toEqual(["window.context = 1;"]);
    expect(module.state.tabInitScripts).toEqual(["window.tab = 1;"]);

    browser.dispose();

    expect(() => context.addInitScript("late")).toThrow(BrowserDisposedError);
    expect(() => tab.addInitScript("late")).toThrow(BrowserDisposedError);
  });

  test("waitForWake resolves early when the tab's fetch settles", async () => {
    const { browser } = await createBrowser(
      { network: true },
      { transport: delayedTransport(30) },
    );
    const tab = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");
    tab.raw.goto("https://example.com/");

    const startedAt = performance.now();
    await tab.waitForWake(5_000);
    const elapsedMs = performance.now() - startedAt;

    expect(elapsedMs).toBeLessThan(1_000);
    expect(browser.bridge.inFlightFor(tab.owner())).toBe(0);
    browser.dispose();
  });

  test("dispatches double-click input events", async () => {
    const { browser, module } = await createBrowser();
    const tab = browser.createContext().openTab();
    const event = {
      tag: "double-click" as const,
      val: { x: 4, y: 5, button: 0 },
    };

    tab.dispatchInput(event);

    expect(module.state.inputEvents).toEqual([event]);
    browser.dispose();
  });

  test("wires storage state in and out of a context", async () => {
    const { browser, module } = await createBrowser();
    const state: StorageState = {
      cookies: [
        {
          name: "session",
          value: "abc",
          domain: "example.com",
          path: "/",
          expires: -1,
          httpOnly: true,
          secure: true,
          sameSite: "Lax",
          hostOnly: true,
        },
      ],
      origins: [
        {
          origin: "https://example.com",
          localStorage: [{ name: "theme", value: "dark" }],
        },
      ],
      indexedDB: [],
    };

    const context = browser.createContext({ storageState: state });

    expect(module.state.importedStorageStates).toEqual([
      storageStateToWit(state),
    ]);
    expect(context.exportStorageState()).toEqual(state);
    expect(context.cookies()).toEqual(state.cookies);
    expect(context.localStorage("https://example.com")).toEqual([
      { key: "theme", value: "dark" },
    ]);
    browser.dispose();
  });

  test("decodes DOMString storage keys and values for callers", async () => {
    const { browser, module } = await createBrowser();
    const localKey = 'k"\n\uD800';
    const localValue = 'v"\n\uDC00';
    const context = browser.createContext({
      storageState: {
        cookies: [],
        origins: [
          {
            origin: "https://example.com",
            localStorage: [{ name: localKey, value: localValue }],
          },
        ],
        indexedDB: [],
      },
    });

    expect(module.state.importedStorageStates[0]?.localStorage[0]?.entries).toEqual(
      [
        {
          key: JSON.stringify(localKey),
          value: JSON.stringify(localValue),
        },
      ],
    );
    expect(context.localStorage("https://example.com")).toEqual([
      { key: localKey, value: localValue },
    ]);

    const sessionKey = 's"\n\uD800';
    const sessionValue = 't"\n\uDC00';
    const tab = context.openTab("http://tinybrowser.invalid/", "");
    tab.importTabState({
      url: "https://example.com/",
      history: [{ tag: "remote", val: "https://example.com/" }],
      historyIndex: 0,
      sessionStorage: [
        {
          origin: "https://example.com",
          entries: [{ key: sessionKey, value: sessionValue }],
        },
      ],
    });

    expect(module.state.importedTabStates[0]?.sessionStorage[0]?.entries).toEqual([
      {
        key: JSON.stringify(sessionKey),
        value: JSON.stringify(sessionValue),
      },
    ]);
    expect(tab.sessionStorage("https://example.com")).toEqual([
      { key: sessionKey, value: sessionValue },
    ]);
    browser.dispose();
  });

  test("maps evalBounded and tab state through the public types", async () => {
    const { browser, module } = await createBrowser();
    const tab = browser
      .createContext()
      .openTab("http://tinybrowser.invalid/", "");
    const state: TabState = {
      url: "https://example.com/next",
      history: [
        { tag: "remote", val: "https://example.com/" },
        { tag: "remote", val: "https://example.com/next" },
      ],
      historyIndex: 1,
      sessionStorage: [
        {
          origin: "https://example.com",
          entries: [{ key: "step", value: "1" }],
        },
      ],
    };

    expect(tab.evalBounded("1 + 1", 250)).toBe("1 + 1");
    expect(module.state.evalBoundedCalls).toEqual([
      { source: "1 + 1", timeoutMs: 250n },
    ]);

    tab.importTabState(state);
    expect(module.state.importedTabStates).toEqual([tabStateToWit(state)]);
    expect(tab.exportTabState()).toEqual(state);

    const restored = await tab.restoreTabState(state, { timeoutMs: 2_000 });
    expect(restored.ok).toBe(true);
    expect(restored.reason).toBe("load");
    expect(restored.url).toBe("https://example.com/next");
    expect(module.state.reloadCalls).toBe(1);
    expect(tab.exportTabState()).toEqual(state);
    browser.dispose();
  });

  test("openTab defaults to a blank document", async () => {
    const { browser, module } = await createBrowser();
    const tab = browser.createContext().openTab();

    expect(module.state.tabs).toHaveLength(1);
    expect(tab.url()).toBe("about:blank");
    expect(tab.exportTabState()).toEqual({
      url: "about:blank",
      history: [{ tag: "remote", val: "about:blank" }],
      historyIndex: 0,
      sessionStorage: [],
    });
    browser.dispose();
  });

  test("reload pumps a fresh navigation without touching history", async () => {
    const { browser, module } = await createBrowser();
    const tab = browser.createContext().openTab();

    const result = await tab.reload({ waitUntil: "load" });

    expect(result.ok).toBe(true);
    expect(result.reason).toBe("load");
    expect(result.url).toBe("about:blank");
    expect(module.state.reloadCalls).toBe(1);
    expect(tab.exportTabState().history).toEqual([
      { tag: "remote", val: "about:blank" },
    ]);
    browser.dispose();
  });
});
