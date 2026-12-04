import type {
  BrowserContext,
  BrowserTab,
  CreateContextOptions,
  IdleOptions,
  NavigationOptions,
  TinyBrowser,
} from "./driver.js";
import { encodePng } from "./png.js";
import type { PngClip } from "./png.js";
import { mapKeyToWebDriver, parseKeyChord } from "./playwright-keys.js";
import {
  compileLocatorScript,
  parseSelector,
  toTextMatchSpec,
} from "./playwright-selectors.js";
import type {
  FilterStepOptions,
  LocatorOperation,
  LocatorStep,
  RoleStepOptions,
  TextMatchSpec,
} from "./playwright-selectors.js";
import type {
  FetchHeader,
  NavigationResponse,
  NavigationResult,
  SameSitePolicy,
  StepResult,
  StorageCookie,
  StorageState,
  WaitUntil,
} from "./types.js";

const DEFAULT_TIMEOUT_MS = 30_000;
const DEFAULT_NAVIGATION_TIMEOUT_MS = 30_000;
const DEFAULT_TEST_ID_ATTRIBUTE = "data-testid";
const DEFAULT_VIEWPORT: ViewportSize = { width: 1280, height: 720 };
const AUTO_WAIT_INTERVAL_MS = 25;
const SETTLE_INTERVAL_MS = 10;
const EVALUATE_POLL_INTERVAL_MS = 10;
const RETRYABLE_LOCATOR_KINDS: ReadonlySet<string> = new Set<string>([
  "missing",
  "hidden",
  "disabled",
  "zero-box",
]);

type MouseButton = "left" | "middle" | "right";

interface SelectOptionDescriptor {
  value?: string;
  label?: string;
  index?: number;
}

interface PointerTarget {
  x: number;
  y: number;
  width: number;
  height: number;
  cx: number;
  cy: number;
  checked: boolean;
  tag: string;
  type: string;
}

interface InspectValue {
  tag: string;
  type: string;
  visible: boolean;
  enabled: boolean;
  checked: boolean;
  value: string | null;
  textContent: string;
  innerText: string;
  innerHTML: string;
  box: BoundingBox | null;
}

type LocatorOutcome =
  | { ok: true; value: unknown }
  | { ok: false; kind: string; message: string; count?: number };

type EvaluateOutcome =
  | { state: "done"; value: unknown }
  | { state: "pending" }
  | { state: "error"; message: string; name: string };

interface PageTimeoutOptions {
  timeout?: number;
  signal?: AbortSignal;
}

let evaluateSequence = 0;

function nextEvaluateId(): string {
  evaluateSequence += 1;
  return `tb-eval-${evaluateSequence}`;
}

function nowMs(): number {
  return performance.now();
}

export class PlaywrightError extends Error {
  constructor(message: string) {
    super(message);
    this.name = "PlaywrightError";
  }
}

export class PlaywrightTimeoutError extends PlaywrightError {
  constructor(message: string) {
    super(message);
    this.name = "PlaywrightTimeoutError";
  }
}

export class PlaywrightNavigationError extends PlaywrightError {
  readonly result: NavigationResult;

  constructor(message: string, result: NavigationResult) {
    super(message);
    this.name = "PlaywrightNavigationError";
    this.result = result;
  }
}

export class PlaywrightStrictModeError extends PlaywrightError {
  readonly count: number;

  constructor(message: string, count: number) {
    super(message);
    this.name = "PlaywrightStrictModeError";
    this.count = count;
  }
}

export interface ViewportSize {
  width: number;
  height: number;
}

export interface CreatePlaywrightOptions {
  defaultTimeoutMs?: number;
  defaultNavigationTimeoutMs?: number;
  testIdAttribute?: string;
  defaultViewport?: ViewportSize | null;
}

export interface PlaywrightContextOptions {
  userAgent?: string;
  storageState?: StorageState;
  viewport?: ViewportSize | null;
}

export interface PlaywrightGotoOptions {
  waitUntil?: WaitUntil;
  timeout?: number;
  signal?: AbortSignal;
}

export interface PlaywrightActionOptions {
  timeout?: number;
  force?: boolean;
  signal?: AbortSignal;
}

export interface PlaywrightClickOptions extends PlaywrightActionOptions {
  button?: "left" | "middle" | "right";
  clickCount?: number;
}

export interface PlaywrightWaitForOptions {
  state?: "attached" | "detached" | "visible" | "hidden";
  timeout?: number;
  signal?: AbortSignal;
}

export interface PlaywrightScreenshotOptions {
  clip?: PngClip;
}

export interface PlaywrightRoleOptions {
  name?: string | RegExp;
  exact?: boolean;
  checked?: boolean;
  disabled?: boolean;
  selected?: boolean;
  pressed?: boolean;
  expanded?: boolean;
  level?: number;
}

export interface PlaywrightTextOptions {
  exact?: boolean;
}

export interface PlaywrightFilterOptions {
  hasText?: string | RegExp;
  hasNotText?: string | RegExp;
  has?: PlaywrightLocator;
  hasNot?: PlaywrightLocator;
}

export type SelectOptionInput =
  | string
  | { value?: string; label?: string; index?: number }
  | readonly (string | { value?: string; label?: string; index?: number })[];

export interface BoundingBox {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface AddCookieInput {
  name: string;
  value: string;
  url?: string;
  domain?: string;
  path?: string;
  expires?: number;
  httpOnly?: boolean;
  secure?: boolean;
  sameSite?: SameSitePolicy;
}

export class PlaywrightResponse {
  readonly result: NavigationResult;
  readonly #response: NavigationResponse;

  constructor(response: NavigationResponse, result: NavigationResult) {
    this.#response = {
      url: response.url,
      status: response.status,
      headers: response.headers.map((header) => ({
        name: header.name,
        value: header.value,
      })),
    };
    this.result = result;
  }

  url(): string {
    return this.#response.url;
  }

  status(): number {
    return this.#response.status;
  }

  ok(): boolean {
    return this.#response.status >= 200 && this.#response.status <= 299;
  }

  headers(): Record<string, string> {
    const grouped = new Map<string, string[]>();
    for (const header of this.#response.headers) {
      const name = header.name.toLowerCase();
      const values = grouped.get(name);
      if (values === undefined) grouped.set(name, [header.value]);
      else values.push(header.value);
    }
    const record: Record<string, string> = {};
    for (const [name, values] of grouped) {
      record[name] = values.join(name === "set-cookie" ? "\n" : ", ");
    }
    return record;
  }

  allHeaders(): FetchHeader[] {
    return this.#response.headers.map((header) => ({
      name: header.name,
      value: header.value,
    }));
  }

  headerValue(name: string): string | null {
    return this.headers()[name.toLowerCase()] ?? null;
  }
}

function serializeInitScript(
  script: string | ((arg?: unknown) => unknown),
  arg?: unknown,
): string {
  if (typeof script === "string") return script;
  return `(${script.toString()})(${JSON.stringify(arg)})`;
}

function cookieKey(cookie: StorageCookie): string {
  return `${cookie.domain}\n${cookie.path}\n${cookie.name}`;
}

function defaultCookiePath(pathname: string): string {
  if (pathname === "" || !pathname.startsWith("/")) return "/";
  const separator = pathname.lastIndexOf("/");
  return separator <= 0 ? "/" : pathname.slice(0, separator);
}

function pathMatches(requestPath: string, cookiePath: string): boolean {
  if (cookiePath === "/") return requestPath.startsWith("/");
  if (requestPath === cookiePath) return true;
  if (!requestPath.startsWith(cookiePath)) return false;
  return cookiePath.endsWith("/") || requestPath.charAt(cookiePath.length) === "/";
}

