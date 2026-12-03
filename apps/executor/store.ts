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
} from "@tinybrowser/wasm";

export type SqlValue = string | number | null | ArrayBuffer;

export interface SqlRow {
  readonly [column: string]: SqlValue;
}

export interface SqlCursor<Row extends SqlRow = SqlRow> {
  readonly columnNames: readonly string[];
  readonly rowsRead: number;
  readonly rowsWritten: number;
  toArray(): Row[];
  one(): Row;
  [Symbol.iterator](): Iterator<Row>;
}

export interface SqlReaderLike {
  exec<Row extends SqlRow = SqlRow>(
    query: string,
    ...bindings: SqlValue[]
  ): SqlCursor<Row>;
}

export interface SqlLike extends SqlReaderLike {
  transaction<T>(work: (tx: SqlReaderLike) => T): T;
}

export interface StoredSession {
  readonly id: string;
  readonly userAgent: string | null;
  readonly createdAt: number;
  readonly updatedAt: number;
}

export interface TabSummary {
  readonly tabId: string;
  readonly url: string;
  readonly historyIndex: number;
  readonly historyLength: number;
  readonly updatedAt: number;
}

export interface StoredTab {
  readonly tabId: string;
  readonly state: TabState;
  readonly updatedAt: number;
}

export interface SessionSnapshot {
  readonly session: StoredSession;
  readonly storageState: StorageState;
  readonly tabs: readonly StoredTab[];
}

export interface SessionInfo {
  readonly session: StoredSession;
  readonly cookieCount: number;
  readonly localStorageOrigins: readonly string[];
  readonly indexedDbOrigins: readonly string[];
  readonly localStorageEntryCount: number;
  readonly indexedDbEntryCount: number;
  readonly tabs: readonly TabSummary[];
}

export interface SaveSessionInput {
  readonly sessionId: string;
  readonly storageState: StorageState;
  readonly tab?: {
    readonly tabId: string;
    readonly state: TabState;
  };
  readonly userAgent?: string;
  readonly now?: number;
}

export interface DeleteSessionResult {
  readonly deleted: boolean;
  readonly cookies: number;
  readonly localStorage: number;
  readonly indexedDb: number;
  readonly tabs: number;
  readonly history: number;
  readonly sessionStorage: number;
}

interface SessionRow extends SqlRow {
  readonly id: string;
  readonly user_agent: string | null;
  readonly created_at: number;
  readonly updated_at: number;
}

interface CookieRow extends SqlRow {
  readonly name: string;
  readonly value: string;
  readonly domain: string;
  readonly path: string;
  readonly expires: number;
  readonly http_only: number;
  readonly secure: number;
  readonly same_site: string;
  readonly host_only: number;
  readonly same_site_raw: string | null;
  readonly partition_key: string | null;
}

interface LocalStorageRow extends SqlRow {
  readonly origin: string;
  readonly name: string;
  readonly value: string;
}

interface IndexedDbRow extends SqlRow {
  readonly origin: string;
  readonly key: string;
  readonly value: string;
}

interface TabRow extends SqlRow {
  readonly tab_id: string;
  readonly url: string;
  readonly history_index: number;
  readonly updated_at: number;
}

interface TabSummaryRow extends TabRow {
  readonly history_length: number;
}

interface HistoryRow extends SqlRow {
  readonly kind: string;
  readonly url: string;
  readonly html: string | null;
}

interface SessionStorageRow extends SqlRow {
  readonly origin: string;
  readonly key: string;
  readonly value: string;
}

interface OriginRow extends SqlRow {
  readonly origin: string;
}

interface CountRow extends SqlRow {
  readonly count: number;
}

type CountableTable =
  | "tb_cookies"
  | "tb_local_storage"
  | "tb_indexed_db"
  | "tb_tabs"
  | "tb_tab_history"
  | "tb_session_storage";

function parseSameSite(value: string): SameSitePolicy {
  switch (value) {
    case "Strict":
    case "Lax":
    case "None":
      return value;
    default:
      throw new Error(`invalid cookie same-site: ${value}`);
  }
}

function parseSameSiteRaw(value: string | null): "Default" | undefined {
  if (value === null) return undefined;
  if (value === "Default") return "Default";
  throw new Error(`invalid raw cookie same-site: ${value}`);
}

function readSession(
  sql: SqlReaderLike,
  sessionId: string,
): StoredSession | undefined {
  const rows = sql
    .exec<SessionRow>(
      "SELECT id, user_agent, created_at, updated_at FROM tb_sessions WHERE id = ?",
      sessionId,
    )
    .toArray();
  const row = rows[0];
  if (row === undefined) return undefined;
  return {
    id: row.id,
    userAgent: row.user_agent,
    createdAt: row.created_at,
    updatedAt: row.updated_at,
  };
}

