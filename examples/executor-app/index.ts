import {
  array,
  boolean,
  defineApp,
  json,
  mutation,
  number,
  object,
  query,
  router,
  string,
} from "apps";
import {
  parseStorageState,
  parseTabState,
  type NavigationOptions,
  type NavigationResult,
  type TabState,
  type WaitUntil,
} from "@tinybrowser/wasm";

import {
  pageSnapshot,
  withSessionTab,
  type PageSnapshot,
} from "./browser.js";
import {
  deleteSession,
  getSession,
  hasTab,
  loadSessionInfo,
  loadStorageState,
  loadTabState,
  saveSessionState,
} from "./store.js";

const sessionIdSchema = string({
  minLength: 1,
  description:
    "Stable session identifier. A session owns its cookies, localStorage, indexedDB, tab history, and sessionStorage.",
});

const tabIdSchema = string({
  minLength: 1,
  description:
    'Tab identifier inside the session. Each tab keeps its own history and sessionStorage. Defaults to "main".',
}).default("main");

const urlSchema = string({
  minLength: 1,
  description: "Absolute http(s) URL to open.",
});

const waitUntilSchema = string({
  description:
    'When navigation counts as settled: "load" (default), "domcontentloaded", "networkidle", or "quiet".',
}).optional();

const timeoutMsSchema = number({
  description:
    "Navigation budget in milliseconds. Defaults to tinybrowser's 25000 ms.",
}).optional();

const maxStepsSchema = number({
  description:
    "Maximum engine steps for the navigation. Defaults to tinybrowser's 10000.",
}).optional();

const cookieSchema = object({
  name: string(),
  value: string(),
  domain: string(),
  path: string(),
  expires: number({
    description: "Unix seconds, or -1 for a session cookie.",
  }),
  httpOnly: boolean(),
  secure: boolean(),
  sameSite: string({
    description: '"Strict", "Lax", or "None".',
  }),
  hostOnly: boolean().optional(),
  sameSiteRaw: string({
    description: 'Only "Default" when present.',
  }).optional(),
  partitionKey: string().optional(),
});

const storageEntrySchema = object({
  key: string(),
  value: string(),
});

const originEntrySchema = object({
  name: string(),
  value: string(),
});

const storageOriginSchema = object({
  origin: string(),
  localStorage: array(originEntrySchema),
});

const indexedDbOriginSchema = object({
  origin: string(),
  entries: array(storageEntrySchema),
});

const storageStateSchema = object({
  cookies: array(cookieSchema),
  origins: array(storageOriginSchema),
  indexedDB: array(indexedDbOriginSchema).optional(),
});

const tabStateSchema = object({
  url: string(),
  history: array(json()),
  historyIndex: number(),
  sessionStorage: array(
    object({
      origin: string(),
      entries: array(storageEntrySchema),
    }),
  ),
});

const tabSummarySchema = object({
  tabId: string(),
  url: string(),
  historyIndex: number(),
  historyLength: number(),
  updatedAt: number(),
});

const navigationOutput = object({
  sessionId: string(),
  tabId: string(),
  ok: boolean(),
  reason: string(),
  url: string(),
  title: string(),
  text: string(),
  steps: number(),
  idleSteps: number(),
  elapsedMs: number(),
  error: string().optional(),
});

const navigationResultSchema = object({
  ok: boolean(),
  reason: string(),
  url: string(),
  steps: number(),
  idleSteps: number(),
  elapsedMs: number(),
  error: string().optional(),
});

const sessionInfoOutput = object({
  sessionId: string(),
  exists: boolean(),
  userAgent: string().optional(),
  createdAt: number().optional(),
  updatedAt: number().optional(),
  cookieCount: number(),
  localStorageOrigins: array(string()),
  indexedDbOrigins: array(string()),
  localStorageEntryCount: number(),
  indexedDbEntryCount: number(),
  tabs: array(tabSummarySchema),
});

const exportStateOutput = object({
  sessionId: string(),
  tabId: string().optional(),
  storageState: storageStateSchema,
  tabState: tabStateSchema.optional(),
});

const importStateOutput = object({
  sessionId: string(),
  cookieCount: number(),
  localStorageOrigins: number(),
  indexedDbOrigins: number(),
  tabId: string().optional(),
});

const deleteSessionOutput = object({
  sessionId: string(),
  deleted: boolean(),
  cookiesDeleted: number(),
  localStorageDeleted: number(),
  indexedDbDeleted: number(),
  tabsDeleted: number(),
  historyDeleted: number(),
  sessionStorageDeleted: number(),
});

