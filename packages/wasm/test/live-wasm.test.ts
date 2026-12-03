import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import type { IncomingMessage, Server, ServerResponse } from "node:http";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import { createTinyBrowser } from "../dist/index.js";
import type {
  BrowserTab,
  StorageState,
  TabState,
  TinyBrowser,
} from "../dist/index.js";
import { createNodeModuleLoader, createNodeTransport, createNodeWasi } from "../dist/node.js";
import { instantiate } from "../dist/wasm/tinybrowser.js";

const WASM_DIRECTORY = fileURLToPath(new URL("../dist/wasm/", import.meta.url));
const FONT_PATH = fileURLToPath(
  new URL("../../../crates/renderer/testdata/tiny.ttf", import.meta.url),
);

const LOGIN_PATH = "/login";
const APP_PATH = "/app";
const CHECK_PATH = "/check";
const RESTORE_PATH = "/restore";
const HANG_PATH = "/hang";

interface LiveServer {
  server: Server;
  baseUrl: string;
  checkCookies: string[];
  hangStarted: () => boolean;
  close: () => Promise<void>;
}

let live: LiveServer;

const hangingResponses = new Set<ServerResponse>();

function appHtml(): string {
  return `<!doctype html>
<html>
  <body>
    <script>
      localStorage.setItem("token", "secret-123");
      localStorage.setItem("surrogate", "a\\uD800b");
      sessionStorage.setItem("step", "2");
      window.__idbDone = "pending";
      const open = indexedDB.open("tb_test", 1);
      open.onupgradeneeded = () => {
        open.result.createObjectStore("kv", { keyPath: "id" });
      };
      open.onerror = () => {
        window.__idbDone = "open-error:" + (open.error && open.error.name);
      };
      open.onsuccess = () => {
        const db = open.result;
        const transaction = db.transaction("kv", "readwrite");
        transaction.objectStore("kv").put({ id: "k1", val: "hello-idb" });
        transaction.oncomplete = () => {
          db.close();
          window.__idbDone = "ok";
        };
        transaction.onerror = () => {
          window.__idbDone = "transaction-error:" + (transaction.error && transaction.error.name);
        };
      };
    </script>
  </body>
</html>`;
}

async function startLiveServer(): Promise<LiveServer> {
  const checkCookies: string[] = [];
  let hangStarted = false;

  const server = createServer((request: IncomingMessage, response: ServerResponse) => {
    const url = request.url ?? "/";
    if (url === LOGIN_PATH) {
      response.writeHead(302, {
        "set-cookie": [
          "auth=persist-1; HttpOnly; Path=/; Max-Age=3600; SameSite=Lax",
          "sid=sess-2; HttpOnly; Path=/",
        ],
        location: APP_PATH,
      });
      response.end();
      return;
    }
    if (url === APP_PATH) {
      response.writeHead(200, { "content-type": "text/html; charset=utf-8" });
      response.end(appHtml());
      return;
    }
    if (url === CHECK_PATH) {
      const cookie = request.headers.cookie ?? "";
      checkCookies.push(cookie);
      response.writeHead(200, { "content-type": "text/html; charset=utf-8" });
      response.end(
        `<!doctype html><html><body><div id="cookies">${cookie}</div></body></html>`,
      );
      return;
    }
    if (url === RESTORE_PATH) {
      response.writeHead(200, { "content-type": "text/html; charset=utf-8" });
      response.end(
        '<!doctype html><html><head><title>Restored title</title></head><body><p id="mark">restored page</p></body></html>',
      );
      return;
    }
    if (url === HANG_PATH) {
      hangStarted = true;
      hangingResponses.add(response);
      response.on("close", () => hangingResponses.delete(response));
      return;
    }
    response.writeHead(404, { "content-type": "text/plain" });
    response.end("not found");
  });

  await new Promise<void>((resolve) => {
    server.listen(0, "127.0.0.1", resolve);
  });
  const address = server.address();
  if (address === null || typeof address === "string") {
    throw new Error("live server did not bind a TCP port");
  }

  return {
    server,
    baseUrl: `http://127.0.0.1:${address.port}`,
    checkCookies,
    hangStarted: () => hangStarted,
    close: async () => {
      for (const response of [...hangingResponses]) response.destroy();
      hangingResponses.clear();
      server.closeAllConnections();
      await new Promise<void>((resolve) => server.close(() => resolve()));
    },
  };
}

