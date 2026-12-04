ALTER TABLE tb_sessions ADD COLUMN label TEXT;
ALTER TABLE tb_sessions ADD COLUMN viewport_width INTEGER;
ALTER TABLE tb_sessions ADD COLUMN viewport_height INTEGER;
ALTER TABLE tb_sessions ADD COLUMN extra_headers_json TEXT;
ALTER TABLE tb_sessions ADD COLUMN blocked_urls_json TEXT;
ALTER TABLE tb_sessions ADD COLUMN init_scripts_json TEXT;
ALTER TABLE tb_sessions ADD COLUMN dialog_policy TEXT;

CREATE TABLE tb_artifacts (
  id TEXT PRIMARY KEY NOT NULL,
  session_id TEXT,
  kind TEXT NOT NULL,
  content TEXT NOT NULL,
  created_at INTEGER NOT NULL
);

CREATE TABLE tb_snapshots (
  session_id TEXT NOT NULL,
  tab_id TEXT NOT NULL,
  snapshot_id TEXT NOT NULL,
  url TEXT NOT NULL,
  doc_generation TEXT NOT NULL,
  refs_json TEXT NOT NULL,
  seen_keys_json TEXT NOT NULL,
  created_at INTEGER NOT NULL,
  PRIMARY KEY (session_id, tab_id)
);

CREATE TABLE tb_logs (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  session_id TEXT NOT NULL,
  tab_id TEXT NOT NULL,
  kind TEXT NOT NULL,
  level TEXT NOT NULL,
  text TEXT NOT NULL,
  count INTEGER NOT NULL DEFAULT 1,
  read_at INTEGER,
  created_at INTEGER NOT NULL
);

CREATE INDEX tb_artifacts_by_created ON tb_artifacts (created_at);
CREATE INDEX tb_logs_by_session_tab ON tb_logs (session_id, tab_id, id);
