import {
  cookieFromWit,
  decodeDomString,
  storageStateFromWit,
  storageStateToWit,
  tabStateFromWit,
  tabStateToWit,
} from "./state.js";
import { BrowserDisposedError } from "./types.js";
import type {
  BudgetOptions,
  CoreModuleLoader,
  EngineExports,
  InputEvent,
  Instantiate,
  NavigationReason,
  NavigationResponse,
  NavigationResult,
  RawContext,
  RawEngine,
  RawTab,
  RenderedFrame,
  StepResult,
  StorageCookie,
  StorageEntry,
  StorageState,
  TabState,
  WaitUntil,
} from "./types.js";
import { HostBridge } from "./transport.js";
import type { Transport } from "./transport.js";
import { createMinimalWasi } from "./wasi.js";
import type { WasiImports } from "./wasi.js";

export const HOST_INTERFACE = "tinybrowser:browser/host";

export const DEFAULT_NAVIGATION_BUDGET = {
  timeoutMs: 25_000,
  maxSteps: 10_000,
  maxIdleSteps: 400,
} as const;

const POST_MOUNT_SETTLE_MS = 350;
const PUMP_SLICE_MS = 250;
const MIN_LOAD_TICK_MS = 50;
const NETWORK_IDLE_MS = 500;

export interface TinyBrowserOptions {
  instantiate: Instantiate;
  module: CoreModuleLoader;
  transport: Transport;
  wasi?: WasiImports;
  fonts?: readonly Uint8Array[];
  loadFonts?: () => Promise<readonly Uint8Array[]>;
  onWake?: (owner: bigint) => void;
  onError?: (error: unknown) => void;
}

export interface CreateContextOptions {
  userAgent?: string;
  storageState?: StorageState;
}

export interface NavigationOptions extends BudgetOptions {
  waitUntil?: WaitUntil;
}

export interface IdleOptions extends BudgetOptions {
  waitUntil?: "networkidle" | "quiet";
}

interface BrowserContextInit {
  raw: RawContext;
  bridge: HostBridge;
  wakeups: OwnerWakeups;
  ensureFonts: () => Promise<void>;
  onDispose: () => void;
}

interface BrowserTabInit {
  raw: RawTab;
  bridge: HostBridge;
  wakeups: OwnerWakeups;
  ensureFonts: () => Promise<void>;
  onDispose: () => void;
}

class OwnerWakeups {
  readonly #waiters = new Map<bigint, Set<() => void>>();

  wake(owner: bigint): void {
    const waiters = this.#waiters.get(owner);
    if (waiters === undefined) return;
    this.#waiters.delete(owner);
    for (const resolve of waiters) resolve();
  }

  wait(
    owner: bigint,
    milliseconds: number,
    signal?: AbortSignal,
  ): Promise<void> {
    if (signal?.aborted === true) return Promise.resolve();
    return new Promise((resolve) => {
      let timer: ReturnType<typeof setTimeout> | undefined;
      let settled = false;
      const finish = (): void => {
        if (settled) return;
        settled = true;
        if (timer !== undefined) clearTimeout(timer);
        if (signal !== undefined) signal.removeEventListener("abort", finish);
        const waiters = this.#waiters.get(owner);
        if (waiters !== undefined) {
          waiters.delete(finish);
          if (waiters.size === 0) this.#waiters.delete(owner);
        }
        resolve();
      };

      timer = setTimeout(finish, milliseconds);
      let waiters = this.#waiters.get(owner);
      if (waiters === undefined) {
        waiters = new Set();
        this.#waiters.set(owner, waiters);
      }
      waiters.add(finish);
      if (signal !== undefined) {
        signal.addEventListener("abort", finish, { once: true });
        if (signal.aborted) finish();
      }
    });
  }
}

function nowMs(): number {
  return typeof performance === "undefined" ? Date.now() : performance.now();
}

function formatError(error: unknown): string {
  if (error instanceof Error) {
    const payload: unknown = Reflect.get(error, "payload");
    return payload === undefined
      ? error.message
      : `${error.message}: ${String(payload)}`;
  }
  return typeof error === "string" ? error : String(error);
}

function safeTabUrl(tab: RawTab): string {
  try {
    return tab.url();
  } catch {
    return "";
  }
}