interface LaunchOptions {
  loadFonts?: () => Promise<readonly Uint8Array[]>;
}

function launchBrowser(options: LaunchOptions = {}): Promise<TinyBrowser> {
  return createTinyBrowser({
    instantiate,
    module: createNodeModuleLoader(join(WASM_DIRECTORY, "tinybrowser.core.wasm")),
    wasi: createNodeWasi(),
    transport: createNodeTransport(),
    ...(options.loadFonts === undefined ? {} : { loadFonts: options.loadFonts }),
  });
}

async function withBrowser<T>(
  run: (browser: TinyBrowser) => Promise<T>,
  options: LaunchOptions = {},
): Promise<T> {
  const browser = await launchBrowser(options);
  try {
    return await run(browser);
  } finally {
    browser.dispose();
  }
}

async function stepUntil(
  tab: BrowserTab,
  expression: string,
  done: (value: string) => boolean,
  attempts = 1_000,
): Promise<string> {
  let value = tab.eval(expression);
  for (let attempt = 0; attempt < attempts && !done(value); attempt += 1) {
    tab.step();
    value = tab.eval(expression);
  }
  return value;
}

async function waitFor(predicate: () => boolean, timeoutMs: number): Promise<void> {
  const deadline = performance.now() + timeoutMs;
  while (!predicate()) {
    if (performance.now() >= deadline) {
      throw new Error(`condition not met within ${timeoutMs}ms`);
    }
    await new Promise((resolve) => setTimeout(resolve, 5));
  }
}

beforeAll(async () => {
  live = await startLiveServer();
});

afterAll(async () => {
  await live.close();
});

