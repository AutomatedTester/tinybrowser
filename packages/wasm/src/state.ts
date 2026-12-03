import { StateConversionError } from "./types.js";
import type {
  HistoryEntry,
  IndexedDbOrigin,
  SameSitePolicy,
  StorageCookie,
  StorageEntry,
  StorageOrigin,
  StorageOriginEntry,
  StorageState,
  TabSessionStorageOrigin,
  TabState,
  WitCookie,
  WitHistoryEntry,
  WitOriginStorage,
  WitStorageEntry,
  WitStorageState,
  WitTabState,
} from "./types.js";

type JsonObject = Record<string, unknown>;

interface NormalizedStorageCookie extends Omit<StorageCookie, "hostOnly"> {
  hostOnly: boolean;
}

// https://webidl.spec.whatwg.org/#idl-DOMString
export function encodeDomString(value: string): string {
  return JSON.stringify(value);
}

export function decodeDomString(raw: string): string {
  try {
    const parsed: unknown = JSON.parse(raw);
    return typeof parsed === "string" ? parsed : raw;
  } catch {
    return raw;
  }
}

function expectObject(value: unknown, path: string): JsonObject {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new StateConversionError(path, "expected an object");
  }
  return value as JsonObject;
}

function expectArray(value: unknown, path: string): unknown[] {
  if (!Array.isArray(value)) {
    throw new StateConversionError(path, "expected an array");
  }
  return value;
}

function expectString(value: unknown, path: string): string {
  if (typeof value !== "string") {
    throw new StateConversionError(path, "expected a string");
  }
  return value;
}

function expectBoolean(value: unknown, path: string): boolean {
  if (typeof value !== "boolean") {
    throw new StateConversionError(path, "expected a boolean");
  }
  return value;
}

function expectInteger(value: unknown, path: string): number {
  if (typeof value !== "number" || !Number.isSafeInteger(value)) {
    throw new StateConversionError(path, "expected a safe integer");
  }
  return value;
}

function optionalString(
  record: JsonObject,
  key: string,
  path: string,
): string | undefined {
  const value = record[key];
  if (value === undefined) return undefined;
  return expectString(value, `${path}.${key}`);
}

function optionalBoolean(
  record: JsonObject,
  key: string,
  path: string,
): boolean | undefined {
  const value = record[key];
  if (value === undefined) return undefined;
  return expectBoolean(value, `${path}.${key}`);
}

function parsePublicSameSite(
  value: unknown,
  path: string,
): { sameSite: SameSitePolicy; sameSiteRaw?: "Default" } {
  switch (value) {
    case "Strict":
    case "Lax":
    case "None":
      return { sameSite: value };
    case "Default":
      return { sameSite: "Lax", sameSiteRaw: "Default" };
    default:
      throw new StateConversionError(
        path,
        'expected "Strict", "Lax", "None", or "Default"',
      );
  }
}

function parseWitSameSite(value: string): {
  sameSite: SameSitePolicy;
  sameSiteRaw?: "Default";
} {
  switch (value) {
    case "Strict":
    case "Lax":
    case "None":
      return { sameSite: value };
    case "Default":
      return { sameSite: "Lax", sameSiteRaw: "Default" };
    default:
      throw new StateConversionError(
        "cookie.sameSite",
        `unexpected value ${JSON.stringify(value)}`,
      );
  }
}