const emptyTabState: TabState = {
  url: "about:blank",
  history: [],
  historyIndex: 0,
  sessionStorage: [],
};

function parseWaitUntil(value: string | undefined): WaitUntil | undefined {
  if (value === undefined) return undefined;
  switch (value) {
    case "load":
    case "domcontentloaded":
    case "networkidle":
    case "quiet":
      return value;
    default:
      throw new Error(
        `invalid waitUntil "${value}"; expected load, domcontentloaded, networkidle, or quiet`,
      );
  }
}

function navigationOptions(
  input: {
    readonly waitUntil?: string | undefined;
    readonly timeoutMs?: number | undefined;
    readonly maxSteps?: number | undefined;
  },
  signal: AbortSignal,
): NavigationOptions {
  const waitUntil = parseWaitUntil(input.waitUntil);
  return {
    ...(waitUntil === undefined ? {} : { waitUntil }),
    ...(input.timeoutMs === undefined ? {} : { timeoutMs: input.timeoutMs }),
    ...(input.maxSteps === undefined ? {} : { maxSteps: input.maxSteps }),
    signal,
  };
}

export interface NavigationResultJson {
  ok: boolean;
  reason: string;
  url: string;
  steps: number;
  idleSteps: number;
  elapsedMs: number;
  error?: string;
}

function navigationResultJson(
  result: NavigationResult,
): NavigationResultJson {
  return {
    ok: result.ok,
    reason: result.reason,
    url: result.url,
    steps: result.steps,
    idleSteps: result.idleSteps,
    elapsedMs: result.elapsedMs,
    ...(result.error === undefined ? {} : { error: result.error }),
  };
}

export interface PageOutput {
  sessionId: string;
  tabId: string;
  ok: boolean;
  reason: string;
  url: string;
  title: string;
  text: string;
  steps: number;
  idleSteps: number;
  elapsedMs: number;
  error?: string;
}

export function pageOutput(
  sessionId: string,
  tabId: string,
  page: PageSnapshot,
  result: NavigationResult,
): PageOutput {
  return {
    sessionId,
    tabId,
    ok: result.ok,
    reason: result.reason,
    url: page.url,
    title: page.title,
    text: page.text,
    steps: result.steps,
    idleSteps: result.idleSteps,
    elapsedMs: result.elapsedMs,
    ...(result.error === undefined ? {} : { error: result.error }),
  };
}

const DEFAULT_EVAL_TIMEOUT_MS = 5000;

export interface EvalTarget {
  evalBounded(source: string, timeoutMs: number): string;
}

export interface BrowseEvalInput {
  readonly waitUntil?: string | undefined;
  readonly evalTimeoutMs?: number | undefined;
  readonly navigationTimeoutMs?: number | undefined;
}

export function evalNavigationOptions(
  input: BrowseEvalInput,
  signal: AbortSignal,
): NavigationOptions {
  return navigationOptions(
    {
      ...(input.waitUntil === undefined ? {} : { waitUntil: input.waitUntil }),
      ...(input.navigationTimeoutMs === undefined
        ? {}
        : { timeoutMs: input.navigationTimeoutMs }),
    },
    signal,
  );
}

export interface EvalPageOutput {
  result?: string;
  navigation?: NavigationResultJson;
}

export function evalPage(
  target: EvalTarget,
  input: BrowseEvalInput & { readonly script: string },
  navigation: NavigationResult | undefined,
): EvalPageOutput {
  const result =
    navigation !== undefined && !navigation.ok
      ? undefined
      : target.evalBounded(
          input.script,
          input.evalTimeoutMs ?? DEFAULT_EVAL_TIMEOUT_MS,
        );
  return {
    ...(result === undefined ? {} : { result }),
    ...(navigation === undefined
      ? {}
      : { navigation: navigationResultJson(navigation) }),
  };
}

const navigate = mutation(
  {
    description:
      "Navigate a session tab to an absolute http(s) URL, wait for the requested lifecycle state, persist cookies/storage/history, and return the final URL, title, and page text.",
    input: object({
      sessionId: sessionIdSchema,
      tabId: tabIdSchema,
      url: urlSchema,
      userAgent: string({
        description:
          "Override the session user agent for this call and future calls.",
      }).optional(),
      waitUntil: waitUntilSchema,
      timeoutMs: timeoutMsSchema,
      maxSteps: maxStepsSchema,
    }),
    output: navigationOutput,
  },
  async (ctx, input) =>
    withSessionTab(
      ctx.sql,
      {
        sessionId: input.sessionId,
        tabId: input.tabId,
        fetch: (url, init) => ctx.fetch(url, init),
        ...(input.userAgent === undefined
          ? {}
          : { userAgent: input.userAgent }),
      },
      async ({ tab }) => {
        const result = await tab.goto(
          input.url,
          navigationOptions(input, ctx.signal),
        );
        return pageOutput(
          input.sessionId,
          input.tabId,
          pageSnapshot(tab),
          result,
        );
      },
    ),
);

