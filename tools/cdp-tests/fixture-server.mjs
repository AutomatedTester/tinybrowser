import { createServer } from "node:http";
import { extname } from "node:path";

import {
  contentTypeFor,
  listenOnRandomPort,
  regularFile,
  resolveWithinRoot,
  sendText,
  streamFile,
} from "../lib/test-runner.mjs";

const CONTENT_TYPES = new Map([
  [".css", "text/css"],
  [".gif", "image/gif"],
  [".html", "text/html"],
  [".js", "text/javascript"],
  [".json", "application/json"],
  [".mjs", "text/javascript"],
  [".png", "image/png"],
  [".svg", "image/svg+xml"],
  [".txt", "text/plain"],
  [".wasm", "application/wasm"],
  [".xml", "application/xml"],
]);

const MOUNT = "/inspector-protocol/";

export async function startFixtureServer(root) {
  const missing = new Set();
  const server = createServer((request, response) => {
    const url = new URL(request.url ?? "/", "http://127.0.0.1");
    if (url.pathname === "/blank.html") {
      response.writeHead(200, { "content-type": "text/html" });
      response.end("<!doctype html><title></title>");
      return;
    }

    let decoded;
    try {
      decoded = decodeURIComponent(
        (url.pathname.startsWith(MOUNT) ? url.pathname.slice(MOUNT.length) : url.pathname)
          .replace(/^\//, ""),
      );
    } catch {
      sendText(response, 400, "invalid path");
      return;
    }
    const file = resolveWithinRoot(root, decoded);
    if (file === null) {
      sendText(response, 403, "forbidden");
      return;
    }

    if ([".cgi", ".php", ".pl", ".py"].includes(extname(file))) {
      missing.add(url.pathname);
      sendText(response, 501, "dynamic fixture unsupported");
      return;
    }

    const path = regularFile(file);
    if (path === null) {
      missing.add(url.pathname);
      sendText(response, 404, "not found");
      return;
    }
    streamFile(response, path, contentTypeFor(path, CONTENT_TYPES));
  });

  const port = await listenOnRandomPort(server);
  return {
    origin: `http://127.0.0.1:${port}`,
    close: () => new Promise((resolveClose, rejectClose) =>
      server.close((error) => error ? rejectClose(error) : resolveClose())),
    missingRequests: () => [...missing].filter((path) => path !== "/favicon.ico").sort(),
  };
}
