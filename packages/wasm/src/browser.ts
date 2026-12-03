import { createProxyTransport } from "./transport.js";
import type { FetchLike, ProxyTransportOptions } from "./transport.js";
import type { CoreModuleLoader } from "./types.js";
import { createMinimalWasi } from "./wasi.js";
import type { MinimalWasiOptions, WasiImports } from "./wasi.js";

export { createProxyTransport };
export type { ProxyTransportOptions };

export interface BrowserModuleOptions {
  url: string | URL;
  fetch: FetchLike;
}

export interface BrowserModuleLoaderOptions {
  baseUrl: string | URL;
  fetch: FetchLike;
}

export async function loadBrowserWasmModule(
  options: BrowserModuleOptions,
): Promise<WebAssembly.Module> {
  const url = options.url instanceof URL ? options.url.href : options.url;
  const response = await options.fetch(url);
  if (!response.ok) {
    throw new Error(
      `failed to load Wasm module from ${url}: HTTP ${response.status}`,
    );
  }
  return WebAssembly.compile(await response.arrayBuffer());
}

export function createBrowserModuleLoader(
  options: BrowserModuleLoaderOptions,
): CoreModuleLoader {
  const base =
    options.baseUrl instanceof URL
      ? options.baseUrl
      : new URL(options.baseUrl);
  return (name) =>
    loadBrowserWasmModule({
      url: new URL(name, base),
      fetch: options.fetch,
    });
}

export function createBrowserWasi(
  options: MinimalWasiOptions = {},
): WasiImports {
  return createMinimalWasi({
    monotonicNs: () => BigInt(Math.floor(performance.now() * 1e6)),
    ...options,
  });
}