function parseStorageCookie(
  value: unknown,
  path: string,
): NormalizedStorageCookie {
  const record = expectObject(value, path);
  const name = expectString(record.name, `${path}.name`);
  const cookieValue = expectString(record.value, `${path}.value`);
  const domain = expectString(record.domain, `${path}.domain`);
  if (domain.length === 0 || domain === ".") {
    throw new StateConversionError(`${path}.domain`, "expected a cookie domain");
  }
  const cookiePath = expectString(record.path, `${path}.path`);

  const expiresValue = record.expires;
  let expires: number;
  if (expiresValue === undefined) {
    expires = -1;
  } else {
    const parsed = expectInteger(expiresValue, `${path}.expires`);
    if (parsed < -1) {
      throw new StateConversionError(
        `${path}.expires`,
        "expected Unix seconds or -1",
      );
    }
    expires = parsed;
  }

  const httpOnly = expectBoolean(record.httpOnly, `${path}.httpOnly`);
  const secure = expectBoolean(record.secure, `${path}.secure`);
  const parsedSameSite = parsePublicSameSite(
    record.sameSite,
    `${path}.sameSite`,
  );
  const sameSiteRawValue = record.sameSiteRaw;
  if (sameSiteRawValue !== undefined && sameSiteRawValue !== "Default") {
    throw new StateConversionError(
      `${path}.sameSiteRaw`,
      'expected "Default" when present',
    );
  }
  const sameSiteRaw =
    sameSiteRawValue === "Default" ? "Default" : parsedSameSite.sameSiteRaw;
  const hostOnly =
    optionalBoolean(record, "hostOnly", path) ?? !domain.startsWith(".");
  const partitionKey = optionalString(record, "partitionKey", path);

  return {
    name,
    value: cookieValue,
    domain,
    path: cookiePath,
    expires,
    httpOnly,
    secure,
    sameSite: parsedSameSite.sameSite,
    hostOnly,
    ...(sameSiteRaw === undefined ? {} : { sameSiteRaw }),
    ...(partitionKey === undefined ? {} : { partitionKey }),
  };
}

function parseStorageOriginEntry(
  value: unknown,
  path: string,
): StorageOriginEntry {
  const record = expectObject(value, path);
  return {
    name: expectString(record.name, `${path}.name`),
    value: expectString(record.value, `${path}.value`),
  };
}

function parseStorageOrigin(value: unknown, path: string): StorageOrigin {
  const record = expectObject(value, path);
  return {
    origin: expectString(record.origin, `${path}.origin`),
    localStorage: expectArray(
      record.localStorage,
      `${path}.localStorage`,
    ).map((entry, index) =>
      parseStorageOriginEntry(entry, `${path}.localStorage[${index}]`),
    ),
  };
}

function parseStorageEntry(value: unknown, path: string): StorageEntry {
  const record = expectObject(value, path);
  return {
    key: expectString(record.key, `${path}.key`),
    value: expectString(record.value, `${path}.value`),
  };
}

function parseIndexedDbOrigin(value: unknown, path: string): IndexedDbOrigin {
  const record = expectObject(value, path);
  return {
    origin: expectString(record.origin, `${path}.origin`),
    entries: expectArray(record.entries, `${path}.entries`).map(
      (entry, index) => parseStorageEntry(entry, `${path}.entries[${index}]`),
    ),
  };
}

function parseHistoryEntry(value: unknown, path: string): HistoryEntry {
  const record = expectObject(value, path);
  switch (record.tag) {
    case "remote":
      return { tag: "remote", val: expectString(record.val, `${path}.val`) };
    case "local": {
      const pair = expectArray(record.val, `${path}.val`);
      if (pair.length !== 2) {
        throw new StateConversionError(
          `${path}.val`,
          "expected a [state, url] pair",
        );
      }
      return {
        tag: "local",
        val: [
          expectString(pair[0], `${path}.val[0]`),
          expectString(pair[1], `${path}.val[1]`),
        ],
      };
    }
    default:
      throw new StateConversionError(
        `${path}.tag`,
        'expected "remote" or "local"',
      );
  }
}

function parseTabSessionStorage(
  value: unknown,
  path: string,
): TabSessionStorageOrigin {
  const record = expectObject(value, path);
  return {
    origin: expectString(record.origin, `${path}.origin`),
    entries: expectArray(record.entries, `${path}.entries`).map(
      (entry, index) => parseStorageEntry(entry, `${path}.entries[${index}]`),
    ),
  };
}

