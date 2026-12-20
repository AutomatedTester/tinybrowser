import type { CoreModuleLoader, EngineExports } from "./types.js";

export type InstantiateCore = (
  module: WebAssembly.Module,
  imports?: WebAssembly.Imports,
) => Promise<WebAssembly.Instance>;

export type Instantiate = (
  getCoreModule: CoreModuleLoader,
  imports: any,
  instantiateCore?: InstantiateCore,
) => EngineExports | Promise<EngineExports>;

export declare const instantiate: Instantiate;