function cookieMatchesUrl(cookie: StorageCookie, rawUrl: string): boolean {
  const url = new URL(rawUrl);
  const host = url.hostname.toLowerCase();
  const domain = cookie.domain.toLowerCase();
  const hostOnly = cookie.hostOnly ?? !domain.startsWith(".");
  const base = domain.startsWith(".") ? domain.slice(1) : domain;
  const domainMatches = hostOnly
    ? host === base
    : host === base || host.endsWith(`.${base}`);
  if (!domainMatches) return false;
  if (!pathMatches(url.pathname, cookie.path)) return false;
  if (cookie.secure && url.protocol !== "https:" && url.protocol !== "wss:") {
    return false;
  }
  return true;
}

function toStorageCookie(input: AddCookieInput): StorageCookie {
  let domain = input.domain;
  let path = input.path;
  if (input.url !== undefined) {
    const url = new URL(input.url);
    if (domain === undefined) domain = url.hostname;
    if (path === undefined) path = defaultCookiePath(url.pathname);
  }
  if (domain === undefined || domain.length === 0) {
    throw new PlaywrightError("cookie requires a domain or a url");
  }
  return {
    name: input.name,
    value: input.value,
    domain,
    path: path ?? "/",
    expires: input.expires ?? -1,
    httpOnly: input.httpOnly ?? false,
    secure: input.secure ?? false,
    sameSite: input.sameSite ?? "Lax",
    hostOnly: !domain.startsWith("."),
  };
}

function textSpecLabel(spec: TextMatchSpec): string {
  return spec.kind === "string"
    ? spec.value
    : `/${spec.source}/${spec.flags}`;
}

function stepLabel(step: LocatorStep): string {
  switch (step.kind) {
    case "css":
      return step.selector;
    case "role":
      return `role=${step.role}`;
    case "text":
      return `text=${textSpecLabel(step.text)}`;
    case "label":
      return `label=${textSpecLabel(step.text)}`;
    case "placeholder":
      return `placeholder=${textSpecLabel(step.text)}`;
    case "alt":
      return `alt=${textSpecLabel(step.text)}`;
    case "title":
      return `title=${textSpecLabel(step.text)}`;
    case "testid":
      return `testid=${textSpecLabel(step.testId)}`;
    case "nth":
      return `nth=${step.index}`;
    case "filter":
      return "filter";
    default: {
      const exhaustive: never = step;
      return exhaustive;
    }
  }
}

