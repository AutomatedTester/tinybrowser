CREATE TABLE tb_sessions (
  id TEXT PRIMARY KEY NOT NULL,
  user_agent TEXT,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL
);

CREATE TABLE tb_cookies (
  session_id TEXT NOT NULL,
  idx INTEGER NOT NULL,
  name TEXT NOT NULL,
  value TEXT NOT NULL,
  domain TEXT NOT NULL,
  path TEXT NOT NULL,
  expires INTEGER NOT NULL,
  http_only INTEGER NOT NULL,
  secure INTEGER NOT NULL,
  same_site TEXT NOT NULL,
  host_only INTEGER NOT NULL,
  same_site_raw TEXT,
  partition_key TEXT,
  PRIMARY KEY (session_id, idx)
);

CREATE TABLE tb_local_storage (
  session_id TEXT NOT NULL,
  origin TEXT NOT NULL,
  name TEXT NOT NULL,
  value TEXT NOT NULL,
  PRIMARY KEY (session_id, origin, name)
);

CREATE TABLE tb_indexed_db (
  session_id TEXT NOT NULL,
  origin TEXT NOT NULL,
  key TEXT NOT NULL,
  value TEXT NOT NULL,
  PRIMARY KEY (session_id, origin, key)
);

CREATE TABLE tb_tabs (
  session_id TEXT NOT NULL,
  tab_id TEXT NOT NULL,
  url TEXT NOT NULL,
  history_index INTEGER NOT NULL,
  updated_at INTEGER NOT NULL,
  PRIMARY KEY (session_id, tab_id)
);

CREATE TABLE tb_tab_history (
  session_id TEXT NOT NULL,
  tab_id TEXT NOT NULL,
  idx INTEGER NOT NULL,
  kind TEXT NOT NULL,
  url TEXT NOT NULL,
  html TEXT,
  PRIMARY KEY (session_id, tab_id, idx)
);

CREATE TABLE tb_session_storage (
  session_id TEXT NOT NULL,
  tab_id TEXT NOT NULL,
  origin TEXT NOT NULL,
  key TEXT NOT NULL,
  value TEXT NOT NULL,
  PRIMARY KEY (session_id, tab_id, origin, key)
);

CREATE INDEX tb_cookies_by_domain ON tb_cookies (session_id, domain, path);
CREATE INDEX tb_local_storage_by_origin ON tb_local_storage (session_id, origin);
CREATE INDEX tb_indexed_db_by_origin ON tb_indexed_db (session_id, origin);
CREATE INDEX tb_tabs_by_session ON tb_tabs (session_id);
CREATE INDEX tb_tab_history_by_tab ON tb_tab_history (session_id, tab_id);
CREATE INDEX tb_session_storage_by_tab ON tb_session_storage (session_id, tab_id, origin);