function tabHasContent(tab: RawTab): boolean {
  try {
    return tab.text().trim().length > 0;
  } catch {
    return false;
  }
}

function budgetValue(
  value: number | undefined,
  fallback: number,
  name: string,
): number {
  if (value === undefined) return fallback;
  if (!Number.isSafeInteger(value) || value <= 0) {
    throw new RangeError(`${name} must be a positive safe integer`);
  }
  return value;
}

function dimension(value: number, name: string): number {
  if (!Number.isSafeInteger(value) || value <= 0 || value > 4_294_967_295) {
    throw new RangeError(`${name} must be a positive 32-bit integer`);
  }
  return value;
}

export class TinyBrowser {
  readonly raw: RawEngine;
  readonly bridge: HostBridge;
  readonly #root: EngineExports;
  readonly #wakeups: OwnerWakeups;
  readonly #contexts = new Set<BrowserContext>();
  readonly #loadFonts: (() => Promise<readonly Uint8Array[]>) | undefined;
  #fontsLoading: Promise<void> | undefined;
  #fontsLoaded = false;
  #fontFamilyCount = 0;
  #disposed = false;

  constructor(
    root: EngineExports,
    bridge: HostBridge,
    wakeups: OwnerWakeups,
    options: TinyBrowserOptions,
  ) {
    this.#root = root;
    this.raw = root.engine;
    this.bridge = bridge;
    this.#wakeups = wakeups;
    this.#loadFonts = options.loadFonts;
    for (const font of options.fonts ?? []) {
      this.#fontFamilyCount += this.raw.registerFont(font);
    }
  }

  get fontFamilyCount(): number {
    return this.#fontFamilyCount;
  }

  createContext(options: CreateContextOptions = {}): BrowserContext {
    this.#assertLive();
    const witState =
      options.storageState === undefined
        ? undefined
        : storageStateToWit(options.storageState);
    const rawContext = new this.raw.Context(options.userAgent);
    let context: BrowserContext;
    context = new BrowserContext({
      raw: rawContext,
      bridge: this.bridge,
      wakeups: this.#wakeups,
      ensureFonts: () => this.#ensureLazyFonts(),
      onDispose: () => {
        this.#contexts.delete(context);
      },
    });
    if (witState !== undefined) rawContext.importStorageState(witState);
    this.#contexts.add(context);
    return context;
  }

  registerFont(data: Uint8Array): number {
    this.#assertLive();
    const families = this.raw.registerFont(data);
    this.#fontFamilyCount += families;
    return families;
  }

  isDisposed(): boolean {
    return this.#disposed;
  }

  dispose(): void {
    if (this.#disposed) return;
    this.#disposed = true;
    this.bridge.cancelAll();
    for (const context of [...this.#contexts]) context.dispose();
    this.#contexts.clear();
    this.#root._util?.stop?.();
  }

  [Symbol.dispose](): void {
    this.dispose();
  }

  async #ensureLazyFonts(): Promise<void> {
    if (this.#fontsLoaded) return;
    if (this.#fontsLoading === undefined) {
      this.#fontsLoading = (async () => {
        if (this.#loadFonts !== undefined) {
          for (const font of await this.#loadFonts()) {
            this.registerFont(font);
          }
        }
        this.#fontsLoaded = true;
      })();
    }
    await this.#fontsLoading;
  }

  #assertLive(): void {
    if (this.#disposed) throw new BrowserDisposedError("TinyBrowser");
  }
}

export class BrowserContext {
  readonly raw: RawContext;
  readonly #bridge: HostBridge;
  readonly #wakeups: OwnerWakeups;
  readonly #ensureFonts: () => Promise<void>;
  readonly #onDispose: () => void;
  readonly #tabs = new Set<BrowserTab>();
  #disposed = false;

  constructor(init: BrowserContextInit) {
    this.raw = init.raw;
    this.#bridge = init.bridge;
    this.#wakeups = init.wakeups;
    this.#ensureFonts = init.ensureFonts;
    this.#onDispose = init.onDispose;
  }

  userAgent(): string {
    this.#assertLive();
    return this.raw.userAgent();
  }

  openTab(url = "about:blank", html = ""): BrowserTab {
    this.#assertLive();
    const rawTab = this.raw.openTab(url, html);
    let tab: BrowserTab;
    tab = new BrowserTab({
      raw: rawTab,
      bridge: this.#bridge,
      wakeups: this.#wakeups,
      ensureFonts: this.#ensureFonts,
      onDispose: () => {
        this.#tabs.delete(tab);
      },
    });
    this.#tabs.add(tab);
    return tab;
  }

