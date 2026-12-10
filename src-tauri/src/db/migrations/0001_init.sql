-- 0001_init.sql – Grundschema (siehe CLAUDE.md, Abschnitt 6)

CREATE TABLE projects (
  id            TEXT PRIMARY KEY,          -- UUID v4
  name          TEXT NOT NULL,             -- Anzeigename (änderbar)
  folder_name   TEXT NOT NULL UNIQUE,      -- relativer Ordnername, z. B. "Benchy_2026-12-10"
  created_at    TEXT NOT NULL,             -- ISO 8601 UTC
  updated_at    TEXT NOT NULL,
  favorite      INTEGER NOT NULL DEFAULT 0,
  notes         TEXT NOT NULL DEFAULT '',
  cover_file_id TEXT                       -- welches Vorschaubild die Kachel zeigt
);

CREATE TABLE files (
  id                 TEXT PRIMARY KEY,     -- UUID, stabil über alle Versionen
  project_id         TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  file_name          TEXT NOT NULL,        -- "Benchy.3mf"
  kind               TEXT NOT NULL,        -- '3mf' | 'stl' | 'step'
  head_version_id    TEXT,                 -- aktuelle Version (wie Git HEAD)
  deleted_at         TEXT,                 -- Soft-Delete
  UNIQUE(project_id, file_name)
);

CREATE TABLE versions (
  id              TEXT PRIMARY KEY,        -- UUID
  file_id         TEXT NOT NULL REFERENCES files(id) ON DELETE CASCADE,
  number          INTEGER NOT NULL,        -- 1, 2, 3 … (fortlaufend je Datei)
  parent_id       TEXT REFERENCES versions(id),
  blob_hash       TEXT NOT NULL,           -- blake3 hex → objects/
  size            INTEGER NOT NULL,
  created_at      TEXT NOT NULL,
  message         TEXT NOT NULL,
  source          TEXT NOT NULL,           -- 'import' | 'watch' | 'restore' | 'manual'
  restored_from   TEXT REFERENCES versions(id),
  label           TEXT,
  UNIQUE(file_id, number)
);

CREATE TABLE blobs (
  hash      TEXT PRIMARY KEY,
  size      INTEGER NOT NULL,
  refcount  INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE thumbnails (
  version_id  TEXT PRIMARY KEY REFERENCES versions(id) ON DELETE CASCADE,
  path        TEXT NOT NULL,               -- relativ zu .printvault/thumbnails
  source      TEXT NOT NULL                -- 'embedded' | 'rendered'
);

CREATE TABLE meta (
  version_id  TEXT NOT NULL REFERENCES versions(id) ON DELETE CASCADE,
  key         TEXT NOT NULL,
  value       TEXT NOT NULL,
  PRIMARY KEY (version_id, key)
);

CREATE TABLE tags (id TEXT PRIMARY KEY, name TEXT NOT NULL UNIQUE COLLATE NOCASE);
CREATE TABLE project_tags (
  project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  tag_id     TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
  PRIMARY KEY (project_id, tag_id)
);

CREATE VIRTUAL TABLE search_index USING fts5(
  project_id UNINDEXED, name, file_names, tags, notes,
  tokenize = 'unicode61 remove_diacritics 2'
);

-- Indizes für häufige Abfragen
CREATE INDEX idx_files_project ON files(project_id);
CREATE INDEX idx_versions_file ON versions(file_id);
CREATE INDEX idx_versions_blob ON versions(blob_hash);
CREATE INDEX idx_projects_created ON projects(created_at);
CREATE INDEX idx_projects_updated ON projects(updated_at);
