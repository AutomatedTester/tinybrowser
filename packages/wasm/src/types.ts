export interface FetchHeader {
  name: string;
  value: string;
}

export type FetchError =
  | "dns"
  | "connect"
  | "tls"
  | "timeout"
  | "limit"
  | "queue-full"
  | "cancelled";

export interface FetchRequest {
  id: bigint;
  owner: bigint;
  method: string;
  url: string;
  headers: FetchHeader[];
  body?: Uint8Array;
  timeoutMs?: bigint;
  maxBodyBytes: bigint;
}

export interface FetchResponse {
  status: number;
  http2: boolean;
  headers: FetchHeader[];
  body: Uint8Array;
}

export type FetchOutcome =
  | { tag: "ok"; val: FetchResponse }
  | { tag: "err"; val: FetchError };

export interface WitCookie {
  name: string;
  value: string;
  domain: string;
  path: string;
  expires?: bigint;
  hostOnly: boolean;
  secure: boolean;
  httpOnly: boolean;
  sameSite: string;
  partitionKey?: string;
}

export interface WitStorageEntry {
  key: string;
  value: string;
}

export interface WitOriginStorage {
  origin: string;
  entries: WitStorageEntry[];
}

export interface WitStorageState {
  cookies: WitCookie[];
  localStorage: WitOriginStorage[];
  indexedDb: WitOriginStorage[];
}

export type WitHistoryEntry =
  | { tag: "remote"; val: string }
  | { tag: "local"; val: [string, string] };

export interface WitTabState {
  url: string;
  history: WitHistoryEntry[];
  historyIndex: number;
  sessionStorage: WitOriginStorage[];
}

export type RawHistoryHandling = "push" | "replace";

export type FrameEventType =
  | { tag: "navigated"; val: string }
  | { tag: "history-updated"; val: [string, string, RawHistoryHandling] }
  | { tag: "history-traversal"; val: number }
  | { tag: "load" }
  | { tag: "timer"; val: bigint }
  | { tag: "fetch"; val: number }
  | { tag: "fetch-failed" }
  | { tag: "script-failed" }
  | { tag: "dom-content-loaded" }
  | { tag: "navigation-failed"; val: string };

export interface FrameEvent {
  frame: bigint;
  event: FrameEventType;
}

export interface PointerEventPayload {
  x: number;
  y: number;
  button: number;
}

export interface WheelEventPayload {
  x: number;
  y: number;
  deltaX: number;
  deltaY: number;
}

export type InputEvent =
  | { tag: "pointer-move"; val: PointerEventPayload }
  | { tag: "pointer-down"; val: PointerEventPayload }
  | { tag: "pointer-up"; val: PointerEventPayload }
  | { tag: "double-click"; val: PointerEventPayload }
  | { tag: "wheel"; val: WheelEventPayload }
  | { tag: "key-down"; val: string }
  | { tag: "key-up"; val: string }
  | { tag: "insert-text"; val: string };

export interface RenderedFrame {
  width: number;
  height: number;
  rgba: Uint8Array;
}

export interface RawContext extends Partial<Disposable> {
  userAgent(): string;
  openTab(url: string, html: string): RawTab;
  cookies(): WitCookie[];
  setCookie(url: string, header: string): boolean;
  clearCookies(): void;
  localStorage(origin: string): WitStorageEntry[];
  clearLocalStorage(origin: string): void;
  exportStorageState(): WitStorageState;
  importStorageState(state: WitStorageState): void;
  addInitScript?(script: string): void;
}