  cookies(): StorageCookie[] {
    this.#assertLive();
    return this.raw.cookies().map(cookieFromWit);
  }

  setCookie(url: string, header: string): boolean {
    this.#assertLive();
    return this.raw.setCookie(url, header);
  }

  clearCookies(): void {
    this.#assertLive();
    this.raw.clearCookies();
  }

  localStorage(origin: string): StorageEntry[] {
    this.#assertLive();
    return this.raw.localStorage(origin).map(({ key, value }) => ({
      key: decodeDomString(key),
      value: decodeDomString(value),
    }));
  }

  clearLocalStorage(origin: string): void {
    this.#assertLive();
    this.raw.clearLocalStorage(origin);
  }

  exportStorageState(): StorageState {
    this.#assertLive();
    return storageStateFromWit(this.raw.exportStorageState());
  }

  importStorageState(state: StorageState): void {
    this.#assertLive();
    this.raw.importStorageState(storageStateToWit(state));
  }

  addInitScript(script: string): void {
    this.#assertLive();
    if (this.raw.addInitScript === undefined) {
      throw new Error(
        "this tinybrowser component does not expose addInitScript",
      );
    }
    this.raw.addInitScript(script);
  }

  isDisposed(): boolean {
    return this.#disposed;
  }

  dispose(): void {
    if (this.#disposed) return;
    this.#disposed = true;
    for (const tab of [...this.#tabs]) tab.dispose();
    this.#tabs.clear();
    this.raw[Symbol.dispose]?.();
    this.#onDispose();
  }

  [Symbol.dispose](): void {
    this.dispose();
  }

  #assertLive(): void {
    if (this.#disposed) throw new BrowserDisposedError("BrowserContext");
  }
}

export class BrowserTab {
  readonly raw: RawTab;
  readonly #bridge: HostBridge;
  readonly #wakeups: OwnerWakeups;
  readonly #ensureFonts: () => Promise<void>;
  readonly #onDispose: () => void;
  readonly #owner: bigint;
  #disposed = false;

  constructor(init: BrowserTabInit) {
    this.raw = init.raw;
    this.#bridge = init.bridge;
    this.#wakeups = init.wakeups;
    this.#ensureFonts = init.ensureFonts;
    this.#onDispose = init.onDispose;
    this.#owner = init.raw.owner();
  }

  owner(): bigint {
    this.#assertLive();
    return this.#owner;
  }

  url(): string {
    this.#assertLive();
    return this.raw.url();
  }

  title(): string {
    this.#assertLive();
    return this.raw.title();
  }

  text(): string {
    this.#assertLive();
    return this.raw.text();
  }

  userAgent(): string {
    this.#assertLive();
    return this.raw.userAgent();
  }

  setUserAgent(value?: string): void {
    this.#assertLive();
    this.raw.setUserAgent(value);
  }

  canGoBack(): boolean {
    this.#assertLive();
    return this.raw.canGoBack();
  }

  canGoForward(): boolean {
    this.#assertLive();
    return this.raw.canGoForward();
  }

  goto(url: string, options: NavigationOptions = {}): Promise<NavigationResult> {
    this.#assertLive();
    const startedAt = nowMs();
    try {
      this.raw.events();
      this.raw.goto(url);
    } catch (error) {
      return Promise.resolve(
        this.#failureResult(startedAt, "navigation-failed", formatError(error)),
      );
    }
    return this.#pump(true, options, "load", startedAt);
  }

  mount(
    url: string,
    html: string,
    options: NavigationOptions = {},
  ): Promise<NavigationResult> {
    this.#assertLive();
    const startedAt = nowMs();
    try {
      this.raw.events();
      this.raw.mount(url, html);
    } catch (error) {
      return Promise.resolve(
        this.#failureResult(startedAt, "navigation-failed", formatError(error)),
      );
    }
    return this.#pump(true, options, "load", startedAt);
  }

  back(options: NavigationOptions = {}): Promise<NavigationResult> {
    this.#assertLive();
    const startedAt = nowMs();
    let moved: boolean;
    try {
      this.raw.events();
      moved = this.raw.back();
    } catch (error) {
      return Promise.resolve(
        this.#failureResult(startedAt, "navigation-failed", formatError(error)),
      );
    }
    if (!moved) {
      return Promise.resolve(
        this.#failureResult(
          startedAt,
          "navigation-failed",
          "no previous history entry",
        ),
      );
    }
    return this.#pump(true, options, "load", startedAt);
  }

  forward(options: NavigationOptions = {}): Promise<NavigationResult> {
    this.#assertLive();
    const startedAt = nowMs();
    let moved: boolean;
    try {
      this.raw.events();
      moved = this.raw.forward();
    } catch (error) {
      return Promise.resolve(
        this.#failureResult(startedAt, "navigation-failed", formatError(error)),
      );
    }
    if (!moved) {
      return Promise.resolve(
        this.#failureResult(
          startedAt,
          "navigation-failed",
          "no next history entry",
        ),
      );
    }
    return this.#pump(true, options, "load", startedAt);
  }

  waitForIdle(options: IdleOptions = {}): Promise<NavigationResult> {
    this.#assertLive();
    const startedAt = nowMs();
    return this.#pump(
      false,
      { ...options, waitUntil: options.waitUntil ?? "quiet" },
      "quiet",
      startedAt,
    );
  }