const evaluate = mutation(
  {
    description:
      "Evaluate JavaScript in a session tab. Optionally navigate to a URL first. Returns the raw evaluation result as text plus the navigation result when a navigation happened.",
    input: object({
      sessionId: sessionIdSchema,
      tabId: tabIdSchema,
      url: urlSchema.optional(),
      script: string({
        description:
          "JavaScript source to evaluate in the page's main world. The result is returned as text.",
      }),
      evalTimeoutMs: number({
        description: "Evaluation budget in milliseconds. Defaults to 5000.",
      }).optional(),
      navigationTimeoutMs: number({
        description:
          "Navigation budget in milliseconds. Defaults to tinybrowser's 25000 ms.",
      }).optional(),
      waitUntil: waitUntilSchema,
    }),
    output: object({
      sessionId: string(),
      tabId: string(),
      url: string(),
      result: string().optional(),
      navigation: navigationResultSchema.optional(),
    }),
  },
  async (ctx, input) =>
    withSessionTab(
      ctx.sql,
      {
        sessionId: input.sessionId,
        tabId: input.tabId,
        fetch: (url, init) => ctx.fetch(url, init),
      },
      async ({ tab, storedState }) => {
        const options = evalNavigationOptions(input, ctx.signal);
        const navigation =
          input.url === undefined
            ? await tab.restoreTabState(storedState ?? emptyTabState, options)
            : await tab.goto(input.url, options);
        return {
          sessionId: input.sessionId,
          tabId: input.tabId,
          url: tab.url(),
          ...evalPage(tab, input, navigation),
        };
      },
    ),
);

const back = mutation(
  {
    description:
      "Move a session tab back through its persisted history, wait for the page, persist the new state, and return the page.",
    input: object({
      sessionId: sessionIdSchema,
      tabId: tabIdSchema,
      waitUntil: waitUntilSchema,
      timeoutMs: timeoutMsSchema,
      maxSteps: maxStepsSchema,
    }),
    output: navigationOutput,
  },
  async (ctx, input) => {
    requireSessionTab(ctx.sql, input.sessionId, input.tabId);
    return withSessionTab(
      ctx.sql,
      {
        sessionId: input.sessionId,
        tabId: input.tabId,
        fetch: (url, init) => ctx.fetch(url, init),
      },
      async ({ tab }) => {
        const result = await tab.back(navigationOptions(input, ctx.signal));
        return pageOutput(
          input.sessionId,
          input.tabId,
          pageSnapshot(tab),
          result,
        );
      },
    );
  },
);

const forward = mutation(
  {
    description:
      "Move a session tab forward through its persisted history, wait for the page, persist the new state, and return the page.",
    input: object({
      sessionId: sessionIdSchema,
      tabId: tabIdSchema,
      waitUntil: waitUntilSchema,
      timeoutMs: timeoutMsSchema,
      maxSteps: maxStepsSchema,
    }),
    output: navigationOutput,
  },
  async (ctx, input) => {
    requireSessionTab(ctx.sql, input.sessionId, input.tabId);
    return withSessionTab(
      ctx.sql,
      {
        sessionId: input.sessionId,
        tabId: input.tabId,
        fetch: (url, init) => ctx.fetch(url, init),
      },
      async ({ tab }) => {
        const result = await tab.forward(
          navigationOptions(input, ctx.signal),
        );
        return pageOutput(
          input.sessionId,
          input.tabId,
          pageSnapshot(tab),
          result,
        );
      },
    );
  },
);

function requireSessionTab(
  sql: Parameters<typeof getSession>[0],
  sessionId: string,
  tabId: string,
): void {
  if (getSession(sql, sessionId) === undefined) {
    throw new Error(`session not found: ${sessionId}`);
  }
  if (!hasTab(sql, sessionId, tabId)) {
    throw new Error(`tab not found: ${tabId}`);
  }
}