describe("live Wasm integration", () => {
  test("storageState and tabState round-trip through a brand-new context and tab", async () => {
    await withBrowser(async (browser) => {
      const loginUrl = `${live.baseUrl}${LOGIN_PATH}`;
      const checkUrl = `${live.baseUrl}${CHECK_PATH}`;

      const context = browser.createContext();
      const tab = context.openTab("http://tinybrowser.invalid/", "");

      try {
        const navigation = await tab.goto(loginUrl, { waitUntil: "load" });
        expect(navigation.ok).toBe(true);
        expect(navigation.reason).toBe("load");
        expect(tab.url()).toBe(`${live.baseUrl}${APP_PATH}`);

        const idbDone = await stepUntil(
          tab,
          "window.__idbDone",
          (value) => value === "ok",
        );
        expect(idbDone).toBe("ok");

        const savedStorage = context.exportStorageState();
        const savedTab = tab.exportTabState();

        const auth = savedStorage.cookies.find((cookie) => cookie.name === "auth");
        expect(auth).toBeDefined();
        expect(auth).toMatchObject({
          name: "auth",
          value: "persist-1",
          path: "/",
          httpOnly: true,
          sameSite: "Lax",
        });
        expect(auth?.expires).toBeGreaterThan(0);

        const sid = savedStorage.cookies.find((cookie) => cookie.name === "sid");
        expect(sid).toBeDefined();
        expect(sid).toMatchObject({
          name: "sid",
          value: "sess-2",
          path: "/",
          httpOnly: true,
        });
        expect(sid?.expires).toBe(-1);

        const origin = savedStorage.origins.find(
          (candidate) => candidate.origin === live.baseUrl,
        );
        expect(origin).toBeDefined();
        expect(origin?.localStorage).toContainEqual({
          name: "token",
          value: "secret-123",
        });
        expect(origin?.localStorage).toContainEqual({
          name: "surrogate",
          value: "a\uD800b",
        });

        const indexedDbOrigin = savedStorage.indexedDB?.find(
          (candidate) => candidate.origin === live.baseUrl,
        );
        expect(indexedDbOrigin).toBeDefined();
        expect(indexedDbOrigin?.entries.length).toBeGreaterThan(0);
        expect(JSON.stringify(indexedDbOrigin?.entries)).toContain("k1");
        expect(JSON.stringify(indexedDbOrigin?.entries)).toContain("hello-idb");

        const sessionOrigin = savedTab.sessionStorage.find(
          (candidate) => candidate.origin === live.baseUrl,
        );
        expect(sessionOrigin).toBeDefined();
        expect(sessionOrigin?.entries).toContainEqual({ key: "step", value: "2" });

        expect(savedTab.history).toContainEqual({
          tag: "remote",
          val: loginUrl,
        });
        expect(savedTab.historyIndex).toBe(savedTab.history.length - 1);

        const roundTrippedStorage: StorageState = JSON.parse(
          JSON.stringify(savedStorage),
        );
        const roundTrippedTab: TabState = JSON.parse(JSON.stringify(savedTab));
        expect(roundTrippedStorage).toEqual(savedStorage);
        expect(roundTrippedTab).toEqual(savedTab);
        expect(JSON.stringify(savedStorage)).toContain('"value":"secret-123"');
        expect(JSON.stringify(savedStorage)).not.toContain('\\"secret-123\\"');
        expect(JSON.stringify(savedTab)).toContain('"value":"2"');
        expect(JSON.stringify(savedTab)).not.toContain('\\"2\\"');

        tab.dispose();
        context.dispose();

        const nextContext = browser.createContext({
          storageState: roundTrippedStorage,
        });
        const nextTab = nextContext.openTab("http://tinybrowser.invalid/", "");
        try {
          nextTab.importTabState(roundTrippedTab);
          const checkNavigation = await nextTab.goto(checkUrl, {
            waitUntil: "load",
          });
          expect(checkNavigation.ok).toBe(true);
          expect(checkNavigation.reason).toBe("load");

          const receivedCookies = live.checkCookies.at(-1) ?? "";
          expect(receivedCookies).toContain("auth=persist-1");
          expect(receivedCookies).toContain("sid=sess-2");
          expect(
            nextTab.eval("document.getElementById('cookies').textContent"),
          ).toBe(receivedCookies);

          expect(nextTab.eval("localStorage.getItem('token')")).toBe("secret-123");
          expect(
            nextTab.eval("localStorage.getItem('surrogate') === 'a\\uD800b'"),
          ).toBe("true");
          expect(nextTab.eval("sessionStorage.getItem('step')")).toBe("2");

          nextTab.eval(`(function () {
            window.__idbValue = "pending";
            const open = indexedDB.open("tb_test", 1);
            open.onerror = () => {
              window.__idbValue = "open-error:" + (open.error && open.error.name);
            };
            open.onsuccess = () => {
              const db = open.result;
              const transaction = db.transaction("kv");
              const get = transaction.objectStore("kv").get("k1");
              get.onsuccess = () => {
                db.close();
                window.__idbValue = get.result ? String(get.result.val) : "missing";
              };
              get.onerror = () => {
                window.__idbValue = "get-error";
              };
            };
            return "started";
          })()`);
          const idbValue = await stepUntil(
            nextTab,
            "window.__idbValue",
            (value) => value !== "pending" && value !== "started",
          );
          expect(idbValue).toBe("hello-idb");
        } finally {
          nextTab.dispose();
          nextContext.dispose();
        }
      } finally {
        tab.dispose();
        context.dispose();
      }
    });
  });

  test("restoreTabState loads the saved entry without growing history", async () => {
    await withBrowser(async (browser) => {
      const restoreUrl = `${live.baseUrl}${RESTORE_PATH}`;
      const context = browser.createContext();
      const tab = context.openTab();
      let saved: TabState;
      try {
        const navigation = await tab.goto(restoreUrl, { waitUntil: "load" });
        expect(navigation.ok).toBe(true);
        expect(tab.title()).toBe("Restored title");
        saved = tab.exportTabState();
        expect(saved.url).toBe(restoreUrl);
        expect(saved.historyIndex).toBe(saved.history.length - 1);
      } finally {
        tab.dispose();
        context.dispose();
      }

      const restoredContext = browser.createContext();
      const restored = restoredContext.openTab();
      try {
        const result = await restored.restoreTabState(saved, {
          waitUntil: "load",
        });
        expect(result.ok).toBe(true);
        expect(result.reason).toBe("load");
        expect(restored.url()).toBe(restoreUrl);
        expect(restored.title()).toBe("Restored title");
        expect(
          restored.eval("document.getElementById('mark').textContent"),
        ).toBe("restored page");

        const after = restored.exportTabState();
        expect(after.history).toEqual(saved.history);
        expect(after.historyIndex).toBe(saved.historyIndex);
        expect(after.history.length).toBe(saved.history.length);
      } finally {
        restored.dispose();
        restoredContext.dispose();
      }
    });
  });

  test("fonts load lazily on render for an already-open tab", async () => {
    let fontCalls = 0;
    await withBrowser(
      async (browser) => {
        const context = browser.createContext();
        const tab = context.openTab(
          "http://tinybrowser.invalid/",
          "<!doctype html><p>before fonts</p>",
        );
        try {
          expect(fontCalls).toBe(0);

          const mounted = await tab.mount(
            "http://tinybrowser.invalid/",
            "<!doctype html><p>mounted before fonts</p>",
          );
          expect(mounted.ok).toBe(true);
          expect(fontCalls).toBe(0);
          expect(tab.eval("6 * 7")).toBe("42");
          expect(tab.text()).toBe("mounted before fonts");
          expect(fontCalls).toBe(0);

          const first = await tab.render(160, 80);
          expect(fontCalls).toBe(1);
          expect(first.width).toBe(160);
          expect(first.height).toBe(80);
          expect(first.rgba.length).toBe(160 * 80 * 4);

          const second = await tab.render(160, 80);
          expect(fontCalls).toBe(1);
          expect(second.rgba.length).toBe(160 * 80 * 4);
        } finally {
          tab.dispose();
          context.dispose();
        }
      },
      {
        loadFonts: async () => {
          fontCalls += 1;
          return [readFileSync(FONT_PATH)];
        },
      },
    );
  });

  test("evalBounded interrupts an infinite loop and survives a huge timeout", async () => {
    await withBrowser(async (browser) => {
      const context = browser.createContext();
      const tab = context.openTab("http://tb.test/", "<!doctype html><p>bounded");
      try {
        const started = performance.now();
        let interrupted: unknown;
        try {
          tab.evalBounded("while (true) {}", 50);
        } catch (error) {
          interrupted = error;
        }
        const elapsedMs = performance.now() - started;

        expect(interrupted).toBeInstanceOf(Error);
        expect(String(interrupted)).toContain("interrupted");
        expect(elapsedMs).toBeLessThan(500);
        expect(tab.eval("1 + 1")).toBe("2");
        expect(tab.evalBounded("21 + 21", Number.MAX_SAFE_INTEGER)).toBe("42");
      } finally {
        tab.dispose();
        context.dispose();
      }
    });
  });

  test("an AbortSignal cancels an in-flight exchange", async () => {
    await withBrowser(async (browser) => {
      const context = browser.createContext();
      const tab = context.openTab("http://tinybrowser.invalid/", "");
      try {
        const controller = new AbortController();
        const started = performance.now();
        const pending = tab.goto(`${live.baseUrl}${HANG_PATH}`, {
          signal: controller.signal,
        });

        await waitFor(live.hangStarted, 2_000);
        expect(browser.bridge.inFlightFor(tab.owner())).toBe(1);

        setTimeout(() => controller.abort(), 50);
        const result = await pending;
        const elapsedMs = performance.now() - started;

        expect(result.ok).toBe(false);
        expect(result.reason).toBe("aborted");
        expect(elapsedMs).toBeLessThan(2_000);
        expect(browser.bridge.inFlightFor(tab.owner())).toBe(0);
      } finally {
        tab.dispose();
        context.dispose();
      }
    });
  });
});