export interface RawTab extends Partial<Disposable> {
  mount(url: string, html: string): void;
  goto(url: string): void;
  back(): boolean;
  forward(): boolean;
  reload(): void;
  canGoBack(): boolean;
  canGoForward(): boolean;
  owner(): bigint;
  url(): string;
  title(): string;
  text(): string;
  eval(source: string): string;
  evalBounded(source: string, timeoutMs: bigint): string;
  dispatchInput(event: InputEvent): void;
  setUserAgent(value?: string): void;
  userAgent(): string;
  setViewport(width: number, height: number): void;
  render(width: number, height: number): RenderedFrame;
  step(): bigint | undefined;
  events(): FrameEvent[];
  sessionStorage(origin: string): WitStorageEntry[];
  clearSessionStorage(origin: string): void;
  exportTabState(): WitTabState;
  importTabState(state: WitTabState): void;
  lastResponse?(): NavigationResponse | undefined;
  addInitScript?(script: string): void;
}

export interface RawContextConstructor {
  new (userAgent?: string): RawContext;
}

export interface RawTabConstructor {
  new (url: string, html: string): RawTab;
}

export interface RawEngine {
  Context: RawContextConstructor;
  Tab?: RawTabConstructor;
  registerFont(data: Uint8Array): number;
  completeFetch(id: bigint, outcome: FetchOutcome): boolean;
}

export interface EngineExports {
  engine: RawEngine;
  _util?: {
    stop?: () => void;
    whenIdle?: () => Promise<void>;
  };
}

export type CoreModuleLoader = (
  path: string,
) => WebAssembly.Module | Promise<WebAssembly.Module>;

export type Instantiate = (
  getCoreModule: CoreModuleLoader,
  imports: any,
) => EngineExports | Promise<EngineExports>;

export type SameSitePolicy = "Strict" | "Lax" | "None";

export interface StorageCookie {
  name: string;
  value: string;
  domain: string;
  path: string;
  expires: number;
  httpOnly: boolean;
  secure: boolean;
  sameSite: SameSitePolicy;
  hostOnly?: boolean;
  sameSiteRaw?: "Default";
  partitionKey?: string;
}

export interface StorageEntry {
  key: string;
  value: string;
}

export interface StorageOriginEntry {
  name: string;
  value: string;
}

export interface StorageOrigin {
  origin: string;
  localStorage: StorageOriginEntry[];
}

export interface IndexedDbOrigin {
  origin: string;
  entries: StorageEntry[];
}

export interface StorageState {
  cookies: StorageCookie[];
  origins: StorageOrigin[];
  indexedDB?: IndexedDbOrigin[];
}

export type HistoryEntry =
  | { tag: "remote"; val: string }
  | { tag: "local"; val: [string, string] };

export interface TabSessionStorageOrigin {
  origin: string;
  entries: StorageEntry[];
}

export interface TabState {
  url: string;
  history: HistoryEntry[];
  historyIndex: number;
  sessionStorage: TabSessionStorageOrigin[];
}

export type WaitUntil = "load" | "domcontentloaded" | "networkidle" | "quiet";

export type NavigationReason =
  | "load"
  | "domcontentloaded"
  | "networkidle"
  | "quiet"
  | "timeout"
  | "aborted"
  | "step-cap"
  | "navigation-failed";

export interface NavigationResponse {
  url: string;
  status: number;
  headers: FetchHeader[];
}

export interface NavigationResult {
  ok: boolean;
  reason: NavigationReason;
  url: string;
  steps: number;
  idleSteps: number;
  elapsedMs: number;
  error?: string;
  status?: number;
  headers?: FetchHeader[];
}

export interface StepResult {
  delayMs: number | null;
  events: FrameEvent[];
  inFlight: number;
  url: string;
  settled: boolean;
}

export interface BudgetOptions {
  timeoutMs?: number;
  maxSteps?: number;
  maxIdleSteps?: number;
  signal?: AbortSignal;
}

export class StateConversionError extends TypeError {
  readonly path: string;

  constructor(path: string, message: string) {
    super(`${path}: ${message}`);
    this.name = "StateConversionError";
    this.path = path;
  }
}

export class BrowserDisposedError extends Error {
  constructor(what: string) {
    super(`${what} is disposed`);
    this.name = "BrowserDisposedError";
  }
}
