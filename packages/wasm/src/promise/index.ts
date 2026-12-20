import * as Layer from "effect/Layer";
import * as ManagedRuntime from "effect/ManagedRuntime";
import type * as FileSystem from "effect/FileSystem";
import type * as HttpClient from "effect/http/HttpClient";

import type { Instantiate, InstantiateCore } from "../instantiate.js";

import { TinyBrowserService } from "../driver.js";
import type {
  RestoreTinyBrowserOptions,
  TinyBrowser,
  TinyBrowserOptions,
} from "../driver.js";
import { fetchHttpClientLayer, Network } from "../network.js";
import type { FetchLike } from "../network.js";
import type { WebSocketConnect } from "../types.js";
import { MemoryFileSystem } from "../memory-file-system.js";
import { WasmModule } from "../wasm-module.js";
import { Wasi } from "../wasi.js";
import type { WasiSinks } from "../wasi.js";
import { WebSocketFactory } from "../web-socket.js";
import { BindError, SnapshotError } from "../snapshot.js";
import type {
  BindErrorReason,
  BrowserSnapshot,
  ClockRestorePolicy,
  GuestClockReading,
  InFlightIoCounts,
  InFlightIoPolicy,
  OpenResourcesCounts,
  PrepareSnapshotOptions,
  RestoreSnapshotOptions,
  RngRestorePolicy,
  SnapshotErrorReason,
  SnapshotManifest,
  SnapshotMode,
  SnapshotUserContext,
} from "../snapshot.js";

export type ModuleSource =
  | { readonly bytes: Readonly<Record<string, Uint8Array>> }
  | { readonly url: string | URL }
  | { readonly modules: Readonly<Record<string, WebAssembly.Module>> };

export interface TinyBrowserPromiseHostOptions {
  readonly module: ModuleSource;
  readonly wasi?: WasiSinks | undefined;
  readonly fetch: FetchLike;
  readonly webSocket: WebSocketConnect;
  readonly files: Readonly<Record<string, Uint8Array>>;
}

export interface TinyBrowserPromiseOptions
  extends TinyBrowserOptions,
    TinyBrowserPromiseHostOptions {}

export interface RestoreTinyBrowserPromiseOptions
  extends RestoreTinyBrowserOptions,
    TinyBrowserPromiseHostOptions {}

export interface TinyBrowserPromise extends TinyBrowser {
  close(): Promise<void>;
  [Symbol.asyncDispose](): Promise<void>;
}

function moduleLayer(
  module: ModuleSource,
): Layer.Layer<WasmModule, never, HttpClient.HttpClient> {
  if ("bytes" in module) return WasmModule.layerBytes(module.bytes);
  if ("url" in module) return WasmModule.layerUrl(module.url);
  return WasmModule.layerModules(module.modules);
}

async function runBrowserLayer<E>(
  browserLayer: Layer.Layer<
    TinyBrowserService,
    E,
    WasmModule | Network | Wasi | WebSocketFactory | FileSystem.FileSystem
  >,
  host: TinyBrowserPromiseHostOptions,
): Promise<TinyBrowserPromise> {
  const layer = browserLayer.pipe(
    Layer.provide(moduleLayer(host.module)),
    Layer.provide(Network.layer()),
    Layer.provide(WebSocketFactory.layer(host.webSocket)),
    Layer.provide(MemoryFileSystem.layer(host.files)),
    Layer.provide(Wasi.layer(host.wasi ?? {})),
    Layer.provide(fetchHttpClientLayer(host.fetch)),
  );
  const runtime = ManagedRuntime.make(layer);
  const close = (): Promise<void> => runtime.dispose();
  const dispose = (): void => {
    void close();
  };
  try {
    const browser = await runtime.runPromise(TinyBrowserService);
    return Object.assign(browser, {
      close,
      [Symbol.dispose]: dispose,
      [Symbol.asyncDispose]: close,
    }) as TinyBrowserPromise;
  } catch (error) {
    await close();
    throw error;
  }
}

export async function createTinyBrowser(
  options: TinyBrowserPromiseOptions,
): Promise<TinyBrowserPromise> {
  const { module, wasi, fetch, webSocket, files, ...engine } = options;
  return runBrowserLayer(TinyBrowserService.layer(engine), {
    module,
    wasi,
    fetch,
    webSocket,
    files,
  });
}

export async function restoreTinyBrowser(
  options: RestoreTinyBrowserPromiseOptions,
): Promise<TinyBrowserPromise> {
  const { module, wasi, fetch, webSocket, files, ...restoreOptions } = options;
  return runBrowserLayer(
    TinyBrowserService.layerFromSnapshot(restoreOptions),
    {
      module,
      wasi,
      fetch,
      webSocket,
      files,
    },
  );
}

export { BindError, SnapshotError };
export type {
  BindErrorReason,
  BrowserSnapshot,
  ClockRestorePolicy,
  GuestClockReading,
  InFlightIoCounts,
  InFlightIoPolicy,
  Instantiate,
  InstantiateCore,
  OpenResourcesCounts,
  PrepareSnapshotOptions,
  RestoreSnapshotOptions,
  RestoreTinyBrowserOptions,
  RngRestorePolicy,
  SnapshotErrorReason,
  SnapshotManifest,
  SnapshotMode,
  SnapshotUserContext,
  TinyBrowser,
  TinyBrowserOptions,
};
export type {
  LogHandler,
  LogLevel,
  WebSocketConnect,
  WebSocketHandshake,
  WebSocketLike,
} from "../types.js";
export { WebSocketFactory, domWebSocket, headerWebSocket } from "../web-socket.js";

export { serveCdp, serveWebDriver } from "./serve.js";
export type {
  CdpServerHandle,
  ServeOptions,
  WebDriverServeOptions,
  WebDriverServerHandle,
} from "./serve.js";
