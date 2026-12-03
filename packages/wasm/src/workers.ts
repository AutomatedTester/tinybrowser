import { createTinyBrowser, TinyBrowser } from "./driver.js";
import type { TinyBrowserOptions } from "./driver.js";
import { createFetchTransport } from "./transport.js";
import type {
  FetchLike,
  FetchTransportOptions,
  Transport,
} from "./transport.js";
import type { CoreModuleLoader } from "./types.js";
import { createMinimalWasi } from "./wasi.js";
import type { MinimalWasiOptions, WasiImports } from "./wasi.js";

export const CORE_MODULE_NAMES = {
  core: "tinybrowser.core.wasm",
  core2: "tinybrowser.core2.wasm",
  core3: "tinybrowser.core3.wasm",
} as const;

export const CORE_MODULE_NAME = CORE_MODULE_NAMES.core;

export interface WorkersModules {
  core: WebAssembly.Module;
  core2: WebAssembly.Module;
  core3: WebAssembly.Module;
}

export function createWorkersModules(
  modules: WorkersModules,
): Record<string, WebAssembly.Module> {
  return {
    [CORE_MODULE_NAMES.core]: modules.core,
    [CORE_MODULE_NAMES.core2]: modules.core2,
    [CORE_MODULE_NAMES.core3]: modules.core3,
  };
}

export function createWorkersWasi(
  options: MinimalWasiOptions = {},
): WasiImports {
  return createMinimalWasi(options);
}

export interface WorkersTransportOptions
  extends Omit<FetchTransportOptions, "fetch"> {
  fetch: FetchLike;
}

export function createWorkersTransport(
  options: WorkersTransportOptions,
): Transport {
  return createFetchTransport({
    ...options,
    stripCloudflareHeaders: options.stripCloudflareHeaders ?? true,
  });
}

export function createWorkersModuleLoader(
  coreModule: WebAssembly.Module,
  auxModules: Readonly<Record<string, WebAssembly.Module>> = {},
): CoreModuleLoader {
  return (name) => {
    if (name === CORE_MODULE_NAME) return coreModule;
    const aux = auxModules[name];
    if (aux !== undefined) return aux;
    throw new Error(`missing Wasm module ${name}`);
  };
}

export type WorkersModuleSource =
  | {
      coreModule: WebAssembly.Module;
      auxModules?: Readonly<Record<string, WebAssembly.Module>>;
    }
  | { modules: Readonly<Record<string, WebAssembly.Module>> }
  | { module: CoreModuleLoader };

export type WorkersBrowserOptions = WorkersModuleSource &
  Omit<TinyBrowserOptions, "module">;

export async function instantiateWorkers(
  options: WorkersBrowserOptions,
): Promise<TinyBrowser> {
  if ("coreModule" in options) {
    const { coreModule, auxModules, ...rest } = options;
    return createTinyBrowser({
      ...rest,
      module: createWorkersModuleLoader(coreModule, auxModules ?? {}),
    });
  }
  if ("modules" in options) {
    const { modules, ...rest } = options;
    return createTinyBrowser({
      ...rest,
      module: (name) => {
        const found = modules[name];
        if (found === undefined) {
          throw new Error(`missing Wasm module ${name}`);
        }
        return found;
      },
    });
  }
  const { module, ...rest } = options;
  return createTinyBrowser({ ...rest, module });
}
