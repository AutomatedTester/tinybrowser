import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { after, before, describe, test } from "node:test";

import { createTinyBrowser } from "../dist/index.js";
import {
  createNodeModuleLoader,
  createNodeTransport,
  createNodeWasi,
} from "../dist/node.js";
import {
  createPlaywright,
  PlaywrightStrictModeError,
} from "../dist/playwright.js";
import { instantiate } from "../dist/wasm/tinybrowser.js";

const WASM_DIRECTORY = fileURLToPath(new URL("../dist/wasm/", import.meta.url));
const FONT_PATH = fileURLToPath(
  new URL("../../../crates/renderer/testdata/tiny.ttf", import.meta.url),
);
const PNG_SIGNATURE = [137, 80, 78, 71, 13, 10, 26, 10];

const FORM_PATH = "/form";
const NEXT_PATH = "/next";
const API_PATH = "/api";
const CHECK_PATH = "/check";
const MISSING_PATH = "/missing";

const FORM_HTML = `<!doctype html>
<html>
<head><title>Demo Page</title></head>
<body>
<form id="demo-form">
<h2>Demo Form</h2>
<img alt="Logo">
<span title="Help tip">tip</span>
<label for="email">Email</label>
<input id="email" type="text" placeholder="you@example.com" value="prefilled">
<div data-testid="status">ready</div>
<button id="submit" type="button">Submit Form</button>
<a id="next-link" href="/next">Next Page</a>
<div id="items">
  <div class="item">Item A</div>
  <div class="item">Item B</div>
  <div class="item">Item C</div>
</div>
<div id="trio">
  <button type="button">Dup</button>
  <button type="button">Dup</button>
  <button type="button">Dup</button>
</div>
<div id="shadow-host"></div>
<input id="agree" type="checkbox">
<select id="choice">
  <option value="a">Alpha</option>
  <option value="b">Beta</option>
  <option value="c">Gamma</option>
</select>
<input id="keys" type="text">
<input id="after-tab" type="text">
<button id="dbl-target" type="button">Double</button>
<div id="dbl-out"></div>
<div id="click-result"></div>
<div id="late-slot"></div>
<div id="box" style="width:120px;height:40px;background:#3366cc"></div>
</form>
<script>
  window.__order = window.__order || [];
  window.__order.push("inline");
  window.__events = [];
  const email = document.getElementById("email");
  email.addEventListener("input", () => window.__events.push("email:input:" + email.value));
  email.addEventListener("change", () => window.__events.push("email:change:" + email.value));
  document.getElementById("submit").addEventListener("click", () => {
    document.getElementById("click-result").textContent = "clicked";
  });
  const choice = document.getElementById("choice");
  choice.addEventListener("change", () => window.__events.push("select:change:" + choice.value));
  const dbl = document.getElementById("dbl-target");
  dbl.addEventListener("dblclick", (event) => {
    window.__dblTrusted = event.isTrusted;
    document.getElementById("dbl-out").textContent = "dbl";
  });
  const host = document.getElementById("shadow-host");
  const root = host.attachShadow({ mode: "open" });
  const shadowButton = document.createElement("button");
  shadowButton.textContent = "Shadow Action";
  shadowButton.style.display = "block";
  shadowButton.style.width = "140px";
  shadowButton.style.height = "32px";
  shadowButton.addEventListener("click", () => {
    window.__shadowClicked = true;
  });
  root.appendChild(shadowButton);
  setTimeout(() => {
    const late = document.createElement("button");
    late.textContent = "Late Button";
    late.type = "button";
    late.style.display = "block";
    late.style.width = "120px";
    late.style.height = "32px";
    late.addEventListener("click", () => {
      window.__lateClicked = true;
    });
    document.getElementById("late-slot").appendChild(late);
  }, 40);
</script>
</body>
</html>`;

let live;
let engine;
let browser;

async function startLiveServer() {
  const server = createServer((request, response) => {
    const url = request.url ?? "/";
    if (url === FORM_PATH) {
      response.writeHead(200, {
        "content-type": "text/html; charset=utf-8",
        "x-tb-test": "ok",
        "set-cookie": "session=abc; Path=/; SameSite=Lax",
      });
      response.end(FORM_HTML);
      return;
    }
    if (url === NEXT_PATH) {
      response.writeHead(200, { "content-type": "text/html; charset=utf-8" });
      response.end(
        '<!doctype html><html><head><title>Next Page</title></head><body><p id="mark">next page</p></body></html>',
      );
      return;
    }
    if (url === API_PATH) {
      response.writeHead(200, { "content-type": "application/json" });
      response.end(JSON.stringify({ ok: true, count: 7 }));
      return;
    }
    if (url === CHECK_PATH) {
      response.writeHead(200, { "content-type": "text/html; charset=utf-8" });
      response.end(
        `<!doctype html><html><body><div id="cookies">${request.headers.cookie ?? ""}</div></body></html>`,
      );
      return;
    }
    response.writeHead(404, { "content-type": "text/plain" });
    response.end("not found");
  });
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  const address = server.address();
  if (address === null || typeof address === "string") {
    throw new Error("live server did not bind a TCP port");
  }
  return {
    server,
    baseUrl: `http://127.0.0.1:${address.port}`,
    close: async () => {
      server.closeAllConnections();
      await new Promise((resolve) => server.close(() => resolve()));
    },
  };
}

