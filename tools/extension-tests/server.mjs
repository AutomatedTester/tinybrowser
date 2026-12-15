import { createServer } from "node:http";
import { normalize, resolve } from "node:path";

import {
  contentTypeFor,
  listenOnRandomPort,
  regularFile,
  resolveWithinRoot,
  sendText,
  streamFile,
} from "../lib/test-runner.mjs";

const TYPES = new Map([
  [".css", "text/css; charset=utf-8"],
  [".gif", "image/gif"],
  [".htm", "text/html; charset=utf-8"],
  [".html", "text/html; charset=utf-8"],
  [".ico", "image/x-icon"],
  [".js", "text/javascript; charset=utf-8"],
  [".json", "application/json; charset=utf-8"],
  [".md", "text/markdown; charset=utf-8"],
  [".png", "image/png"],
  [".svg", "image/svg+xml"],
  [".txt", "text/plain; charset=utf-8"],
  [".wasm", "application/wasm"],
  [".xml", "application/xml; charset=utf-8"],
]);

function target(root, pathname) {
  let path = decodeURIComponent(pathname.split("?")[0]);
  if (path.startsWith("/extensions/api_test/")) path = path.slice("/extensions/api_test".length);
  else if (path.startsWith("/extensions/")) path = path.slice("/extensions".length);
  const file = resolveWithinRoot(root, `.${normalize(path)}`);
  return file === null ? null : regularFile(file);
}

export async function startTestServer(root) {
  const missing = new Set();
  const server = createServer((request, response) => {
    const file = target(resolve(root), request.url ?? "/");
    if (file === null) {
      missing.add(request.url ?? "/");
      sendText(response, 404, "not found");
      return;
    }
    streamFile(response, file, contentTypeFor(file, TYPES), {
      "access-control-allow-origin": "*",
      "cache-control": "no-store",
    });
  });
  const port = await listenOnRandomPort(server);
  return {
    origin: `http://127.0.0.1:${port}`,
    port,
    missingRequests: () => [...missing],
    close: () => new Promise((resolveClose) => server.close(resolveClose)),
  };
}