export function parseStorageState(value: unknown): StorageState {
  const record = expectObject(value, "storageState");
  const cookies = expectArray(record.cookies, "storageState.cookies").map(
    (cookie, index) => parseStorageCookie(cookie, `storageState.cookies[${index}]`),
  );
  const origins = expectArray(record.origins, "storageState.origins").map(
    (origin, index) => parseStorageOrigin(origin, `storageState.origins[${index}]`),
  );
  const indexedDbValue = record.indexedDB;
  const indexedDB =
    indexedDbValue === undefined
      ? undefined
      : expectArray(indexedDbValue, "storageState.indexedDB").map(
          (origin, index) =>
            parseIndexedDbOrigin(origin, `storageState.indexedDB[${index}]`),
        );

  return {
    cookies,
    origins,
    ...(indexedDB === undefined ? {} : { indexedDB }),
  };
}

export function parseTabState(value: unknown): TabState {
  const record = expectObject(value, "tabState");
  const url = expectString(record.url, "tabState.url");
  const history = expectArray(record.history, "tabState.history").map(
    (entry, index) => parseHistoryEntry(entry, `tabState.history[${index}]`),
  );
  const historyIndex = expectInteger(
    record.historyIndex,
    "tabState.historyIndex",
  );
  if (historyIndex < 0) {
    throw new StateConversionError(
      "tabState.historyIndex",
      "expected a non-negative index",
    );
  }
  if (history.length === 0) {
    if (historyIndex !== 0) {
      throw new StateConversionError(
        "tabState.historyIndex",
        "expected 0 for an empty history",
      );
    }
  } else if (historyIndex >= history.length) {
    throw new StateConversionError(
      "tabState.historyIndex",
      "expected an index inside history",
    );
  }
  const sessionStorage = expectArray(
    record.sessionStorage,
    "tabState.sessionStorage",
  ).map((origin, index) =>
    parseTabSessionStorage(origin, `tabState.sessionStorage[${index}]`),
  );

  return { url, history, historyIndex, sessionStorage };
}

function witCookieFromNormalized(cookie: NormalizedStorageCookie): WitCookie {
  const domain = cookie.domain.startsWith(".")
    ? cookie.domain.slice(1)
    : cookie.domain;
  if (domain.length === 0) {
    throw new StateConversionError(
      "cookie.domain",
      "expected a cookie domain without a leading dot",
    );
  }
  return {
    name: cookie.name,
    value: cookie.value,
    domain,
    path: cookie.path,
    ...(cookie.expires === -1 ? {} : { expires: BigInt(cookie.expires) }),
    hostOnly: cookie.hostOnly,
    secure: cookie.secure,
    httpOnly: cookie.httpOnly,
    sameSite: cookie.sameSiteRaw === "Default" ? "Default" : cookie.sameSite,
    ...(cookie.partitionKey === undefined
      ? {}
      : { partitionKey: cookie.partitionKey }),
  };
}

export function cookieToWit(cookie: StorageCookie): WitCookie {
  return witCookieFromNormalized(parseStorageCookie(cookie, "cookie"));
}

export function cookieFromWit(cookie: WitCookie): StorageCookie {
  const baseDomain = cookie.domain.startsWith(".")
    ? cookie.domain.slice(1)
    : cookie.domain;
  if (baseDomain.length === 0) {
    throw new StateConversionError("cookie.domain", "expected a cookie domain");
  }
  const parsedSameSite = parseWitSameSite(cookie.sameSite);
  let expires = -1;
  if (cookie.expires !== undefined) {
    const seconds = Number(cookie.expires);
    if (!Number.isSafeInteger(seconds) || seconds < 0) {
      throw new StateConversionError(
        "cookie.expires",
        "expected safe non-negative Unix seconds",
      );
    }
    expires = seconds;
  }
  return {
    name: cookie.name,
    value: cookie.value,
    domain: cookie.hostOnly ? baseDomain : `.${baseDomain}`,
    path: cookie.path,
    expires,
    httpOnly: cookie.httpOnly,
    secure: cookie.secure,
    sameSite: parsedSameSite.sameSite,
    hostOnly: cookie.hostOnly,
    ...(parsedSameSite.sameSiteRaw === undefined
      ? {}
      : { sameSiteRaw: parsedSameSite.sameSiteRaw }),
    ...(cookie.partitionKey === undefined
      ? {}
      : { partitionKey: cookie.partitionKey }),
  };
}