  step(): StepResult {
    this.#assertLive();
    const delay = this.raw.step();
    const events = this.raw.events();
    const inFlight = this.#bridge.inFlightFor(this.#owner);
    const delayMs = delay === undefined ? null : Number(delay);
    return {
      delayMs,
      events,
      inFlight,
      url: safeTabUrl(this.raw),
      settled: delayMs === null && inFlight === 0,
    };
  }

  eval(source: string): string {
    this.#assertLive();
    return this.raw.eval(source);
  }

  evalBounded(source: string, timeoutMs: number): string {
    this.#assertLive();
    const timeout = budgetValue(timeoutMs, 1, "evalBounded timeoutMs");
    return this.raw.evalBounded(source, BigInt(timeout));
  }

  dispatchInput(event: InputEvent): void {
    this.#assertLive();
    this.raw.dispatchInput(event);
  }

  setViewport(width: number, height: number): void {
    this.#assertLive();
    this.raw.setViewport(
      dimension(width, "setViewport width"),
      dimension(height, "setViewport height"),
    );
  }

  async render(width: number, height: number): Promise<RenderedFrame> {
    this.#assertLive();
    const renderWidth = dimension(width, "render width");
    const renderHeight = dimension(height, "render height");
    await this.#ensureFonts();
    this.#assertLive();
    return this.raw.render(renderWidth, renderHeight);
  }

  sessionStorage(origin: string): StorageEntry[] {
    this.#assertLive();
    return this.raw.sessionStorage(origin).map(({ key, value }) => ({
      key: decodeDomString(key),
      value: decodeDomString(value),
    }));
  }

  exportTabState(): TabState {
    this.#assertLive();
    return tabStateFromWit(this.raw.exportTabState());
  }

  importTabState(state: TabState): void {
    this.#assertLive();
    this.raw.importTabState(tabStateToWit(state));
  }

  lastResponse(): NavigationResponse | null {
    this.#assertLive();
    const response = this.raw.lastResponse?.();
    if (response === undefined) return null;
    return {
      url: response.url,
      status: response.status,
      headers: response.headers.map((header) => ({ ...header })),
    };
  }

  addInitScript(script: string): void {
    this.#assertLive();
    if (this.raw.addInitScript === undefined) {
      throw new Error(
        "this tinybrowser component does not expose addInitScript",
      );
    }
    this.raw.addInitScript(script);
  }

  waitForWake(delayMs: number, signal?: AbortSignal): Promise<void> {
    this.#assertLive();
    return this.#wakeups.wait(this.#owner, delayMs, signal);
  }

  reload(options: NavigationOptions = {}): Promise<NavigationResult> {
    this.#assertLive();
    const startedAt = nowMs();
    try {
      this.raw.events();
      this.raw.reload();
    } catch (error) {
      return Promise.resolve(
        this.#failureResult(startedAt, "navigation-failed", formatError(error)),
      );
    }
    return this.#pump(true, options, "load", startedAt);
  }

  restoreTabState(
    state: TabState,
    options: NavigationOptions = {},
  ): Promise<NavigationResult> {
    this.importTabState(state);
    return this.reload(options);
  }

