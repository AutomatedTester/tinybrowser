import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, test } from "bun:test";

import type { StorageCookie, StorageState, TabState } from "@tinybrowser/wasm";

import {
  deleteSession,
  getSession,
  hasTab,
  loadSession,
  loadSessionInfo,
  saveSessionState,
  type SqlCursor,
  type SqlLike,
  type SqlReaderLike,
  type SqlRow,
  type SqlValue,
} from "../store.js";

const migrationSql = readFileSync(
  new URL("../migrations/0001_tinybrowser.sql", import.meta.url),
  "utf8",
);

function toBinding(
  value: SqlValue,
): string | number | null | Uint8Array {
  return value instanceof ArrayBuffer ? new Uint8Array(value) : value;
}

function createCursor<Row extends SqlRow>(
  rows: Row[],
  columnNames: readonly string[],
  rowsWritten: number,
): SqlCursor<Row> {
  return {
    columnNames,
    rowsRead: rows.length,
    rowsWritten,
    toArray: () => rows,
    one: () => {
      const row = rows[0];
      if (rows.length !== 1 || row === undefined) {
        throw new Error(`expected one row, got ${rows.length}`);
      }
      return row;
    },
    [Symbol.iterator]: () => rows[Symbol.iterator](),
  };
}

function createSql(db: Database): SqlLike {
  const exec = <Row extends SqlRow = SqlRow>(
    query: string,
    ...bindings: SqlValue[]
  ): SqlCursor<Row> => {
    const statement = db.prepare(query);
    const params = bindings.map(toBinding);
    const columnNames = [...statement.columnNames];
    if (columnNames.length > 0) {
      const rows = statement.all(...params) as unknown as Row[];
      return createCursor(rows, columnNames, 0);
    }
    const info = statement.run(...params);
    return createCursor<Row>([], columnNames, Number(info.changes));
  };
  const reader: SqlReaderLike = { exec };
  return {
    exec,
    transaction<T>(work: (tx: SqlReaderLike) => T): T {
      return db.transaction(() => work(reader))();
    },
  };
}

function cookie(
  name: string,
  domain: string,
  overrides: Partial<StorageCookie> = {},
): StorageCookie {
  return {
    name,
    value: `${name}-value`,
    domain,
    path: "/",
    expires: -1,
    httpOnly: false,
    secure: false,
    sameSite: "Lax",
    hostOnly: !domain.startsWith("."),
    ...overrides,
  };
}

function storageFixture(): StorageState {
  return {
    cookies: [
      cookie("sid", ".example.com", {
        value: "session-token",
        expires: 1_900_000_000,
        httpOnly: true,
        secure: true,
        sameSite: "Lax",
        partitionKey: "https://example.com",
      }),
      cookie("theme", "example.com", {
        value: "dark",
        path: "/app",
        sameSite: "Strict",
      }),
      cookie("legacy", "example.com", {
        value: "1",
        expires: 0,
        sameSite: "Lax",
        sameSiteRaw: "Default",
      }),
    ],
    origins: [
      {
        origin: "https://app.example.com",
        localStorage: [{ name: "token", value: "xyz" }],
      },
      {
        origin: "https://example.com",
        localStorage: [
          { name: "a", value: "1" },
          { name: "b", value: "2" },
        ],
      },
    ],
    indexedDB: [
      {
        origin: "https://example.com",
        entries: [
          { key: "db1", value: '{"v":1}' },
          { key: "db2", value: '{"v":2}' },
        ],
      },
    ],
  };
}

function tabFixture(): TabState {
  return {
    url: "https://example.com/next",
    history: [
      { tag: "remote", val: "https://example.com/start" },
      {
        tag: "local",
        val: ["https://example.com/local", "<html><body>local</body></html>"],
      },
      { tag: "remote", val: "https://example.com/next" },
    ],
    historyIndex: 2,
    sessionStorage: [
      {
        origin: "https://app.example.com",
        entries: [{ key: "k3", value: "v3" }],
      },
      {
        origin: "https://example.com",
        entries: [
          { key: "k1", value: "v1" },
          { key: "k2", value: "v2" },
        ],
      },
    ],
  };
}