function describeSteps(steps: readonly LocatorStep[]): string {
  return steps.map(stepLabel).join(" >> ");
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function expectRecord(value: unknown, what: string): Record<string, unknown> {
  if (!isRecord(value)) {
    throw new PlaywrightError(`locator: malformed ${what} result`);
  }
  return value;
}

function expectNumber(record: Record<string, unknown>, key: string): number {
  const value = record[key];
  if (typeof value !== "number") {
    throw new PlaywrightError(`locator: malformed ${key}`);
  }
  return value;
}

function expectString(record: Record<string, unknown>, key: string): string {
  const value = record[key];
  if (typeof value !== "string") {
    throw new PlaywrightError(`locator: malformed ${key}`);
  }
  return value;
}

function expectBoolean(record: Record<string, unknown>, key: string): boolean {
  const value = record[key];
  if (typeof value !== "boolean") {
    throw new PlaywrightError(`locator: malformed ${key}`);
  }
  return value;
}

function expectBox(value: unknown): BoundingBox | null {
  if (value === null || value === undefined) return null;
  const record = expectRecord(value, "box");
  return {
    x: expectNumber(record, "x"),
    y: expectNumber(record, "y"),
    width: expectNumber(record, "width"),
    height: expectNumber(record, "height"),
  };
}

function pointerTarget(value: unknown): PointerTarget {
  const record = expectRecord(value, "pointer");
  return {
    x: expectNumber(record, "x"),
    y: expectNumber(record, "y"),
    width: expectNumber(record, "width"),
    height: expectNumber(record, "height"),
    cx: expectNumber(record, "cx"),
    cy: expectNumber(record, "cy"),
    checked: expectBoolean(record, "checked"),
    tag: expectString(record, "tag"),
    type: expectString(record, "type"),
  };
}

function inspectValue(value: unknown): InspectValue {
  const record = expectRecord(value, "inspect");
  const rawValue = record.value;
  return {
    tag: expectString(record, "tag"),
    type: expectString(record, "type"),
    visible: expectBoolean(record, "visible"),
    enabled: expectBoolean(record, "enabled"),
    checked: expectBoolean(record, "checked"),
    value: typeof rawValue === "string" ? rawValue : null,
    textContent: expectString(record, "textContent"),
    innerText: expectString(record, "innerText"),
    innerHTML: expectString(record, "innerHTML"),
    box: expectBox(record.box),
  };
}

function numberValue(value: unknown): number {
  if (typeof value !== "number") {
    throw new PlaywrightError("locator: malformed count");
  }
  return value;
}

function stringArray(value: unknown): string[] {
  if (!Array.isArray(value)) {
    throw new PlaywrightError("locator: malformed string list");
  }
  const result: string[] = [];
  for (const item of value) {
    if (typeof item !== "string") {
      throw new PlaywrightError("locator: malformed string list");
    }
    result.push(item);
  }
  return result;
}

function parseLocatorOutcome(value: unknown): LocatorOutcome {
  const record = expectRecord(value, "locator");
  if (record.ok === true) return { ok: true, value: record.value };
  const kind = typeof record.kind === "string" ? record.kind : "error";
  const message =
    typeof record.message === "string" ? record.message : "locator failed";
  const count = typeof record.count === "number" ? record.count : undefined;
  return count === undefined
    ? { ok: false, kind, message }
    : { ok: false, kind, message, count };
}

function locatorError(
  steps: readonly LocatorStep[],
  outcome: { ok: false; kind: string; message: string; count?: number },
): PlaywrightError {
  const message = `locator ${describeSteps(steps)}: ${outcome.message}`;
  if (outcome.kind === "strict") {
    return new PlaywrightStrictModeError(message, outcome.count ?? 0);
  }
  return new PlaywrightError(message);
}

function parseEvaluateOutcome(raw: string): EvaluateOutcome {
  const record = expectRecord(JSON.parse(raw), "evaluate");
  if (record.state === "pending") return { state: "pending" };
  if (record.state === "error") {
    return {
      state: "error",
      message:
        typeof record.message === "string"
          ? record.message
          : "evaluate failed in the page",
      name: typeof record.name === "string" ? record.name : "Error",
    };
  }
  if (record.state === "done") return { state: "done", value: record.value };
  throw new PlaywrightError("evaluate: malformed page result");
}

function evaluatePageError(outcome: {
  message: string;
  name: string;
}): Error {
  const error = new Error(outcome.message);
  error.name = outcome.name;
  return error;
}

function buildEvaluateScript(
  call: string,
  argLiteral: string,
  id: string,
): string {
  return `(() => {
const slot = (globalThis.__tbPwEval = globalThis.__tbPwEval || Object.create(null));
const id = ${JSON.stringify(id)};
const arg = ${argLiteral};
const settle = function (value) {
  if (value === undefined) return { state: "done" };
  try {
    return { state: "done", value: JSON.parse(JSON.stringify(value)) };
  } catch (error) {
    return {
      state: "error",
      message: "evaluate result is not serializable",
      name: "Error",
    };
  }
};
const fail = function (error) {
  const message =
    error && error.message !== undefined ? String(error.message) : String(error);
  const name = error && error.name !== undefined ? String(error.name) : "Error";
  return { state: "error", message: message, name: name };
};
try {
  const result = ${call};
  if (result && typeof result.then === "function") {
    result.then(
      function (value) { slot[id] = settle(value); },
      function (error) { slot[id] = fail(error); }
    );
    return JSON.stringify({ state: "pending", id: id });
  }
  return JSON.stringify(settle(result));
} catch (error) {
  return JSON.stringify(fail(error));
}
})()`;
}

function buildEvaluatePollScript(id: string): string {
  return `(() => {
const slot = globalThis.__tbPwEval;
if (!slot) return JSON.stringify({ state: "pending" });
const id = ${JSON.stringify(id)};
const entry = slot[id];
if (entry === undefined) return JSON.stringify({ state: "pending" });
delete slot[id];
return JSON.stringify(entry);
})()`;
}

function isSelectOptionDescriptor(
  value: unknown,
): value is SelectOptionDescriptor {
  if (!isRecord(value)) return false;
  if (value.value !== undefined && typeof value.value !== "string") return false;
  if (value.label !== undefined && typeof value.label !== "string") return false;
  if (value.index !== undefined && typeof value.index !== "number") return false;
  return true;
}

function selectOptionList(
  values: SelectOptionInput,
): (string | SelectOptionDescriptor)[] {
  const candidate: unknown = values;
  if (typeof candidate === "string") return [candidate];
  if (Array.isArray(candidate)) {
    const list: (string | SelectOptionDescriptor)[] = [];
    for (const item of candidate) {
      if (typeof item === "string") {
        list.push(item);
      } else if (isSelectOptionDescriptor(item)) {
        list.push({ ...item });
      } else {
        throw new PlaywrightError("selectOption: invalid option descriptor");
      }
    }
    return list;
  }
  if (isSelectOptionDescriptor(candidate)) return [{ ...candidate }];
  throw new PlaywrightError("selectOption: invalid option descriptor");
}

function normalizeSelectOptions(
  values: SelectOptionInput,
): SelectOptionDescriptor[] {
  return selectOptionList(values).map((item) =>
    typeof item === "string" ? { value: item } : { ...item },
  );
}

function mouseButtonCode(button: MouseButton | undefined): number {
  switch (button) {
    case "right":
      return 2;
    case "middle":
      return 1;
    case "left":
    case undefined:
      return 0;
    default: {
      const exhaustive: never = button;
      return exhaustive;
    }
  }
}

function roleStepOptions(
  options: PlaywrightRoleOptions | undefined,
): RoleStepOptions {
  const result: RoleStepOptions = {};
  if (options?.name !== undefined) {
    result.name = toTextMatchSpec(options.name, options.exact ?? false);
  }
  if (options?.checked !== undefined) result.checked = options.checked;
  if (options?.disabled !== undefined) result.disabled = options.disabled;
  if (options?.selected !== undefined) result.selected = options.selected;
  if (options?.pressed !== undefined) result.pressed = options.pressed;
  if (options?.expanded !== undefined) result.expanded = options.expanded;
  if (options?.level !== undefined) result.level = options.level;
  return result;
}

function urlMatches(
  target: string | RegExp | ((url: URL) => boolean),
  current: string,
): boolean {
  let parsed: URL;
  try {
    parsed = new URL(current);
  } catch {
    parsed = new URL(current, "about:blank");
  }
  if (typeof target === "function") return target(parsed);
  if (target instanceof RegExp) {
    target.lastIndex = 0;
    return target.test(parsed.href);
  }
  if (target.includes("*")) {
    const pattern = target
      .split("*")
      .map((part) => part.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"))
      .join(".*");
    return new RegExp(`^${pattern}$`).test(parsed.href);
  }
  try {
    return new URL(target, parsed.href).href === parsed.href;
  } catch {
    return target === current;
  }
}

export class PlaywrightBrowser {
  readonly raw: TinyBrowser;
  readonly #defaultTimeoutMs: number;
  readonly #defaultNavigationTimeoutMs: number;
  readonly #testIdAttribute: string;
  readonly #defaultViewport: ViewportSize | null;
  readonly #contexts = new Set<PlaywrightContext>();
  #closed = false;

  constructor(engine: TinyBrowser, options: CreatePlaywrightOptions = {}) {
    this.raw = engine;
    this.#defaultTimeoutMs = options.defaultTimeoutMs ?? DEFAULT_TIMEOUT_MS;
    this.#defaultNavigationTimeoutMs =
      options.defaultNavigationTimeoutMs ?? DEFAULT_NAVIGATION_TIMEOUT_MS;
    this.#testIdAttribute =
      options.testIdAttribute ?? DEFAULT_TEST_ID_ATTRIBUTE;
    this.#defaultViewport =
      options.defaultViewport === undefined
        ? { ...DEFAULT_VIEWPORT }
        : options.defaultViewport === null
          ? null
          : { ...options.defaultViewport };
  }

  async newContext(
    options: PlaywrightContextOptions = {},
  ): Promise<PlaywrightContext> {
    return this.#createContext(options, false);
  }

  async newPage(
    options: PlaywrightContextOptions = {},
  ): Promise<PlaywrightPage> {
    return this.#createContext(options, true).newPage();
  }

  contexts(): PlaywrightContext[] {
    return [...this.#contexts].filter((context) => !context.isClosed());
  }

  isClosed(): boolean {
    return this.#closed || this.raw.isDisposed();
  }

  async close(): Promise<void> {
    if (this.#closed) return;
    this.#closed = true;
    for (const context of [...this.#contexts]) await context.close();
    this.#contexts.clear();
    this.raw.dispose();
  }

  #createContext(
    options: PlaywrightContextOptions,
    closeWhenEmpty: boolean,
  ): PlaywrightContext {
    if (this.isClosed()) throw new PlaywrightError("browser is closed");
    const createOptions: CreateContextOptions = {};
    if (options.userAgent !== undefined) {
      createOptions.userAgent = options.userAgent;
    }
    if (options.storageState !== undefined) {
      createOptions.storageState = options.storageState;
    }
    const viewport =
      options.viewport === undefined
        ? this.#defaultViewport === null
          ? null
          : { ...this.#defaultViewport }
        : options.viewport === null
          ? null
          : { ...options.viewport };
    let context: PlaywrightContext;
    context = new PlaywrightContext(this.raw.createContext(createOptions), {
      defaultTimeoutMs: this.#defaultTimeoutMs,
      defaultNavigationTimeoutMs: this.#defaultNavigationTimeoutMs,
      testIdAttribute: this.#testIdAttribute,
      viewport,
      closeWhenEmpty,
      onClose: () => {
        this.#contexts.delete(context);
      },
    });
    this.#contexts.add(context);
    return context;
  }
}

export function createPlaywright(
  engine: TinyBrowser,
  options: CreatePlaywrightOptions = {},
): PlaywrightBrowser {
  return new PlaywrightBrowser(engine, options);
}

export class PlaywrightContext {
  readonly raw: BrowserContext;
  readonly #defaultTimeoutMs: number;
  readonly #defaultNavigationTimeoutMs: number;
  readonly #testIdAttribute: string;
  readonly #viewport: ViewportSize | null;
  readonly #closeWhenEmpty: boolean;
  readonly #onClose: () => void;
  readonly #pages = new Set<PlaywrightPage>();
  #closed = false;

  constructor(
    raw: BrowserContext,
    init: {
      defaultTimeoutMs: number;
      defaultNavigationTimeoutMs: number;
      testIdAttribute: string;
      viewport: ViewportSize | null;
      closeWhenEmpty: boolean;
      onClose: () => void;
    },
  ) {
    this.raw = raw;
    this.#defaultTimeoutMs = init.defaultTimeoutMs;
    this.#defaultNavigationTimeoutMs = init.defaultNavigationTimeoutMs;
    this.#testIdAttribute = init.testIdAttribute;
    this.#viewport = init.viewport === null ? null : { ...init.viewport };
    this.#closeWhenEmpty = init.closeWhenEmpty;
    this.#onClose = init.onClose;
  }

  async newPage(): Promise<PlaywrightPage> {
    this.#assertOpen();
    const rawTab = this.raw.openTab("about:blank", "");
    if (this.#viewport !== null) {
      rawTab.setViewport(this.#viewport.width, this.#viewport.height);
    }
    let page: PlaywrightPage;
    page = new PlaywrightPage(rawTab, {
      context: this,
      defaultTimeoutMs: this.#defaultTimeoutMs,
      defaultNavigationTimeoutMs: this.#defaultNavigationTimeoutMs,
      testIdAttribute: this.#testIdAttribute,
      viewport: this.#viewport === null ? null : { ...this.#viewport },
      onClose: () => {
        this.#pages.delete(page);
        if (this.#closeWhenEmpty && this.#pages.size === 0) {
          void this.close();
        }
      },
    });
    this.#pages.add(page);
    return page;
  }

  pages(): PlaywrightPage[] {
    return [...this.#pages].filter((page) => !page.isClosed());
  }

  async cookies(urls?: string | readonly string[]): Promise<StorageCookie[]> {
    this.#assertOpen();
    const cookies = this.raw.cookies();
    if (urls === undefined) return cookies;
    const targets = typeof urls === "string" ? [urls] : urls;
    if (targets.length === 0) return [];
    return cookies.filter((cookie) =>
      targets.some((url) => cookieMatchesUrl(cookie, url)),
    );
  }

  async addCookies(cookies: readonly AddCookieInput[]): Promise<void> {
    this.#assertOpen();
    const state = this.raw.exportStorageState();
    const merged = new Map<string, StorageCookie>();
    for (const cookie of state.cookies) {
      merged.set(cookieKey(cookie), cookie);
    }
    for (const input of cookies) {
      const cookie = toStorageCookie(input);
      merged.set(cookieKey(cookie), cookie);
    }
    const next: StorageState = {
      cookies: [...merged.values()],
      origins: state.origins,
    };
    if (state.indexedDB !== undefined) next.indexedDB = state.indexedDB;
    this.raw.importStorageState(next);
  }

  async clearCookies(): Promise<void> {
    this.#assertOpen();
    this.raw.clearCookies();
  }

  async storageState(): Promise<StorageState> {
    this.#assertOpen();
    return this.raw.exportStorageState();
  }

  async addInitScript(
    script: string | ((arg?: unknown) => unknown),
    arg?: unknown,
  ): Promise<void> {
    this.#assertOpen();
    this.raw.addInitScript(serializeInitScript(script, arg));
  }

  isClosed(): boolean {
    return this.#closed || this.raw.isDisposed();
  }

  async close(): Promise<void> {
    if (this.#closed) return;
    this.#closed = true;
    for (const page of [...this.#pages]) await page.close();
    this.#pages.clear();
    this.raw.dispose();
    this.#onClose();
  }

  #assertOpen(): void {
    if (this.isClosed()) throw new PlaywrightError("context is closed");
  }
}

export class PlaywrightPage {
  readonly raw: BrowserTab;
  readonly keyboard: PlaywrightKeyboard;
  readonly mouse: PlaywrightMouse;
  readonly #context: PlaywrightContext;
  readonly #testIdAttribute: string;
  readonly #onClose: () => void;
  #defaultTimeoutMs: number;
  #defaultNavigationTimeoutMs: number;
  #viewport: ViewportSize | null;
  #closed = false;

  constructor(
    raw: BrowserTab,
    init: {
      context: PlaywrightContext;
      defaultTimeoutMs: number;
      defaultNavigationTimeoutMs: number;
      testIdAttribute: string;
      viewport: ViewportSize | null;
      onClose: () => void;
    },
  ) {
    this.raw = raw;
    this.#context = init.context;
    this.#defaultTimeoutMs = init.defaultTimeoutMs;
    this.#defaultNavigationTimeoutMs = init.defaultNavigationTimeoutMs;
    this.#testIdAttribute = init.testIdAttribute;
    this.#viewport = init.viewport === null ? null : { ...init.viewport };
    this.#onClose = init.onClose;
    this.keyboard = new PlaywrightKeyboard(raw);
    this.mouse = new PlaywrightMouse(raw);
  }

  context(): PlaywrightContext {
    return this.#context;
  }

  setDefaultTimeout(timeoutMs: number): void {
    this.#defaultTimeoutMs = timeoutMs;
  }

  setDefaultNavigationTimeout(timeoutMs: number): void {
    this.#defaultNavigationTimeoutMs = timeoutMs;
  }

  defaultTimeoutMs(): number {
    return this.#defaultTimeoutMs;
  }

  url(): string {
    return this.raw.url();
  }

  async title(): Promise<string> {
    this.#assertOpen();
    return this.raw.title();
  }

  async content(): Promise<string> {
    return this.evaluate(() =>
      document.documentElement ? document.documentElement.outerHTML : "",
    );
  }

  viewportSize(): ViewportSize | null {
    return this.#viewport === null ? null : { ...this.#viewport };
  }

  async setViewportSize(viewport: ViewportSize): Promise<void> {
    this.#assertOpen();
    this.#viewport = { width: viewport.width, height: viewport.height };
    this.raw.setViewport(viewport.width, viewport.height);
  }

  async addInitScript(
    script: string | ((arg?: unknown) => unknown),
    arg?: unknown,
  ): Promise<void> {
    this.#assertOpen();
    this.raw.addInitScript(serializeInitScript(script, arg));
  }

  async goto(
    url: string,
    options?: PlaywrightGotoOptions,
  ): Promise<PlaywrightResponse | null> {
    this.#assertOpen();
    const navigation = this.#navigationOptions(
      options,
      this.#defaultNavigationTimeoutMs,
    );
    if (url === "about:blank") {
      const blank = await this.raw.mount("about:blank", "", navigation);
      if (!blank.ok) {
        throw new PlaywrightNavigationError(
          `goto ${JSON.stringify(url)} failed: ${blank.reason}`,
          blank,
        );
      }
      return null;
    }
    const result = await this.raw.goto(url, navigation);
    if (!result.ok) {
      throw new PlaywrightNavigationError(
        `goto ${JSON.stringify(url)} failed: ${result.reason}`,
        result,
      );
    }
    return this.#lastResponse(result);
  }

  async setContent(
    html: string,
    options?: PlaywrightGotoOptions,
  ): Promise<void> {
    this.#assertOpen();
    const result = await this.raw.mount(
      "about:blank",
      html,
      this.#navigationOptions(options, this.#defaultNavigationTimeoutMs),
    );
    if (!result.ok) {
      throw new PlaywrightNavigationError(
        `setContent failed: ${result.reason}`,
        result,
      );
    }
  }

  async reload(
    options?: PlaywrightGotoOptions,
  ): Promise<PlaywrightResponse | null> {
    this.#assertOpen();
    const result = await this.raw.reload(
      this.#navigationOptions(options, this.#defaultNavigationTimeoutMs),
    );
    if (!result.ok) {
      throw new PlaywrightNavigationError(
        `reload ${JSON.stringify(this.raw.url())} failed: ${result.reason}`,
        result,
      );
    }
    return this.#lastResponse(result);
  }

  async goBack(
    options?: PlaywrightGotoOptions,
  ): Promise<PlaywrightResponse | null> {
    this.#assertOpen();
    if (!this.raw.canGoBack()) return null;
    const result = await this.raw.back(
      this.#navigationOptions(options, this.#defaultNavigationTimeoutMs),
    );
    if (!result.ok) {
      throw new PlaywrightNavigationError(
        `goBack from ${JSON.stringify(this.raw.url())} failed: ${result.reason}`,
        result,
      );
    }
    return this.#lastResponse(result);
  }

  async goForward(
    options?: PlaywrightGotoOptions,
  ): Promise<PlaywrightResponse | null> {
    this.#assertOpen();
    if (!this.raw.canGoForward()) return null;
    const result = await this.raw.forward(
      this.#navigationOptions(options, this.#defaultNavigationTimeoutMs),
    );
    if (!result.ok) {
      throw new PlaywrightNavigationError(
        `goForward from ${JSON.stringify(this.raw.url())} failed: ${result.reason}`,
        result,
      );
    }
    return this.#lastResponse(result);
  }

  async waitForLoadState(
    state?: WaitUntil,
    options?: { timeout?: number; signal?: AbortSignal },
  ): Promise<void> {
    this.#assertOpen();
    const timeoutMs = options?.timeout ?? this.#defaultNavigationTimeoutMs;
    const idleOptions: NavigationOptions = {
      timeoutMs,
      waitUntil: state ?? "load",
    };
    if (options?.signal !== undefined) idleOptions.signal = options.signal;
    const result = await this.raw.waitForIdle(idleOptions as IdleOptions);
    if (!result.ok) {
      if (result.reason === "timeout") {
        throw new PlaywrightTimeoutError(
          `waitForLoadState ${state ?? "load"} timed out after ${timeoutMs}ms`,
        );
      }
      throw new PlaywrightNavigationError(
        `waitForLoadState ${state ?? "load"} failed: ${result.reason}`,
        result,
      );
    }
  }

  async waitForURL(
    url: string | RegExp | ((url: URL) => boolean),
    options?: { timeout?: number; signal?: AbortSignal },
  ): Promise<void> {
    this.#assertOpen();
    const timeoutMs = options?.timeout ?? this.#defaultNavigationTimeoutMs;
    const deadline = nowMs() + timeoutMs;
    for (;;) {
      if (options?.signal?.aborted === true) {
        throw new PlaywrightError("waitForURL: aborted");
      }
      if (urlMatches(url, this.raw.url())) return;
      const remaining = deadline - nowMs();
      if (remaining <= 0) {
        throw new PlaywrightTimeoutError(
          `waitForURL timed out after ${timeoutMs}ms`,
        );
      }
      this.raw.step();
      await this.raw.waitForWake(
        Math.min(remaining, AUTO_WAIT_INTERVAL_MS),
        options?.signal,
      );
    }
  }

  async waitForSelector(
    selector: string,
    options?: PlaywrightWaitForOptions,
  ): Promise<PlaywrightLocator> {
    const locator = this.locator(selector);
    await locator.waitFor(options);
    return locator;
  }

  async waitForFunction<R, Arg = undefined>(
    fn: string | ((arg: Arg) => R | Promise<R>),
    arg?: Arg,
    options?: { timeout?: number; signal?: AbortSignal },
  ): Promise<R> {
    this.#assertOpen();
    const timeoutMs = options?.timeout ?? this.#defaultTimeoutMs;
    const deadline = nowMs() + timeoutMs;
    for (;;) {
      if (options?.signal?.aborted === true) {
        throw new PlaywrightError("waitForFunction: aborted");
      }
      const remaining = deadline - nowMs();
      if (remaining <= 0) {
        throw new PlaywrightTimeoutError(
          `waitForFunction timed out after ${timeoutMs}ms`,
        );
      }
      const value = await this.#evaluate(fn, arg, Math.max(1, remaining));
      if (value) return value;
      this.raw.step();
      await this.raw.waitForWake(
        Math.min(Math.max(1, deadline - nowMs()), AUTO_WAIT_INTERVAL_MS),
        options?.signal,
      );
    }
  }

  async waitForTimeout(timeoutMs: number): Promise<void> {
    this.#assertOpen();
    const deadline = nowMs() + Math.max(0, timeoutMs);
    for (;;) {
      const remaining = deadline - nowMs();
      if (remaining <= 0) return;
      this.raw.step();
      await this.raw.waitForWake(
        Math.min(Math.max(1, deadline - nowMs()), AUTO_WAIT_INTERVAL_MS),
      );
    }
  }

  async evaluate<R, Arg = undefined>(
    fn: string | ((arg: Arg) => R | Promise<R>),
    arg?: Arg,
  ): Promise<R> {
    return this.#evaluate(fn, arg, this.#defaultTimeoutMs);
  }

  async screenshot(
    options?: PlaywrightScreenshotOptions,
  ): Promise<Uint8Array> {
    this.#assertOpen();
    const viewport = this.#viewport ?? DEFAULT_VIEWPORT;
    const frame = await this.raw.render(viewport.width, viewport.height);
    return encodePng(frame.width, frame.height, frame.rgba, options?.clip);
  }

  locator(
    selector: string,
    options?: PlaywrightFilterOptions,
  ): PlaywrightLocator {
    const base = new PlaywrightLocator(
      this,
      parseSelector(selector),
      this.#testIdAttribute,
    );
    return options === undefined ? base : base.filter(options);
  }

  getByRole(
    role: string,
    options?: PlaywrightRoleOptions,
  ): PlaywrightLocator {
    const stepOptions = roleStepOptions(options);
    const step: LocatorStep =
      Object.keys(stepOptions).length === 0
        ? { kind: "role", role }
        : { kind: "role", role, options: stepOptions };
    return this.#locatorStep(step);
  }

  getByText(
    text: string | RegExp,
    options?: PlaywrightTextOptions,
  ): PlaywrightLocator {
    return this.#locatorStep({
      kind: "text",
      text: toTextMatchSpec(text, options?.exact ?? false),
    });
  }

  getByLabel(
    text: string | RegExp,
    options?: PlaywrightTextOptions,
  ): PlaywrightLocator {
    return this.#locatorStep({
      kind: "label",
      text: toTextMatchSpec(text, options?.exact ?? false),
    });
  }

  getByPlaceholder(
    text: string | RegExp,
    options?: PlaywrightTextOptions,
  ): PlaywrightLocator {
    return this.#locatorStep({
      kind: "placeholder",
      text: toTextMatchSpec(text, options?.exact ?? false),
    });
  }

  getByTestId(testId: string | RegExp): PlaywrightLocator {
    return this.#locatorStep({
      kind: "testid",
      testId: toTextMatchSpec(testId),
      attribute: this.#testIdAttribute,
    });
  }

  getByAltText(
    text: string | RegExp,
    options?: PlaywrightTextOptions,
  ): PlaywrightLocator {
    return this.#locatorStep({
      kind: "alt",
      text: toTextMatchSpec(text, options?.exact ?? false),
    });
  }

  getByTitle(
    text: string | RegExp,
    options?: PlaywrightTextOptions,
  ): PlaywrightLocator {
    return this.#locatorStep({
      kind: "title",
      text: toTextMatchSpec(text, options?.exact ?? false),
    });
  }

  click(selector: string, options?: PlaywrightClickOptions): Promise<void> {
    return this.locator(selector).click(options);
  }

  dblclick(selector: string, options?: PlaywrightClickOptions): Promise<void> {
    return this.locator(selector).dblclick(options);
  }

  hover(selector: string, options?: PlaywrightActionOptions): Promise<void> {
    return this.locator(selector).hover(options);
  }

  fill(
    selector: string,
    value: string,
    options?: PlaywrightActionOptions,
  ): Promise<void> {
    return this.locator(selector).fill(value, options);
  }

  press(
    selector: string,
    key: string,
    options?: PlaywrightActionOptions,
  ): Promise<void> {
    return this.locator(selector).press(key, options);
  }

  check(selector: string, options?: PlaywrightActionOptions): Promise<void> {
    return this.locator(selector).check(options);
  }

  uncheck(selector: string, options?: PlaywrightActionOptions): Promise<void> {
    return this.locator(selector).uncheck(options);
  }

  selectOption(
    selector: string,
    values: SelectOptionInput,
    options?: PlaywrightActionOptions,
  ): Promise<string[]> {
    return this.locator(selector).selectOption(values, options);
  }

  textContent(selector: string): Promise<string | null> {
    return this.locator(selector).textContent();
  }

  innerText(selector: string): Promise<string> {
    return this.locator(selector).innerText();
  }

  getAttribute(selector: string, name: string): Promise<string | null> {
    return this.locator(selector).getAttribute(name);
  }

  isVisible(selector: string): Promise<boolean> {
    return this.locator(selector).isVisible();
  }

  isChecked(selector: string): Promise<boolean> {
    return this.locator(selector).isChecked();
  }

  isDisabled(selector: string): Promise<boolean> {
    return this.locator(selector).isDisabled();
  }

  inputValue(selector: string): Promise<string> {
    return this.locator(selector).inputValue();
  }

  $eval<R, Arg = undefined>(
    selector: string,
    fn: (element: unknown, arg: Arg) => R,
    arg?: Arg,
  ): Promise<R> {
    return this.locator(selector).first().evaluate(fn, arg);
  }

  $$eval<R, Arg = undefined>(
    selector: string,
    fn: (elements: unknown[], arg: Arg) => R,
    arg?: Arg,
  ): Promise<R> {
    return this.locator(selector).evaluateAll(fn, arg);
  }

  isClosed(): boolean {
    return this.#closed || this.raw.isDisposed();
  }

  async close(): Promise<void> {
    if (this.#closed) return;
    this.#closed = true;
    this.raw.dispose();
    this.#onClose();
  }

  async #evaluate<R, Arg>(
    fn: string | ((arg: Arg) => R | Promise<R>),
    arg: Arg | undefined,
    timeoutMs: number,
  ): Promise<R> {
    this.#assertOpen();
    const id = nextEvaluateId();
    const argLiteral =
      arg === undefined ? "undefined" : (JSON.stringify(arg) ?? "undefined");
    const call =
      typeof fn === "string"
        ? `eval(${JSON.stringify(fn)})`
        : `(${fn.toString()})(arg)`;
    const script = buildEvaluateScript(call, argLiteral, id);
    const budgetMs = Math.max(1, Math.ceil(timeoutMs));
    const first = parseEvaluateOutcome(this.raw.evalBounded(script, budgetMs));
    if (first.state === "done") return first.value as R;
    if (first.state === "error") throw evaluatePageError(first);
    const pollScript = buildEvaluatePollScript(id);
    const deadline = nowMs() + timeoutMs;
    try {
      for (;;) {
        const check = parseEvaluateOutcome(
          this.raw.evalBounded(pollScript, budgetMs),
        );
        if (check.state === "done") return check.value as R;
        if (check.state === "error") throw evaluatePageError(check);
        const remaining = deadline - nowMs();
        if (remaining <= 0) {
          throw new PlaywrightTimeoutError(
            `evaluate timed out after ${timeoutMs}ms`,
          );
        }
        this.raw.step();
        await this.raw.waitForWake(
          Math.min(remaining, EVALUATE_POLL_INTERVAL_MS),
        );
      }
    } finally {
      if (!this.isClosed()) {
        this.raw.evalBounded(pollScript, 1_000);
      }
    }
  }

  #navigationOptions(
    options: PlaywrightGotoOptions | undefined,
    fallbackTimeoutMs: number,
  ): NavigationOptions {
    const navigation: NavigationOptions = {
      timeoutMs: options?.timeout ?? fallbackTimeoutMs,
    };
    if (options?.waitUntil !== undefined) {
      navigation.waitUntil = options.waitUntil;
    }
    if (options?.signal !== undefined) navigation.signal = options.signal;
    return navigation;
  }

  #lastResponse(result: NavigationResult): PlaywrightResponse | null {
    const response = this.raw.lastResponse();
    return response === null ? null : new PlaywrightResponse(response, result);
  }

  #locatorStep(step: LocatorStep): PlaywrightLocator {
    return new PlaywrightLocator(
      this,
      [step],
      this.#testIdAttribute,
    );
  }

  #assertOpen(): void {
    if (this.isClosed()) throw new PlaywrightError("page is closed");
  }
}

