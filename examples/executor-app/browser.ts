import coreWasm from "@tinybrowser/wasm/dist/wasm/tinybrowser.core.wasm";
import core2Wasm from "@tinybrowser/wasm/dist/wasm/tinybrowser.core2.wasm";
import core3Wasm from "@tinybrowser/wasm/dist/wasm/tinybrowser.core3.wasm";
import { instantiate } from "@tinybrowser/wasm/instantiate";
import {
  type BrowserContext,
  type BrowserTab,
  type FetchLike,
  type FetchOutcome,
  type FetchRequest,
  type NavigationOptions,
  type NavigationResult,
  type TabState,
  type TinyBrowser,
  type Transport,
} from "@tinybrowser/wasm";
import {
  createWorkersModules,
  createWorkersTransport,
  createWorkersWasi,
  instantiateWorkers,
} from "@tinybrowser/wasm/workers";

import {
  getSession,
  loadStorageState,
  loadTabState,
  saveSessionState,
  type SqlLike,
} from "./store.js";

const MAX_BODY_BYTES = 4 * 1024 * 1024;

class OwnerFetchTransport implements Transport {
  readonly #transports = new Map<bigint, Transport>();

  register(owner: bigint, fetch: FetchLike): void {
    if (this.#transports.has(owner)) {
      throw new Error(`fetch transport already registered for owner ${owner}`);
    }
    this.#transports.set(
      owner,
      createWorkersTransport({
        fetch: (url, init) => fetch(url, init),
        maxBodyBytes: MAX_BODY_BYTES,
      }),
    );
  }

  unregister(owner: bigint): void {
    this.#transports.delete(owner);
  }

  exchange(
    request: FetchRequest,
    signal: AbortSignal,
  ): Promise<FetchOutcome> {
    const transport = this.#transports.get(request.owner);
    if (transport === undefined) {
      return Promise.resolve({ tag: "err", val: "cancelled" });
    }
    return transport.exchange(request, signal);
  }
}

const ownerTransport = new OwnerFetchTransport();

function stableTabState(state: TabState): TabState {
  if (state.url !== "about:blank") return state;
  const entry = state.history[state.historyIndex];
  if (entry === undefined) return state;
  const url = entry.tag === "remote" ? entry.val : entry.val[0];
  if (url === state.url) return state;
  return { ...state, url };
}

let browserPromise: Promise<TinyBrowser> | undefined;

async function createBrowser(): Promise<TinyBrowser> {
  try {
    return await instantiateWorkers({
      instantiate,
      modules: createWorkersModules({
        core: coreWasm,
        core2: core2Wasm,
        core3: core3Wasm,
      }),
      wasi: createWorkersWasi(),
      transport: ownerTransport,
    });
  } catch (error) {
    browserPromise = undefined;
    throw error;
  }
}

export function getBrowser(): Promise<TinyBrowser> {
  if (browserPromise === undefined) {
    browserPromise = createBrowser();
  }
  return browserPromise;
}

export interface SessionTabOptions {
  readonly sessionId: string;
  readonly tabId: string;
  readonly fetch: FetchLike;
  readonly userAgent?: string;
}

export interface SessionTab {
  readonly context: BrowserContext;
  readonly tab: BrowserTab;
  readonly tabId: string;
  readonly storedState: TabState | undefined;
}

export type SessionTabWork<T> = (session: SessionTab) => Promise<T> | T;

export async function withSessionTab<T>(
  sql: SqlLike,
  options: SessionTabOptions,
  work: SessionTabWork<T>,
): Promise<T> {
  const engine = await getBrowser();
  const session = getSession(sql, options.sessionId);
  const storedState = loadTabState(sql, options.sessionId, options.tabId);
  const storageState = loadStorageState(sql, options.sessionId);
  const userAgent = options.userAgent ?? session?.userAgent ?? undefined;
  const context = engine.createContext(
    userAgent === undefined ? { storageState } : { storageState, userAgent },
  );
  const tab = context.openTab("about:blank", "");
  const owner = tab.owner();
  ownerTransport.register(owner, options.fetch);

  let started = false;
  let result: T | undefined;
  let failure: { readonly error: unknown } | undefined;

  try {
    if (storedState !== undefined) {
      tab.importTabState(storedState);
    }
    started = true;
    result = await work({
      context,
      tab,
      tabId: options.tabId,
      storedState,
    });
  } catch (error) {
    failure = { error };
  } finally {
    if (started) {
      try {
        saveSessionState(sql, {
          sessionId: options.sessionId,
          storageState: context.exportStorageState(),
          tab: {
            tabId: options.tabId,
            state: stableTabState(tab.exportTabState()),
          },
          userAgent: context.userAgent(),
        });
      } catch (error) {
        if (failure === undefined) failure = { error };
      }
    }
    try {
      tab.dispose();
      context.dispose();
    } finally {
      ownerTransport.unregister(owner);
    }
  }

  if (failure !== undefined) throw failure.error;
  return result as T;
}

export async function restoreCurrentPage(
  tab: BrowserTab,
  state: TabState,
  options: NavigationOptions = {},
): Promise<NavigationResult | undefined> {
  const entry = state.history[state.historyIndex];
  if (entry === undefined) {
    if (state.url === "about:blank") return undefined;
    return tab.goto(state.url, options);
  }
  switch (entry.tag) {
    case "remote":
      return tab.goto(entry.val, options);
    case "local":
      return tab.mount(entry.val[0], entry.val[1], options);
    default: {
      const exhaustive: never = entry;
      return exhaustive;
    }
  }
}

export interface PageSnapshot {
  readonly url: string;
  readonly title: string;
  readonly text: string;
}

export function pageSnapshot(tab: BrowserTab): PageSnapshot {
  return { url: tab.url(), title: tab.title(), text: tab.text() };
}