  dispose(): void {
    if (this.#disposed) return;
    this.#disposed = true;
    this.#bridge.cancelOwner(this.#owner);
    this.raw[Symbol.dispose]?.();
    this.#onDispose();
  }

  isDisposed(): boolean {
    return this.#disposed;
  }

  [Symbol.dispose](): void {
    this.dispose();
  }

  #failureResult(
    startedAt: number,
    reason: NavigationReason,
    error: string,
  ): NavigationResult {
    return {
      ok: false,
      reason,
      url: safeTabUrl(this.raw),
      steps: 0,
      idleSteps: 0,
      elapsedMs: Math.round(nowMs() - startedAt),
      error,
    };
  }

  async #pump(
    freshNavigation: boolean,
    options: NavigationOptions,
    defaultWaitUntil: WaitUntil,
    startedAt: number,
  ): Promise<NavigationResult> {
    const timeoutMs = budgetValue(
      options.timeoutMs,
      DEFAULT_NAVIGATION_BUDGET.timeoutMs,
      "timeoutMs",
    );
    const maxSteps = budgetValue(
      options.maxSteps,
      DEFAULT_NAVIGATION_BUDGET.maxSteps,
      "maxSteps",
    );
    const maxIdleSteps = budgetValue(
      options.maxIdleSteps,
      DEFAULT_NAVIGATION_BUDGET.maxIdleSteps,
      "maxIdleSteps",
    );
    const waitUntil = options.waitUntil ?? defaultWaitUntil;
    const signal = options.signal;
    const owner = this.#owner;
    const tab = this.raw;

    let steps = 0;
    let idleSteps = 0;
    let lastInFlight = 0;
    let contentCommitted = !freshNavigation;
    let contentAt: number | null = freshNavigation ? null : startedAt;
    let navigatedSeen = false;
    let loadFired = false;
    let domContentLoaded = false;
    let networkIdleSince: number | null = null;
    let steppedAt = startedAt;

    const finish = (
      ok: boolean,
      reason: NavigationReason,
      error?: string,
    ): NavigationResult => {
      const response = ok ? tab.lastResponse?.() : undefined;
      return {
        ok,
        reason,
        url: safeTabUrl(tab),
        steps,
        idleSteps,
        elapsedMs: Math.round(nowMs() - startedAt),
        ...(error === undefined ? {} : { error }),
        ...(response === undefined
          ? {}
          : {
              status: response.status,
              headers: response.headers.map((header) => ({ ...header })),
            }),
      };
    };

    const remainingBudgetMs = (): number =>
      Math.max(0, timeoutMs - (nowMs() - startedAt));

    const idleWaitMs = (): number => {
      const budget = remainingBudgetMs();
      switch (waitUntil) {
        case "networkidle":
          if (!contentCommitted) return Math.min(budget, 1);
          return Math.min(
            budget,
            PUMP_SLICE_MS,
            Math.max(
              0,
              NETWORK_IDLE_MS - (nowMs() - (networkIdleSince ?? steppedAt)),
            ),
          );
        case "quiet":
          if (!contentCommitted) return Math.min(budget, 1);
          return Math.min(
            budget,
            PUMP_SLICE_MS,
            Math.max(
              0,
              POST_MOUNT_SETTLE_MS - (nowMs() - (contentAt ?? startedAt)),
            ),
          );
        case "load":
        case "domcontentloaded":
          return Math.min(budget, 1);
        default: {
          const exhaustive: never = waitUntil;
          return exhaustive;
        }
      }
    };

    const waitBudgeted = async (waitMs: number): Promise<void> => {
      const budget = remainingBudgetMs();
      if (budget === 0) return;
      await this.#wakeups.wait(
        owner,
        Math.max(1, Math.min(waitMs, budget)),
        signal,
      );
    };