export class PlaywrightLocator {
  readonly #page: PlaywrightPage;
  readonly #steps: readonly LocatorStep[];
  readonly #testIdAttribute: string;

  constructor(
    page: PlaywrightPage,
    steps: readonly LocatorStep[],
    testIdAttribute: string,
  ) {
    this.#page = page;
    this.#steps = steps;
    this.#testIdAttribute = testIdAttribute;
  }

  locator(
    selector: string,
    options?: PlaywrightFilterOptions,
  ): PlaywrightLocator {
    const base = this.#withSteps(parseSelector(selector));
    return options === undefined ? base : base.filter(options);
  }

  getByRole(
    role: string,
    options?: PlaywrightRoleOptions,
  ): PlaywrightLocator {
    const stepOptions = roleStepOptions(options);
    return this.#withStep(
      Object.keys(stepOptions).length === 0
        ? { kind: "role", role }
        : { kind: "role", role, options: stepOptions },
    );
  }

  getByText(
    text: string | RegExp,
    options?: PlaywrightTextOptions,
  ): PlaywrightLocator {
    return this.#withStep({
      kind: "text",
      text: toTextMatchSpec(text, options?.exact ?? false),
    });
  }

  getByLabel(
    text: string | RegExp,
    options?: PlaywrightTextOptions,
  ): PlaywrightLocator {
    return this.#withStep({
      kind: "label",
      text: toTextMatchSpec(text, options?.exact ?? false),
    });
  }

  getByPlaceholder(
    text: string | RegExp,
    options?: PlaywrightTextOptions,
  ): PlaywrightLocator {
    return this.#withStep({
      kind: "placeholder",
      text: toTextMatchSpec(text, options?.exact ?? false),
    });
  }

  getByTestId(testId: string | RegExp): PlaywrightLocator {
    return this.#withStep({
      kind: "testid",
      testId: toTextMatchSpec(testId),
      attribute: this.#testIdAttribute,
    });
  }

  getByAltText(
    text: string | RegExp,
    options?: PlaywrightTextOptions,
  ): PlaywrightLocator {
    return this.#withStep({
      kind: "alt",
      text: toTextMatchSpec(text, options?.exact ?? false),
    });
  }

  getByTitle(
    text: string | RegExp,
    options?: PlaywrightTextOptions,
  ): PlaywrightLocator {
    return this.#withStep({
      kind: "title",
      text: toTextMatchSpec(text, options?.exact ?? false),
    });
  }

  first(): PlaywrightLocator {
    return this.nth(0);
  }

  last(): PlaywrightLocator {
    return this.nth(-1);
  }

  nth(index: number): PlaywrightLocator {
    return this.#withStep({ kind: "nth", index });
  }

  filter(options: PlaywrightFilterOptions): PlaywrightLocator {
    const stepOptions: FilterStepOptions = {};
    if (options.hasText !== undefined) {
      stepOptions.hasText = toTextMatchSpec(options.hasText);
    }
    if (options.hasNotText !== undefined) {
      stepOptions.hasNotText = toTextMatchSpec(options.hasNotText);
    }
    if (options.has !== undefined) stepOptions.has = options.has.#steps;
    if (options.hasNot !== undefined) {
      stepOptions.hasNot = options.hasNot.#steps;
    }
    return this.#withStep({ kind: "filter", options: stepOptions });
  }

  async click(options: PlaywrightClickOptions = {}): Promise<void> {
    const target = await this.#pointer(
      options.force !== true,
      options,
    );
    await this.#pointerClick(target, mouseButtonCode(options.button), 1);
  }

  async dblclick(options: PlaywrightClickOptions = {}): Promise<void> {
    const target = await this.#pointer(options.force !== true, options);
    await this.#pointerClick(target, mouseButtonCode(options.button), 2);
  }

  async hover(options?: PlaywrightActionOptions): Promise<void> {
    const target = await this.#pointer(false, options);
    this.#page.raw.dispatchInput({
      tag: "pointer-move",
      val: { x: target.cx, y: target.cy, button: 0 },
    });
    await this.#pump();
  }

  async fill(
    value: string,
    options?: PlaywrightActionOptions,
  ): Promise<void> {
    await this.#waitOperation(
      {
        kind: "prepareFill",
        strict: true,
        mode: "select-all",
      },
      options,
    );
    if (value === "") {
      this.#page.raw.dispatchInput({ tag: "key-down", val: "\uE003" });
      this.#page.raw.dispatchInput({ tag: "key-up", val: "\uE003" });
    } else {
      this.#page.raw.dispatchInput({ tag: "insert-text", val: value });
    }
    await this.#waitOperation({ kind: "dispatchChange", strict: true }, options);
    await this.#pump();
  }

  async clear(options?: PlaywrightActionOptions): Promise<void> {
    await this.fill("", options);
  }

  async press(
    key: string,
    options?: PlaywrightActionOptions,
  ): Promise<void> {
    await this.#waitOperation({ kind: "focus", strict: true }, options);
    await this.#page.keyboard.press(key);
  }

  async pressSequentially(
    text: string,
    options?: PlaywrightActionOptions,
  ): Promise<void> {
    await this.#waitOperation(
      { kind: "prepareFill", strict: true, mode: "caret-end" },
      options,
    );
    await this.#page.keyboard.type(text);
  }

  async check(options?: PlaywrightActionOptions): Promise<void> {
    const target = await this.#pointer(true, options);
    if (target.checked) return;
    await this.#pointerClick(target, 0, 1);
  }

  async uncheck(options?: PlaywrightActionOptions): Promise<void> {
    const target = await this.#pointer(true, options);
    if (!target.checked) return;
    await this.#pointerClick(target, 0, 1);
  }

  async selectOption(
    values: SelectOptionInput,
    options?: PlaywrightActionOptions,
  ): Promise<string[]> {
    const outcome = await this.#waitOperation(
      {
        kind: "selectOption",
        strict: true,
        values: normalizeSelectOptions(values),
      },
      options,
    );
    await this.#pump();
    return stringArray(outcome);
  }

  async focus(options?: PlaywrightActionOptions): Promise<void> {
    await this.#waitOperation({ kind: "focus", strict: true }, options);
  }

  async scrollIntoViewIfNeeded(
    options?: PlaywrightActionOptions,
  ): Promise<void> {
    await this.#waitOperation(
      { kind: "scrollIntoView", strict: true },
      options,
    );
  }

  async waitFor(options: PlaywrightWaitForOptions = {}): Promise<void> {
    const state = options.state ?? "visible";
    const timeoutMs = options.timeout ?? this.#page.defaultTimeoutMs();
    const deadline = nowMs() + timeoutMs;
    for (;;) {
      if (options.signal?.aborted === true) {
        throw new PlaywrightError(
          `locator ${describeSteps(this.#steps)}: aborted`,
        );
      }
      const outcome = this.#run({ kind: "inspect", strict: false });
      const present = outcome.ok;
      if (!outcome.ok && outcome.kind !== "missing") {
        throw locatorError(this.#steps, outcome);
      }
      const visible = outcome.ok && inspectValue(outcome.value).visible;
      switch (state) {
        case "attached":
          if (present) return;
          break;
        case "detached":
          if (!present) return;
          break;
        case "visible":
          if (visible) return;
          break;
        case "hidden":
          if (!visible) return;
          break;
        default: {
          const exhaustive: never = state;
          return exhaustive;
        }
      }
      const remaining = deadline - nowMs();
      if (remaining <= 0) {
        throw new PlaywrightTimeoutError(
          `locator ${describeSteps(this.#steps)}: timeout ${timeoutMs}ms exceeded waiting for state ${state}`,
        );
      }
      this.#page.raw.step();
      await this.#page.raw.waitForWake(
        Math.min(remaining, AUTO_WAIT_INTERVAL_MS),
        options.signal,
      );
    }
  }

  async textContent(): Promise<string | null> {
    return (await this.#inspect()).textContent;
  }

  async innerText(): Promise<string> {
    return (await this.#inspect()).innerText;
  }

  async innerHTML(): Promise<string> {
    return (await this.#inspect()).innerHTML;
  }

  async inputValue(): Promise<string> {
    return (await this.#inspect()).value ?? "";
  }

  async getAttribute(name: string): Promise<string | null> {
    const outcome = await this.#waitOperation(
      { kind: "getAttribute", name, strict: true },
      undefined,
    );
    return typeof outcome === "string" ? outcome : null;
  }

  async boundingBox(): Promise<BoundingBox | null> {
    return (await this.#inspect()).box;
  }

  async evaluate<R, Arg = undefined>(
    fn: (element: unknown, arg: Arg) => R,
    arg?: Arg,
  ): Promise<R> {
    const outcome = await this.#waitOperation(
      {
        kind: "evaluate",
        strict: true,
        fnSource: fn.toString(),
        argJson: JSON.stringify(arg ?? null) ?? "null",
      },
      undefined,
    );
    return outcome as R;
  }

  async evaluateAll<R, Arg = undefined>(
    fn: (elements: unknown[], arg: Arg) => R,
    arg?: Arg,
  ): Promise<R> {
    const outcome = await this.#waitOperation(
      {
        kind: "evaluateAll",
        fnSource: fn.toString(),
        argJson: JSON.stringify(arg ?? null) ?? "null",
      },
      undefined,
    );
    return outcome as R;
  }

  async isVisible(): Promise<boolean> {
    const outcome = this.#run({ kind: "inspect", strict: false });
    if (!outcome.ok) {
      if (outcome.kind === "missing") return false;
      throw locatorError(this.#steps, outcome);
    }
    return inspectValue(outcome.value).visible;
  }

  async isHidden(): Promise<boolean> {
    const outcome = this.#run({ kind: "inspect", strict: false });
    if (!outcome.ok) {
      if (outcome.kind === "missing") return true;
      throw locatorError(this.#steps, outcome);
    }
    return !inspectValue(outcome.value).visible;
  }

  async isEnabled(): Promise<boolean> {
    const outcome = this.#run({ kind: "inspect", strict: false });
    if (!outcome.ok) {
      if (outcome.kind === "missing") return false;
      throw locatorError(this.#steps, outcome);
    }
    return inspectValue(outcome.value).enabled;
  }

  async isDisabled(): Promise<boolean> {
    const outcome = this.#run({ kind: "inspect", strict: false });
    if (!outcome.ok) {
      if (outcome.kind === "missing") return false;
      throw locatorError(this.#steps, outcome);
    }
    return !inspectValue(outcome.value).enabled;
  }

  async isChecked(): Promise<boolean> {
    const outcome = this.#run({ kind: "inspect", strict: false });
    if (!outcome.ok) {
      if (outcome.kind === "missing") return false;
      throw locatorError(this.#steps, outcome);
    }
    return inspectValue(outcome.value).checked;
  }

  async count(): Promise<number> {
    return numberValue(await this.#waitOperation({ kind: "count" }, undefined));
  }

  async all(): Promise<PlaywrightLocator[]> {
    const total = await this.count();
    return Array.from({ length: total }, (_, index) => this.nth(index));
  }

  async allTextContents(): Promise<string[]> {
    return stringArray(
      await this.#waitOperation({ kind: "allTextContents" }, undefined),
    );
  }

  async allInnerTexts(): Promise<string[]> {
    return stringArray(
      await this.#waitOperation({ kind: "allInnerTexts" }, undefined),
    );
  }

  async screenshot(
    options?: PlaywrightScreenshotOptions,
  ): Promise<Uint8Array> {
    const target = await this.#pointer(false, undefined);
    return this.#page.screenshot({
      ...(options ?? {}),
      clip: {
        x: target.x,
        y: target.y,
        width: target.width,
        height: target.height,
      },
    });
  }

  #withStep(step: LocatorStep): PlaywrightLocator {
    return new PlaywrightLocator(
      this.#page,
      [...this.#steps, step],
      this.#testIdAttribute,
    );
  }

  #withSteps(steps: readonly LocatorStep[]): PlaywrightLocator {
    return new PlaywrightLocator(
      this.#page,
      [...this.#steps, ...steps],
      this.#testIdAttribute,
    );
  }

  async #pointer(
    requireEnabled: boolean,
    options: PlaywrightActionOptions | undefined,
  ): Promise<PointerTarget> {
    const outcome = await this.#waitOperation(
      {
        kind: "preparePointer",
        strict: true,
        requireEnabled,
        scroll: true,
      },
      options,
    );
    return pointerTarget(outcome);
  }

  async #pointerClick(
    target: PointerTarget,
    button: number,
    clickCount: number,
  ): Promise<void> {
    this.#page.raw.dispatchInput({
      tag: "pointer-move",
      val: { x: target.cx, y: target.cy, button },
    });
    if (clickCount === 2) {
      this.#page.raw.dispatchInput({
        tag: "double-click",
        val: { x: target.cx, y: target.cy, button },
      });
    } else {
      this.#page.raw.dispatchInput({
        tag: "pointer-down",
        val: { x: target.cx, y: target.cy, button },
      });
      this.#page.raw.dispatchInput({
        tag: "pointer-up",
        val: { x: target.cx, y: target.cy, button },
      });
    }
    await this.#pump();
  }

  async #pump(): Promise<void> {
    const result: StepResult = this.#page.raw.step();
    if (result.inFlight > 0) {
      await this.#page.raw.waitForWake(SETTLE_INTERVAL_MS);
      this.#page.raw.step();
    }
  }

  async #inspect(): Promise<InspectValue> {
    return inspectValue(
      await this.#waitOperation(
        { kind: "inspect", strict: true },
        undefined,
      ),
    );
  }

  #run(operation: LocatorOperation): LocatorOutcome {
    const source = compileLocatorScript(this.#steps, operation);
    const raw = this.#page.raw.evalBounded(
      source,
      Math.max(1, Math.ceil(this.#page.defaultTimeoutMs())),
    );
    let parsed: unknown;
    try {
      parsed = JSON.parse(raw);
    } catch {
      throw new PlaywrightError(
        `locator ${describeSteps(this.#steps)}: invalid evaluation result`,
      );
    }
    return parseLocatorOutcome(parsed);
  }

  async #waitOperation(
    operation: LocatorOperation,
    options: PageTimeoutOptions | undefined,
  ): Promise<unknown> {
    const timeoutMs = options?.timeout ?? this.#page.defaultTimeoutMs();
    const deadline = nowMs() + timeoutMs;
    for (;;) {
      if (options?.signal?.aborted === true) {
        throw new PlaywrightError(
          `locator ${describeSteps(this.#steps)}: aborted`,
        );
      }
      const outcome = this.#run(operation);
      if (outcome.ok) return outcome.value;
      if (!RETRYABLE_LOCATOR_KINDS.has(outcome.kind)) {
        throw locatorError(this.#steps, outcome);
      }
      const remaining = deadline - nowMs();
      if (remaining <= 0) {
        throw new PlaywrightTimeoutError(
          `locator ${describeSteps(this.#steps)}: timeout ${timeoutMs}ms exceeded during ${operation.kind}`,
        );
      }
      this.#page.raw.step();
      await this.#page.raw.waitForWake(
        Math.min(remaining, AUTO_WAIT_INTERVAL_MS),
        options?.signal,
      );
    }
  }
}