export function getSession(
  sql: SqlReaderLike,
  sessionId: string,
): StoredSession | undefined {
  return readSession(sql, sessionId);
}

export function loadStorageState(
  sql: SqlReaderLike,
  sessionId: string,
): StorageState {
  const cookies = sql
    .exec<CookieRow>(
      "SELECT name, value, domain, path, expires, http_only, secure, same_site, host_only, same_site_raw, partition_key FROM tb_cookies WHERE session_id = ? ORDER BY idx",
      sessionId,
    )
    .toArray()
    .map((row): StorageCookie => {
      const sameSiteRaw = parseSameSiteRaw(row.same_site_raw);
      return {
        name: row.name,
        value: row.value,
        domain: row.domain,
        path: row.path,
        expires: row.expires,
        httpOnly: row.http_only !== 0,
        secure: row.secure !== 0,
        sameSite: parseSameSite(row.same_site),
        hostOnly: row.host_only !== 0,
        ...(sameSiteRaw === undefined ? {} : { sameSiteRaw }),
        ...(row.partition_key === null
          ? {}
          : { partitionKey: row.partition_key }),
      };
    });

  const localStorageRows = sql
    .exec<LocalStorageRow>(
      "SELECT origin, name, value FROM tb_local_storage WHERE session_id = ? ORDER BY origin, name",
      sessionId,
    )
    .toArray();
  const origins: StorageOrigin[] = [];
  for (const row of localStorageRows) {
    const entry: StorageOriginEntry = { name: row.name, value: row.value };
    const last = origins[origins.length - 1];
    if (last !== undefined && last.origin === row.origin) {
      last.localStorage.push(entry);
    } else {
      origins.push({ origin: row.origin, localStorage: [entry] });
    }
  }

  const indexedDbRows = sql
    .exec<IndexedDbRow>(
      "SELECT origin, key, value FROM tb_indexed_db WHERE session_id = ? ORDER BY origin, key",
      sessionId,
    )
    .toArray();
  const indexedDB: IndexedDbOrigin[] = [];
  for (const row of indexedDbRows) {
    const entry: StorageEntry = { key: row.key, value: row.value };
    const last = indexedDB[indexedDB.length - 1];
    if (last !== undefined && last.origin === row.origin) {
      last.entries.push(entry);
    } else {
      indexedDB.push({ origin: row.origin, entries: [entry] });
    }
  }

  return { cookies, origins, indexedDB };
}

export function loadTabState(
  sql: SqlReaderLike,
  sessionId: string,
  tabId: string,
): TabState | undefined {
  const tabRows = sql
    .exec<TabRow>(
      "SELECT tab_id, url, history_index, updated_at FROM tb_tabs WHERE session_id = ? AND tab_id = ?",
      sessionId,
      tabId,
    )
    .toArray();
  const tab = tabRows[0];
  if (tab === undefined) return undefined;

  const history = sql
    .exec<HistoryRow>(
      "SELECT kind, url, html FROM tb_tab_history WHERE session_id = ? AND tab_id = ? ORDER BY idx",
      sessionId,
      tabId,
    )
    .toArray()
    .map((row): HistoryEntry => {
      switch (row.kind) {
        case "remote":
          return { tag: "remote", val: row.url };
        case "local":
          return { tag: "local", val: [row.url, row.html ?? ""] };
        default:
          throw new Error(`invalid tab history kind: ${row.kind}`);
      }
    });

  const sessionStorageRows = sql
    .exec<SessionStorageRow>(
      "SELECT origin, key, value FROM tb_session_storage WHERE session_id = ? AND tab_id = ? ORDER BY origin, key",
      sessionId,
      tabId,
    )
    .toArray();
  const sessionStorage: TabSessionStorageOrigin[] = [];
  for (const row of sessionStorageRows) {
    const entry: StorageEntry = { key: row.key, value: row.value };
    const last = sessionStorage[sessionStorage.length - 1];
    if (last !== undefined && last.origin === row.origin) {
      last.entries.push(entry);
    } else {
      sessionStorage.push({ origin: row.origin, entries: [entry] });
    }
  }

  return {
    url: tab.url,
    history,
    historyIndex: tab.history_index,
    sessionStorage,
  };
}

export function hasTab(
  sql: SqlReaderLike,
  sessionId: string,
  tabId: string,
): boolean {
  return (
    sql
      .exec(
        "SELECT 1 AS present FROM tb_tabs WHERE session_id = ? AND tab_id = ?",
        sessionId,
        tabId,
      )
      .toArray().length > 0
  );
}