    for (;;) {
      if (signal?.aborted === true) {
        this.#bridge.cancelOwner(owner);
        return finish(false, "aborted");
      }

      const loopStartedAt = nowMs();
      if (loopStartedAt - startedAt >= timeoutMs) {
        this.#bridge.cancelOwner(owner);
        return finish(false, "timeout");
      }
      if (steps >= maxSteps) {
        return finish(false, "step-cap");
      }

      const delay = tab.step();
      steps += 1;
      steppedAt = nowMs();
      const events = tab.events();

      let navigationFailed: string | undefined;
      let lifecycleEvent = false;
      for (const entry of events) {
        if (entry.frame !== 0n) continue;
        const event = entry.event;
        switch (event.tag) {
          case "navigation-failed":
            navigationFailed = event.val;
            break;
          case "navigated":
            if (contentCommitted) {
              contentCommitted = false;
              contentAt = null;
              loadFired = false;
              domContentLoaded = false;
            }
            navigatedSeen = true;
            break;
          case "dom-content-loaded":
            domContentLoaded = true;
            lifecycleEvent = true;
            break;
          case "load":
            loadFired = true;
            lifecycleEvent = true;
            break;
          case "history-updated":
          case "history-traversal":
          case "timer":
          case "fetch":
          case "fetch-failed":
          case "script-failed":
            break;
        }
      }

      if (navigationFailed !== undefined) {
        return finish(false, "navigation-failed", navigationFailed);
      }

      const inFlight = this.#bridge.inFlightFor(owner);
      if (
        !contentCommitted &&
        (lifecycleEvent ||
          (navigatedSeen && inFlight === 0 && tabHasContent(tab)))
      ) {
        contentCommitted = true;
        if (contentAt === null) contentAt = steppedAt;
      }

      if (inFlight > 0) {
        idleSteps = 0;
        networkIdleSince = null;
      } else {
        if (inFlight < lastInFlight) idleSteps = 0;
        networkIdleSince ??= steppedAt;
        idleSteps += 1;
      }
      lastInFlight = inFlight;

      const sinceContent =
        contentAt === null ? steppedAt - startedAt : steppedAt - contentAt;

      if (contentCommitted) {
        switch (waitUntil) {
          case "domcontentloaded":
            if (domContentLoaded) return finish(true, "domcontentloaded");
            break;
          case "load":
            if (loadFired) return finish(true, "load");
            break;
          case "networkidle":
            if (
              inFlight === 0 &&
              networkIdleSince !== null &&
              steppedAt - networkIdleSince >= NETWORK_IDLE_MS
            ) {
              return finish(true, "networkidle");
            }
            break;
          case "quiet":
            if (
              inFlight === 0 &&
              (loadFired || sinceContent >= POST_MOUNT_SETTLE_MS)
            ) {
              return finish(true, loadFired ? "load" : "quiet");
            }
            break;
          default: {
            const exhaustive: never = waitUntil;
            return exhaustive;
          }
        }
      }

      if (idleSteps > maxIdleSteps) {
        return finish(false, "step-cap");
      }

      if (delay === undefined) {
        const waitMs =
          inFlight > 0
            ? Math.min(PUMP_SLICE_MS, remainingBudgetMs())
            : idleWaitMs();
        await waitBudgeted(waitMs);
        continue;
      }

      const delayMs = Number(delay);
      if (inFlight > 0) {
        await waitBudgeted(
          Math.max(MIN_LOAD_TICK_MS, Math.min(delayMs, PUMP_SLICE_MS)),
        );
      } else if (delayMs > 0) {
        await waitBudgeted(Math.min(delayMs, PUMP_SLICE_MS));
      } else if (
        contentCommitted &&
        (waitUntil === "networkidle" || waitUntil === "quiet")
      ) {
        await waitBudgeted(Math.max(1, idleWaitMs()));
      }
    }
  }

  #assertLive(): void {
    if (this.#disposed) throw new BrowserDisposedError("BrowserTab");
  }
}

export async function createTinyBrowser(
  options: TinyBrowserOptions,
): Promise<TinyBrowser> {
  const wakeups = new OwnerWakeups();
  const bridge = new HostBridge({
    transport: options.transport,
    onWake: (owner) => {
      wakeups.wake(owner);
      options.onWake?.(owner);
    },
    ...(options.onError === undefined ? {} : { onError: options.onError }),
  });
  const wasi = options.wasi ?? createMinimalWasi();
  const imports = {
    ...wasi,
    [HOST_INTERFACE]: {
      startFetch: bridge.startFetch,
      cancelFetch: bridge.cancelFetch,
    },
  };

  const root = await options.instantiate(options.module, imports);
  bridge.bind(root.engine);
  return new TinyBrowser(root, bridge, wakeups, options);
}