export class PlaywrightKeyboard {
  readonly #raw: BrowserTab;

  constructor(raw: BrowserTab) {
    this.#raw = raw;
  }

  async down(key: string): Promise<void> {
    this.#raw.dispatchInput({
      tag: "key-down",
      val: mapKeyToWebDriver(key),
    });
  }

  async up(key: string): Promise<void> {
    this.#raw.dispatchInput({
      tag: "key-up",
      val: mapKeyToWebDriver(key),
    });
  }

  async press(chord: string): Promise<void> {
    const parsed = parseKeyChord(chord);
    for (const modifier of parsed.modifiers) {
      this.#raw.dispatchInput({ tag: "key-down", val: modifier });
    }
    this.#raw.dispatchInput({ tag: "key-down", val: parsed.key });
    this.#raw.dispatchInput({ tag: "key-up", val: parsed.key });
    for (const modifier of [...parsed.modifiers].reverse()) {
      this.#raw.dispatchInput({ tag: "key-up", val: modifier });
    }
    this.#raw.step();
  }

  async type(text: string): Promise<void> {
    for (const character of Array.from(text)) {
      this.#raw.dispatchInput({ tag: "key-down", val: character });
      this.#raw.dispatchInput({ tag: "key-up", val: character });
    }
  }

  async insertText(text: string): Promise<void> {
    this.#raw.dispatchInput({ tag: "insert-text", val: text });
  }
}