describe("store", () => {
  let db: Database;
  let sql: SqlLike;

  beforeEach(() => {
    db = new Database(":memory:");
    db.exec(migrationSql);
    sql = createSql(db);
  });

  afterEach(() => {
    db.close();
  });

  test("applies the migration to real SQLite", () => {
    const tables = db
      .prepare(
        "SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name",
      )
      .all() as unknown as Array<{ name: string }>;
    expect(tables.map((row) => row.name)).toEqual([
      "tb_cookies",
      "tb_indexed_db",
      "tb_local_storage",
      "tb_session_storage",
      "tb_sessions",
      "tb_tab_history",
      "tb_tabs",
    ]);

    const indexes = db
      .prepare(
        "SELECT name FROM sqlite_master WHERE type = 'index' AND name LIKE 'tb_%' ORDER BY name",
      )
      .all() as unknown as Array<{ name: string }>;
    expect(indexes.map((row) => row.name)).toEqual([
      "tb_cookies_by_domain",
      "tb_indexed_db_by_origin",
      "tb_local_storage_by_origin",
      "tb_session_storage_by_tab",
      "tb_tab_history_by_tab",
      "tb_tabs_by_session",
    ]);
  });

  test("round-trips storageState, tabState, and session metadata", () => {
    const storageState = storageFixture();
    const tabState = tabFixture();

    const saved = saveSessionState(sql, {
      sessionId: "s1",
      userAgent: "TinyTest/1.0",
      storageState,
      tab: { tabId: "main", state: tabState },
      now: 1000,
    });
    expect(saved).toEqual({
      id: "s1",
      userAgent: "TinyTest/1.0",
      createdAt: 1000,
      updatedAt: 1000,
    });

    const snapshot = loadSession(sql, "s1");
    expect(snapshot).not.toBeUndefined();
    if (snapshot === undefined) throw new Error("session missing");
    expect(snapshot.storageState).toEqual(storageState);
    expect(snapshot.tabs).toEqual([
      { tabId: "main", state: tabState, updatedAt: 1000 },
    ]);
    expect(hasTab(sql, "s1", "main")).toBe(true);
    expect(hasTab(sql, "s1", "missing")).toBe(false);

    const info = loadSessionInfo(sql, "s1");
    expect(info).not.toBeUndefined();
    if (info === undefined) throw new Error("session info missing");
    expect(info.cookieCount).toBe(3);
    expect(info.localStorageOrigins).toEqual([
      "https://app.example.com",
      "https://example.com",
    ]);
    expect(info.indexedDbOrigins).toEqual(["https://example.com"]);
    expect(info.localStorageEntryCount).toBe(3);
    expect(info.indexedDbEntryCount).toBe(2);
    expect(info.tabs).toEqual([
      {
        tabId: "main",
        url: "https://example.com/next",
        historyIndex: 2,
        historyLength: 3,
        updatedAt: 1000,
      },
    ]);
  });

  test("replaces storage and history while keeping session identity", () => {
    saveSessionState(sql, {
      sessionId: "s1",
      userAgent: "TinyTest/1.0",
      storageState: storageFixture(),
      tab: { tabId: "main", state: tabFixture() },
      now: 1000,
    });

    const replacement: StorageState = {
      cookies: [cookie("only", "example.com")],
      origins: [
        {
          origin: "https://example.com",
          localStorage: [{ name: "only", value: "1" }],
        },
      ],
      indexedDB: [],
    };
    const replacementTab: TabState = {
      url: "https://example.com/only",
      history: [{ tag: "remote", val: "https://example.com/only" }],
      historyIndex: 0,
      sessionStorage: [],
    };

    saveSessionState(sql, {
      sessionId: "s1",
      storageState: replacement,
      tab: { tabId: "main", state: replacementTab },
      now: 2000,
    });

    const snapshot = loadSession(sql, "s1");
    expect(snapshot).not.toBeUndefined();
    if (snapshot === undefined) throw new Error("session missing");
    expect(snapshot.session).toEqual({
      id: "s1",
      userAgent: "TinyTest/1.0",
      createdAt: 1000,
      updatedAt: 2000,
    });
    expect(snapshot.storageState).toEqual(replacement);
    expect(snapshot.tabs).toEqual([
      { tabId: "main", state: replacementTab, updatedAt: 2000 },
    ]);
  });

  test("updates one tab without deleting another tab", () => {
    saveSessionState(sql, {
      sessionId: "s1",
      storageState: storageFixture(),
      tab: { tabId: "main", state: tabFixture() },
      now: 1000,
    });

    const secondTab: TabState = {
      url: "https://second.example.com/",
      history: [{ tag: "remote", val: "https://second.example.com/" }],
      historyIndex: 0,
      sessionStorage: [
        {
          origin: "https://second.example.com",
          entries: [{ key: "second", value: "1" }],
        },
      ],
    };
    saveSessionState(sql, {
      sessionId: "s1",
      storageState: storageFixture(),
      tab: { tabId: "second", state: secondTab },
      now: 2000,
    });

    let snapshot = loadSession(sql, "s1");
    expect(snapshot).not.toBeUndefined();
    if (snapshot === undefined) throw new Error("session missing");
    expect(snapshot.tabs.map((tab) => tab.tabId)).toEqual(["main", "second"]);
    expect(snapshot.tabs[0]?.state).toEqual(tabFixture());
    expect(snapshot.tabs[1]?.state).toEqual(secondTab);

    const updatedMain: TabState = {
      ...tabFixture(),
      historyIndex: 1,
    };
    saveSessionState(sql, {
      sessionId: "s1",
      storageState: storageFixture(),
      tab: { tabId: "main", state: updatedMain },
      now: 3000,
    });

    snapshot = loadSession(sql, "s1");
    expect(snapshot).not.toBeUndefined();
    if (snapshot === undefined) throw new Error("session missing");
    expect(snapshot.tabs.map((tab) => tab.tabId)).toEqual(["main", "second"]);
    expect(snapshot.tabs[0]?.state).toEqual(updatedMain);
    expect(snapshot.tabs[1]?.state).toEqual(secondTab);
  });

  test("deletes a session and every row it owns", () => {
    saveSessionState(sql, {
      sessionId: "s1",
      storageState: storageFixture(),
      tab: { tabId: "main", state: tabFixture() },
      now: 1000,
    });

    const result = deleteSession(sql, "s1");
    expect(result).toEqual({
      deleted: true,
      cookies: 3,
      localStorage: 3,
      indexedDb: 2,
      tabs: 1,
      history: 3,
      sessionStorage: 3,
    });
    expect(getSession(sql, "s1")).toBeUndefined();
    expect(loadSession(sql, "s1")).toBeUndefined();

    expect(deleteSession(sql, "s1")).toEqual({
      deleted: false,
      cookies: 0,
      localStorage: 0,
      indexedDb: 0,
      tabs: 0,
      history: 0,
      sessionStorage: 0,
    });
  });

  test("keeps sessions isolated when several are written around each other", () => {
    const first: StorageState = {
      cookies: [cookie("shared", "one.test", { value: "one" })],
      origins: [
        {
          origin: "https://shared.test",
          localStorage: [{ name: "shared", value: "one" }],
        },
      ],
      indexedDB: [],
    };
    const second: StorageState = {
      cookies: [cookie("shared", "two.test", { value: "two" })],
      origins: [
        {
          origin: "https://shared.test",
          localStorage: [{ name: "shared", value: "two" }],
        },
      ],
      indexedDB: [],
    };
    const firstTab: TabState = {
      ...tabFixture(),
      url: "https://one.test/",
    };
    const secondTab: TabState = {
      ...tabFixture(),
      url: "https://two.test/",
    };

    saveSessionState(sql, {
      sessionId: "one",
      storageState: first,
      tab: { tabId: "main", state: firstTab },
      now: 1000,
    });
    saveSessionState(sql, {
      sessionId: "two",
      storageState: second,
      tab: { tabId: "main", state: secondTab },
      now: 2000,
    });

    expect(loadSession(sql, "one")?.storageState).toEqual(first);
    expect(loadSession(sql, "two")?.storageState).toEqual(second);
    expect(loadSession(sql, "one")?.tabs[0]?.state).toEqual(firstTab);
    expect(loadSession(sql, "two")?.tabs[0]?.state).toEqual(secondTab);

    const updatedFirst: StorageState = {
      cookies: [cookie("shared-updated", "one.test", { value: "one" })],
      origins: [],
      indexedDB: [],
    };
    saveSessionState(sql, {
      sessionId: "one",
      storageState: updatedFirst,
      tab: { tabId: "main", state: firstTab },
      now: 3000,
    });

    expect(loadSession(sql, "one")?.storageState).toEqual(updatedFirst);
    expect(loadSession(sql, "two")?.storageState).toEqual(second);

    deleteSession(sql, "two");
    expect(loadSession(sql, "one")?.storageState).toEqual(updatedFirst);
    expect(loadSession(sql, "two")).toBeUndefined();
  });

  test("rolls back a failed replacement", () => {
    saveSessionState(sql, {
      sessionId: "s1",
      userAgent: "TinyTest/1.0",
      storageState: storageFixture(),
      tab: { tabId: "main", state: tabFixture() },
      now: 1000,
    });
    const before = loadSession(sql, "s1");
    expect(before).not.toBeUndefined();

    const duplicate: StorageState = {
      cookies: [],
      origins: [
        {
          origin: "https://duplicate.test",
          localStorage: [
            { name: "same", value: "1" },
            { name: "same", value: "2" },
          ],
        },
      ],
      indexedDB: [],
    };

    expect(() =>
      saveSessionState(sql, {
        sessionId: "s1",
        storageState: duplicate,
        tab: { tabId: "main", state: tabFixture() },
        now: 2000,
      }),
    ).toThrow();

    expect(loadSession(sql, "s1")).toEqual(before);
  });
});