function requireResponse(response) {
  assert.notEqual(response, null, "expected a navigation response");
  return response;
}

async function withPage(run) {
  const context = await browser.newContext();
  const page = await context.newPage();
  try {
    await run(page, context);
  } finally {
    await context.close();
  }
}

function readPng(bytes) {
  assert.ok(bytes instanceof Uint8Array, "screenshot is a Uint8Array");
  assert.deepEqual(Array.from(bytes.slice(0, 8)), PNG_SIGNATURE);
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const trailer = String.fromCharCode(...bytes.slice(bytes.byteLength - 8));
  assert.ok(trailer.includes("IEND"), "PNG ends with IEND");
  return { width: view.getUint32(16), height: view.getUint32(20) };
}

describe("live Wasm Playwright", () => {
  before(async () => {
    live = await startLiveServer();
    engine = await createTinyBrowser({
      instantiate,
      module: createNodeModuleLoader(join(WASM_DIRECTORY, "tinybrowser.core.wasm")),
      wasi: createNodeWasi(),
      transport: createNodeTransport(),
      fonts: [readFileSync(FONT_PATH)],
    });
    browser = createPlaywright(engine, {
      defaultTimeoutMs: 10_000,
      defaultNavigationTimeoutMs: 15_000,
    });
  });

  after(async () => {
    if (browser !== undefined) await browser.close();
    else if (engine !== undefined) engine.dispose();
    if (live !== undefined) await live.close();
  });

  test(
    "goto returns a real response, a 404, and null for about:blank",
    async () => {
      await withPage(async (page) => {
        const response = requireResponse(
          await page.goto(`${live.baseUrl}${FORM_PATH}`),
        );
        assert.equal(response.status(), 200);
        assert.equal(response.ok(), true);
        assert.equal(response.url(), `${live.baseUrl}${FORM_PATH}`);
        assert.equal(response.headerValue("x-tb-test"), "ok");

        const missing = requireResponse(
          await page.goto(`${live.baseUrl}${MISSING_PATH}`),
        );
        assert.equal(missing.status(), 404);
        assert.equal(missing.ok(), false);

        assert.equal(await page.goto("about:blank"), null);
        assert.equal(page.url(), "about:blank");
      });
    },
    { timeout: 30_000 },
  );

  test(
    "the viewport survives navigation",
    async () => {
      await withPage(async (page) => {
        await page.setViewportSize({ width: 1024, height: 640 });
        await page.goto(`${live.baseUrl}${FORM_PATH}`);
        const size = await page.evaluate(() => ({
          w: window.innerWidth,
          h: window.innerHeight,
        }));
        assert.deepEqual(size, { w: 1024, h: 640 });
      });
    },
    { timeout: 30_000 },
  );

  test(
    "context and page init scripts run before inline scripts",
    async () => {
      await withPage(async (page, context) => {
        await context.addInitScript(() => {
          window.__order = window.__order ?? [];
          window.__order.push("ctx");
        });
        await page.addInitScript(() => {
          window.__order = window.__order ?? [];
          window.__order.push("page");
        });
        await page.goto(`${live.baseUrl}${FORM_PATH}`);
        const order = await page.evaluate(() => window.__order);
        assert.deepEqual(order, ["ctx", "page", "inline"]);
      });
    },
    { timeout: 30_000 },
  );

  test(
    "locators select by role, label, placeholder, test id, alt text, title, and text",
    async () => {
      await withPage(async (page) => {
        await page.goto(`${live.baseUrl}${FORM_PATH}`);

        assert.equal(
          await page
            .getByRole("heading", { name: "Demo Form", level: 2 })
            .textContent(),
          "Demo Form",
        );
        assert.equal(await page.getByLabel("Email").inputValue(), "prefilled");
        assert.equal(
          await page.getByPlaceholder("you@example.com").inputValue(),
          "prefilled",
        );
        assert.equal(await page.getByTestId("status").textContent(), "ready");
        assert.equal(await page.getByAltText("Logo").count(), 1);
        assert.equal(await page.getByTitle("Help tip").count(), 1);
        assert.equal(
          await page.getByText("Submit Form").textContent(),
          "Submit Form",
        );
      });
    },
    { timeout: 30_000 },
  );

  test(
    "locator chaining, text selectors, filtering, first, last, and nth work",
    async () => {
      await withPage(async (page) => {
        await page.goto(`${live.baseUrl}${FORM_PATH}`);

        assert.ok((await page.locator("form >> button").count()) > 0);
        assert.equal(
          await page.locator("form >> button").first().textContent(),
          "Submit Form",
        );
        assert.equal(
          await page.locator("text=Submit Form").textContent(),
          "Submit Form",
        );
        assert.equal(
          await page.locator(".item").filter({ hasText: "Item B" }).textContent(),
          "Item B",
        );
        assert.equal(await page.locator(".item").first().textContent(), "Item A");
        assert.equal(await page.locator(".item").last().textContent(), "Item C");
        assert.equal(await page.locator(".item").nth(1).textContent(), "Item B");
      });
    },
    { timeout: 30_000 },
  );

  test(
    "open shadow roots are searched and clicked",
    async () => {
      await withPage(async (page) => {
        await page.goto(`${live.baseUrl}${FORM_PATH}`);
        const button = page.getByRole("button", { name: "Shadow Action" });
        assert.equal(await button.count(), 1);
        await button.click();
        assert.equal(await page.evaluate(() => window.__shadowClicked), true);
      });
    },
    { timeout: 30_000 },
  );

  test(
    "strict mode rejects multiple matches with the match count",
    async () => {
      await withPage(async (page) => {
        await page.goto(`${live.baseUrl}${FORM_PATH}`);
        const locator = page.getByRole("button", { name: "Dup" });
        assert.equal(await locator.count(), 3);
        let error;
        try {
          await locator.click();
        } catch (caught) {
          error = caught;
        }
        assert.ok(error instanceof PlaywrightStrictModeError);
        assert.equal(error.count, 3);
      });
    },
    { timeout: 30_000 },
  );

  test(
    "fill and clear replace the value and fire input plus change",
    async () => {
      await withPage(async (page) => {
        await page.goto(`${live.baseUrl}${FORM_PATH}`);
        const input = page.locator("#email");
        await input.fill("replaced@example.com");
        assert.equal(await input.inputValue(), "replaced@example.com");
        const events = await page.evaluate(() => window.__events);
        assert.ok(events.includes("email:input:replaced@example.com"));
        assert.ok(events.includes("email:change:replaced@example.com"));
        await input.clear();
        assert.equal(await input.inputValue(), "");
      });
    },
    { timeout: 30_000 },
  );

  test(
    "check and uncheck toggle a real checkbox",
    async () => {
      await withPage(async (page) => {
        await page.goto(`${live.baseUrl}${FORM_PATH}`);
        const checkbox = page.locator("#agree");
        await checkbox.check();
        assert.equal(await checkbox.isChecked(), true);
        await checkbox.uncheck();
        assert.equal(await checkbox.isChecked(), false);
      });
    },
    { timeout: 30_000 },
  );

  test(
    "selectOption accepts a value and a label and fires change",
    async () => {
      await withPage(async (page) => {
        await page.goto(`${live.baseUrl}${FORM_PATH}`);
        const select = page.locator("#choice");
        assert.deepEqual(await select.selectOption("b"), ["b"]);
        assert.equal(await select.inputValue(), "b");
        assert.deepEqual(await select.selectOption({ label: "Gamma" }), ["c"]);
        assert.equal(await select.inputValue(), "c");
        const events = await page.evaluate(() => window.__events);
        assert.ok(events.includes("select:change:b"));
        assert.ok(events.includes("select:change:c"));
      });
    },
    { timeout: 30_000 },
  );

  test(
    "click runs handlers and a link click navigates",
    async () => {
      await withPage(async (page) => {
        await page.goto(`${live.baseUrl}${FORM_PATH}`);
        await page.getByRole("button", { name: "Submit Form" }).click();
        assert.equal(await page.locator("#click-result").textContent(), "clicked");
        await page.locator("#next-link").click();
        assert.equal(page.url(), `${live.baseUrl}${NEXT_PATH}`);
        assert.equal(await page.locator("#mark").textContent(), "next page");
      });
    },
    { timeout: 30_000 },
  );

  test(
    "dblclick dispatches a trusted double click",
    async () => {
      await withPage(async (page) => {
        await page.goto(`${live.baseUrl}${FORM_PATH}`);
        await page.locator("#dbl-target").dblclick();
        assert.equal(await page.locator("#dbl-out").textContent(), "dbl");
        assert.equal(await page.evaluate(() => window.__dblTrusted), true);
      });
    },
    { timeout: 30_000 },
  );

  test(
    "press moves focus and pressSequentially types into the input",
    async () => {
      await withPage(async (page) => {
        await page.goto(`${live.baseUrl}${FORM_PATH}`);
        await page.locator("#keys").press("Tab");
        assert.equal(
          await page.evaluate(() => document.activeElement?.id ?? ""),
          "after-tab",
        );
        await page.locator("#keys").pressSequentially("abc");
        assert.equal(await page.locator("#keys").inputValue(), "abc");
      });
    },
    { timeout: 30_000 },
  );

  test(
    "auto-waiting finds a button inserted after a timer",
    async () => {
      await withPage(async (page) => {
        await page.goto(`${live.baseUrl}${FORM_PATH}`);
        await page.getByRole("button", { name: "Late Button" }).click();
        assert.equal(await page.evaluate(() => window.__lateClicked), true);
      });
    },
    { timeout: 30_000 },
  );

  test(
    "evaluate runs sync and async functions with arguments",
    async () => {
      await withPage(async (page) => {
        await page.goto(`${live.baseUrl}${FORM_PATH}`);
        assert.equal(await page.evaluate((n) => n * 2, 21), 42);
        assert.equal(await page.evaluate(() => undefined), undefined);
        assert.deepEqual(
          await page.evaluate(
            async (url) => (await fetch(url)).json(),
            `${live.baseUrl}${API_PATH}`,
          ),
          { ok: true, count: 7 },
        );
      });
    },
    { timeout: 30_000 },
  );

  test(
    "page and locator screenshots are real cropped PNGs",
    async () => {
      await withPage(async (page) => {
        await page.setViewportSize({ width: 640, height: 480 });
        await page.goto(`${live.baseUrl}${FORM_PATH}`);
        const full = await page.screenshot();
        const fullSize = readPng(full);
        assert.deepEqual(fullSize, { width: 640, height: 480 });
        const cropped = await page.locator("#box").screenshot();
        const croppedSize = readPng(cropped);
        assert.ok(croppedSize.width < fullSize.width);
        assert.ok(croppedSize.height < fullSize.height);
        assert.ok(croppedSize.width >= 100);
        assert.ok(croppedSize.height >= 30);
      });
    },
    { timeout: 30_000 },
  );

  test(
    "goBack, goForward, and reload return real responses",
    async () => {
      await withPage(async (page) => {
        await page.goto(`${live.baseUrl}${FORM_PATH}`);
        await page.locator("#next-link").click();
        assert.equal(page.url(), `${live.baseUrl}${NEXT_PATH}`);

        const back = requireResponse(await page.goBack());
        assert.equal(back.status(), 200);
        assert.equal(back.url(), `${live.baseUrl}${FORM_PATH}`);
        assert.equal(page.url(), `${live.baseUrl}${FORM_PATH}`);

        const forward = requireResponse(await page.goForward());
        assert.equal(forward.status(), 200);
        assert.equal(forward.url(), `${live.baseUrl}${NEXT_PATH}`);
        assert.equal(page.url(), `${live.baseUrl}${NEXT_PATH}`);

        const reload = requireResponse(await page.reload());
        assert.equal(reload.status(), 200);
        assert.equal(reload.url(), `${live.baseUrl}${NEXT_PATH}`);
        assert.equal(page.url(), `${live.baseUrl}${NEXT_PATH}`);
      });
    },
    { timeout: 30_000 },
  );

  test(
    "storageState carries cookies and localStorage into a new context",
    async () => {
      await withPage(async (page, context) => {
        await page.goto(`${live.baseUrl}${FORM_PATH}`);
        await page.evaluate(() => localStorage.setItem("seed", "stored"));
        const state = await context.storageState();
        assert.ok(
          state.cookies.some(
            (cookie) => cookie.name === "session" && cookie.value === "abc",
          ),
        );
        const origin = state.origins.find(
          (candidate) => candidate.origin === live.baseUrl,
        );
        assert.ok(origin !== undefined);
        assert.ok(
          origin.localStorage.some(
            (entry) => entry.name === "seed" && entry.value === "stored",
          ),
        );

        const restored = await browser.newContext({ storageState: state });
        const restoredPage = await restored.newPage();
        try {
          await restoredPage.goto(`${live.baseUrl}${FORM_PATH}`);
          assert.equal(
            await restoredPage.evaluate(() => localStorage.getItem("seed")),
            "stored",
          );
          await restoredPage.goto(`${live.baseUrl}${CHECK_PATH}`);
          const cookies = await restoredPage.evaluate(
            () => document.getElementById("cookies")?.textContent ?? "",
          );
          assert.ok(cookies.includes("session=abc"));
        } finally {
          await restored.close();
        }
      });
    },
    { timeout: 30_000 },
  );
});