export function listTabs(
  sql: SqlReaderLike,
  sessionId: string,
): TabSummary[] {
  return sql
    .exec<TabSummaryRow>(
      "SELECT t.tab_id, t.url, t.history_index, t.updated_at, (SELECT COUNT(*) FROM tb_tab_history h WHERE h.session_id = t.session_id AND h.tab_id = t.tab_id) AS history_length FROM tb_tabs t WHERE t.session_id = ? ORDER BY t.tab_id",
      sessionId,
    )
    .toArray()
    .map((row) => ({
      tabId: row.tab_id,
      url: row.url,
      historyIndex: row.history_index,
      historyLength: row.history_length,
      updatedAt: row.updated_at,
    }));
}

export function loadSession(
  sql: SqlReaderLike,
  sessionId: string,
): SessionSnapshot | undefined {
  const session = readSession(sql, sessionId);
  if (session === undefined) return undefined;

  const tabs: StoredTab[] = [];
  for (const summary of listTabs(sql, sessionId)) {
    const state = loadTabState(sql, sessionId, summary.tabId);
    if (state !== undefined) {
      tabs.push({
        tabId: summary.tabId,
        state,
        updatedAt: summary.updatedAt,
      });
    }
  }

  return {
    session,
    storageState: loadStorageState(sql, sessionId),
    tabs,
  };
}

function countRows(
  sql: SqlReaderLike,
  table: CountableTable,
  sessionId: string,
): number {
  return Number(
    sql
      .exec<CountRow>(`SELECT COUNT(*) AS count FROM ${table} WHERE session_id = ?`, sessionId)
      .one().count,
  );
}

export function loadSessionInfo(
  sql: SqlReaderLike,
  sessionId: string,
): SessionInfo | undefined {
  const session = readSession(sql, sessionId);
  if (session === undefined) return undefined;

  const localStorageOrigins = sql
    .exec<OriginRow>(
      "SELECT DISTINCT origin FROM tb_local_storage WHERE session_id = ? ORDER BY origin",
      sessionId,
    )
    .toArray()
    .map((row) => row.origin);
  const indexedDbOrigins = sql
    .exec<OriginRow>(
      "SELECT DISTINCT origin FROM tb_indexed_db WHERE session_id = ? ORDER BY origin",
      sessionId,
    )
    .toArray()
    .map((row) => row.origin);

  return {
    session,
    cookieCount: countRows(sql, "tb_cookies", sessionId),
    localStorageOrigins,
    indexedDbOrigins,
    localStorageEntryCount: countRows(sql, "tb_local_storage", sessionId),
    indexedDbEntryCount: countRows(sql, "tb_indexed_db", sessionId),
    tabs: listTabs(sql, sessionId),
  };
}

function replaceStorage(
  tx: SqlReaderLike,
  sessionId: string,
  state: StorageState,
): void {
  tx.exec("DELETE FROM tb_cookies WHERE session_id = ?", sessionId);
  tx.exec("DELETE FROM tb_local_storage WHERE session_id = ?", sessionId);
  tx.exec("DELETE FROM tb_indexed_db WHERE session_id = ?", sessionId);

  for (const [idx, cookie] of state.cookies.entries()) {
    tx.exec(
      "INSERT INTO tb_cookies (session_id, idx, name, value, domain, path, expires, http_only, secure, same_site, host_only, same_site_raw, partition_key) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
      sessionId,
      idx,
      cookie.name,
      cookie.value,
      cookie.domain,
      cookie.path,
      cookie.expires,
      cookie.httpOnly ? 1 : 0,
      cookie.secure ? 1 : 0,
      cookie.sameSite,
      (cookie.hostOnly ?? !cookie.domain.startsWith(".")) ? 1 : 0,
      cookie.sameSiteRaw ?? null,
      cookie.partitionKey ?? null,
    );
  }

  for (const origin of state.origins) {
    for (const entry of origin.localStorage) {
      tx.exec(
        "INSERT INTO tb_local_storage (session_id, origin, name, value) VALUES (?, ?, ?, ?)",
        sessionId,
        origin.origin,
        entry.name,
        entry.value,
      );
    }
  }

  for (const origin of state.indexedDB ?? []) {
    for (const entry of origin.entries) {
      tx.exec(
        "INSERT INTO tb_indexed_db (session_id, origin, key, value) VALUES (?, ?, ?, ?)",
        sessionId,
        origin.origin,
        entry.key,
        entry.value,
      );
    }
  }
}