function rawWitEntriesFrom(entries: StorageEntry[]): WitStorageEntry[] {
  return entries.map(({ key, value }) => ({ key, value }));
}

function encodedWitEntriesFrom(entries: StorageEntry[]): WitStorageEntry[] {
  return entries.map(({ key, value }) => ({
    key: encodeDomString(key),
    value: encodeDomString(value),
  }));
}

function witLocalStorageOriginFrom(origin: StorageOrigin): WitOriginStorage {
  return {
    origin: origin.origin,
    entries: origin.localStorage.map(({ name, value }) => ({
      key: encodeDomString(name),
      value: encodeDomString(value),
    })),
  };
}

function witIndexedDbOriginFrom(origin: IndexedDbOrigin): WitOriginStorage {
  return {
    origin: origin.origin,
    entries: rawWitEntriesFrom(origin.entries),
  };
}

export function storageStateToWit(state: StorageState): WitStorageState {
  const parsed = parseStorageState(state);
  return {
    cookies: parsed.cookies.map((cookie) =>
      witCookieFromNormalized(parseStorageCookie(cookie, "cookie")),
    ),
    localStorage: parsed.origins.map(witLocalStorageOriginFrom),
    indexedDb: (parsed.indexedDB ?? []).map(witIndexedDbOriginFrom),
  };
}

export function storageStateFromWit(state: WitStorageState): StorageState {
  return {
    cookies: state.cookies.map(cookieFromWit),
    origins: state.localStorage.map((origin) => ({
      origin: origin.origin,
      localStorage: origin.entries.map(({ key, value }) => ({
        name: decodeDomString(key),
        value: decodeDomString(value),
      })),
    })),
    indexedDB: state.indexedDb.map((origin) => ({
      origin: origin.origin,
      entries: origin.entries.map(({ key, value }) => ({ key, value })),
    })),
  };
}

function cloneWitHistoryEntry(entry: WitHistoryEntry): WitHistoryEntry {
  switch (entry.tag) {
    case "remote":
      return { tag: "remote", val: entry.val };
    case "local":
      return { tag: "local", val: [entry.val[0], entry.val[1]] };
    default: {
      const exhaustive: never = entry;
      return exhaustive;
    }
  }
}

function cloneHistoryEntry(entry: HistoryEntry): HistoryEntry {
  switch (entry.tag) {
    case "remote":
      return { tag: "remote", val: entry.val };
    case "local":
      return { tag: "local", val: [entry.val[0], entry.val[1]] };
    default: {
      const exhaustive: never = entry;
      return exhaustive;
    }
  }
}

export function tabStateFromWit(state: WitTabState): TabState {
  return {
    url: state.url,
    history: state.history.map(cloneWitHistoryEntry),
    historyIndex: state.historyIndex,
    sessionStorage: state.sessionStorage.map((origin) => ({
      origin: origin.origin,
      entries: origin.entries.map(({ key, value }) => ({
        key: decodeDomString(key),
        value: decodeDomString(value),
      })),
    })),
  };
}

export function tabStateToWit(state: TabState): WitTabState {
  const parsed = parseTabState(state);
  return {
    url: parsed.url,
    history: parsed.history.map(cloneHistoryEntry),
    historyIndex: parsed.historyIndex,
    sessionStorage: parsed.sessionStorage.map((origin) => ({
      origin: origin.origin,
      entries: encodedWitEntriesFrom(origin.entries),
    })),
  };
}