const get = query(
  {
    description:
      "Inspect a session without loading page contents: metadata, cookie count, storage origins, and tab summaries.",
    input: object({ sessionId: sessionIdSchema }),
    output: sessionInfoOutput,
  },
  async (ctx, input) => {
    const info = loadSessionInfo(ctx.sql, input.sessionId);
    if (info === undefined) {
      return {
        sessionId: input.sessionId,
        exists: false,
        cookieCount: 0,
        localStorageOrigins: [],
        indexedDbOrigins: [],
        localStorageEntryCount: 0,
        indexedDbEntryCount: 0,
        tabs: [],
      };
    }
    return {
      sessionId: input.sessionId,
      exists: true,
      ...(info.session.userAgent === null
        ? {}
        : { userAgent: info.session.userAgent }),
      createdAt: info.session.createdAt,
      updatedAt: info.session.updatedAt,
      cookieCount: info.cookieCount,
      localStorageOrigins: info.localStorageOrigins,
      indexedDbOrigins: info.indexedDbOrigins,
      localStorageEntryCount: info.localStorageEntryCount,
      indexedDbEntryCount: info.indexedDbEntryCount,
      tabs: info.tabs,
    };
  },
);

const exportState = query(
  {
    description:
      "Export a Playwright-compatible storageState for a session, plus the persisted tabState for one tab when it exists.",
    input: object({
      sessionId: sessionIdSchema,
      tabId: tabIdSchema,
    }),
    output: exportStateOutput,
  },
  async (ctx, input) => {
    if (getSession(ctx.sql, input.sessionId) === undefined) {
      throw new Error(`session not found: ${input.sessionId}`);
    }
    const storageState = loadStorageState(ctx.sql, input.sessionId);
    const tabState = loadTabState(ctx.sql, input.sessionId, input.tabId);
    return {
      sessionId: input.sessionId,
      storageState,
      ...(tabState === undefined
        ? {}
        : { tabId: input.tabId, tabState }),
    };
  },
);

const importState = mutation(
  {
    description:
      "Import a Playwright-compatible storageState and optional tinybrowser tabState into a session. Creates the session when it does not exist and replaces the stored storage state.",
    input: object({
      sessionId: sessionIdSchema,
      tabId: tabIdSchema,
      userAgent: string({
        description: "User agent to store for the session.",
      }).optional(),
      storageState: storageStateSchema,
      tabState: tabStateSchema.optional(),
    }),
    output: importStateOutput,
  },
  async (ctx, input) => {
    const storageState = parseStorageState(input.storageState);
    const tabState =
      input.tabState === undefined
        ? undefined
        : parseTabState(input.tabState);
    if (
      tabState !== undefined &&
      tabState.url.length === 0 &&
      tabState.history.length === 0
    ) {
      throw new Error("tabState needs a url or at least one history entry");
    }
    saveSessionState(ctx.sql, {
      sessionId: input.sessionId,
      storageState,
      ...(input.userAgent === undefined
        ? {}
        : { userAgent: input.userAgent }),
      ...(tabState === undefined
        ? {}
        : { tab: { tabId: input.tabId, state: tabState } }),
    });
    return {
      sessionId: input.sessionId,
      cookieCount: storageState.cookies.length,
      localStorageOrigins: storageState.origins.length,
      indexedDbOrigins: (storageState.indexedDB ?? []).length,
      ...(tabState === undefined ? {} : { tabId: input.tabId }),
    };
  },
);

const remove = mutation(
  {
    description:
      "Delete a session and every row it owns: cookies, localStorage, indexedDB, tabs, history, and sessionStorage.",
    input: object({ sessionId: sessionIdSchema }),
    output: deleteSessionOutput,
  },
  async (ctx, input) => {
    const result = deleteSession(ctx.sql, input.sessionId);
    return {
      sessionId: input.sessionId,
      deleted: result.deleted,
      cookiesDeleted: result.cookies,
      localStorageDeleted: result.localStorage,
      indexedDbDeleted: result.indexedDb,
      tabsDeleted: result.tabs,
      historyDeleted: result.history,
      sessionStorageDeleted: result.sessionStorage,
    };
  },
);

const browse = router(
  { navigate, eval: evaluate, back, forward },
  {
    title: "Browse",
    description:
      "Navigate real web pages and evaluate JavaScript with tinybrowser's headless engine.",
    instructions:
      "Every call hydrates a fresh browser context from SQLite, then persists cookies, localStorage, indexedDB, tab history, and sessionStorage before returning. Use one sessionId per logical browsing session and one tabId per tab. Navigation runs through Executor's ctx.fetch, so private networks may be refused.",
  },
);

const sessions = router(
  { get, exportState, importState, delete: remove },
  {
    title: "Sessions",
    description:
      "Inspect, export, import, and delete persisted tinybrowser sessions.",
    instructions:
      "storageState is Playwright-compatible. tabState is tinybrowser-specific and includes history and sessionStorage. Export before handing a session to another tool, and import to resume it later.",
  },
);

export default defineApp(
  {},
  {
    tools: router({ browse, sessions }),
  },
);