function replaceTab(
  tx: SqlReaderLike,
  sessionId: string,
  tabId: string,
  state: TabState,
  now: number,
): void {
  tx.exec(
    "DELETE FROM tb_tabs WHERE session_id = ? AND tab_id = ?",
    sessionId,
    tabId,
  );
  tx.exec(
    "DELETE FROM tb_tab_history WHERE session_id = ? AND tab_id = ?",
    sessionId,
    tabId,
  );
  tx.exec(
    "DELETE FROM tb_session_storage WHERE session_id = ? AND tab_id = ?",
    sessionId,
    tabId,
  );

  tx.exec(
    "INSERT INTO tb_tabs (session_id, tab_id, url, history_index, updated_at) VALUES (?, ?, ?, ?, ?)",
    sessionId,
    tabId,
    state.url,
    state.historyIndex,
    now,
  );

  for (const [idx, entry] of state.history.entries()) {
    switch (entry.tag) {
      case "remote":
        tx.exec(
          "INSERT INTO tb_tab_history (session_id, tab_id, idx, kind, url, html) VALUES (?, ?, ?, ?, ?, ?)",
          sessionId,
          tabId,
          idx,
          "remote",
          entry.val,
          null,
        );
        break;
      case "local":
        tx.exec(
          "INSERT INTO tb_tab_history (session_id, tab_id, idx, kind, url, html) VALUES (?, ?, ?, ?, ?, ?)",
          sessionId,
          tabId,
          idx,
          "local",
          entry.val[0],
          entry.val[1],
        );
        break;
      default: {
        const exhaustive: never = entry;
        return exhaustive;
      }
    }
  }

  for (const origin of state.sessionStorage) {
    for (const entry of origin.entries) {
      tx.exec(
        "INSERT INTO tb_session_storage (session_id, tab_id, origin, key, value) VALUES (?, ?, ?, ?, ?)",
        sessionId,
        tabId,
        origin.origin,
        entry.key,
        entry.value,
      );
    }
  }
}

export function saveSessionState(
  sql: SqlLike,
  input: SaveSessionInput,
): StoredSession {
  const now = input.now ?? Date.now();
  return sql.transaction((tx) => {
    const existing = readSession(tx, input.sessionId);
    if (existing === undefined) {
      tx.exec(
        "INSERT INTO tb_sessions (id, user_agent, created_at, updated_at) VALUES (?, ?, ?, ?)",
        input.sessionId,
        input.userAgent ?? null,
        now,
        now,
      );
    } else {
      tx.exec(
        "UPDATE tb_sessions SET user_agent = COALESCE(?, user_agent), updated_at = ? WHERE id = ?",
        input.userAgent ?? null,
        now,
        input.sessionId,
      );
    }

    replaceStorage(tx, input.sessionId, input.storageState);
    if (input.tab !== undefined) {
      replaceTab(tx, input.sessionId, input.tab.tabId, input.tab.state, now);
    }

    const saved = readSession(tx, input.sessionId);
    if (saved === undefined) {
      throw new Error(`session ${input.sessionId} was not saved`);
    }
    return saved;
  });
}

export function deleteSession(
  sql: SqlLike,
  sessionId: string,
): DeleteSessionResult {
  return sql.transaction((tx) => {
    const session = readSession(tx, sessionId);
    if (session === undefined) {
      return {
        deleted: false,
        cookies: 0,
        localStorage: 0,
        indexedDb: 0,
        tabs: 0,
        history: 0,
        sessionStorage: 0,
      };
    }

    const result: DeleteSessionResult = {
      deleted: true,
      cookies: countRows(tx, "tb_cookies", sessionId),
      localStorage: countRows(tx, "tb_local_storage", sessionId),
      indexedDb: countRows(tx, "tb_indexed_db", sessionId),
      tabs: countRows(tx, "tb_tabs", sessionId),
      history: countRows(tx, "tb_tab_history", sessionId),
      sessionStorage: countRows(tx, "tb_session_storage", sessionId),
    };

    tx.exec("DELETE FROM tb_cookies WHERE session_id = ?", sessionId);
    tx.exec("DELETE FROM tb_local_storage WHERE session_id = ?", sessionId);
    tx.exec("DELETE FROM tb_indexed_db WHERE session_id = ?", sessionId);
    tx.exec("DELETE FROM tb_tab_history WHERE session_id = ?", sessionId);
    tx.exec("DELETE FROM tb_session_storage WHERE session_id = ?", sessionId);
    tx.exec("DELETE FROM tb_tabs WHERE session_id = ?", sessionId);
    tx.exec("DELETE FROM tb_sessions WHERE id = ?", sessionId);

    return result;
  });
}
