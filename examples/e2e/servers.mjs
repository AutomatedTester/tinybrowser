import { createServer } from "node:http";

import { createTinyBrowser } from "@tinybrowser/wasm";
import { instantiate } from "@tinybrowser/wasm/instantiate";
import {
  createNodeModuleLoader,
  createNodeTransport,
  createNodeWasi,
  serveCdp,
} from "@tinybrowser/wasm/node";

export const APP_PORT = 5173;
export const CDP_PORT = 9222;

const PAGE = `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Todos</title>
</head>
<body>
<h1>Todos</h1>
<input placeholder="What needs to be done?" autofocus>
<ul></ul>
<script>
  const input = document.querySelector("input");
  const list = document.querySelector("ul");
  input.addEventListener("keydown", (event) => {
    const text = input.value.trim();
    if (event.key !== "Enter" || text === "") return;
    const item = document.createElement("li");
    item.dataset.testid = "todo";
    item.textContent = text;
    list.append(item);
    input.value = "";
  });
</script>
</body>
</html>`;

export function startApp() {
  const server = createServer((request, response) => {
    if (request.url !== "/") {
      response.writeHead(404).end("not found");
      return;
    }
    response.writeHead(200, { "content-type": "text/html; charset=utf-8" });
    response.end(PAGE);
  });
  return new Promise((resolve) => {
    server.listen(APP_PORT, () => {
      console.log(`todo app on http://localhost:${APP_PORT}/`);
      resolve({
        close: () =>
          new Promise((done) => {
            server.close(() => done());
            server.closeAllConnections();
          }),
      });
    });
  });
}

export async function startBrowser() {
  const browser = await createTinyBrowser({
    instantiate,
    module: createNodeModuleLoader(
      import.meta.resolve("@tinybrowser/wasm/core.wasm"),
    ),
    wasi: createNodeWasi({
      onStdout: (text) => console.log("[tinybrowser]", text),
      onStderr: (text) => console.error("[tinybrowser]", text),
    }),
    transport: createNodeTransport(),
  });
  const cdp = await serveCdp(browser, { port: CDP_PORT });
  console.log(`tinybrowser CDP on ${cdp.url}`);
  return {
    close: async () => {
      await cdp.close();
      browser.dispose();
    },
  };
}
