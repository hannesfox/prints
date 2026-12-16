-- 0006_smart_albums.sql – Intelligente Alben: gespeicherte Suchen/Filter.
-- `query` ist JSON aus dem Frontend (Suchtext, Filter, Sortierung); das
-- Backend speichert es unverändert, damit relative Zeiträume („7 Tage“)
-- bei jedem Öffnen neu berechnet werden.
CREATE TABLE smart_albums (
  id         TEXT PRIMARY KEY,
  name       TEXT NOT NULL,
  query      TEXT NOT NULL,
  created_at TEXT NOT NULL
);