export class PlaywrightMouse {
  readonly #raw: BrowserTab;
  #x = 0;
  #y = 0;

  constructor(raw: BrowserTab) {
    this.#raw = raw;
  }

  async move(x: number, y: number): Promise<void> {
    this.#x = x;
    this.#y = y;
    this.#raw.dispatchInput({
      tag: "pointer-move",
      val: { x, y, button: 0 },
    });
  }

  async down(options?: { button?: "left" | "middle" | "right" }): Promise<void> {
    this.#raw.dispatchInput({
      tag: "pointer-down",
      val: { x: this.#x, y: this.#y, button: mouseButtonCode(options?.button) },
    });
  }

  async up(options?: { button?: "left" | "middle" | "right" }): Promise<void> {
    this.#raw.dispatchInput({
      tag: "pointer-up",
      val: { x: this.#x, y: this.#y, button: mouseButtonCode(options?.button) },
    });
  }

  async click(
    x: number,
    y: number,
    options?: PlaywrightClickOptions,
  ): Promise<void> {
    this.#x = x;
    this.#y = y;
    const button = mouseButtonCode(options?.button);
    this.#raw.dispatchInput({
      tag: "pointer-move",
      val: { x, y, button },
    });
    if ((options?.clickCount ?? 1) === 2) {
      this.#raw.dispatchInput({
        tag: "double-click",
        val: { x, y, button },
      });
    } else {
      this.#raw.dispatchInput({
        tag: "pointer-down",
        val: { x, y, button },
      });
      this.#raw.dispatchInput({
        tag: "pointer-up",
        val: { x, y, button },
      });
    }
    this.#raw.step();
  }

  async dblclick(
    x: number,
    y: number,
    options?: { button?: "left" | "middle" | "right" },
  ): Promise<void> {
    this.#x = x;
    this.#y = y;
    const button = mouseButtonCode(options?.button);
    this.#raw.dispatchInput({
      tag: "pointer-move",
      val: { x, y, button },
    });
    this.#raw.dispatchInput({ tag: "double-click", val: { x, y, button } });
    this.#raw.step();
  }

  async wheel(deltaX: number, deltaY: number): Promise<void> {
    this.#raw.dispatchInput({
      tag: "wheel",
      val: { x: this.#x, y: this.#y, deltaX, deltaY },
    });
  }
}
