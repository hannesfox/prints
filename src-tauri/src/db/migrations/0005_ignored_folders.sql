-- 0005_ignored_folders.sql – Ordner, deren Projekt „nur aus der Bibliothek“ entfernt wurde.
-- Import und Watcher übernehmen sie nicht erneut, bis der Nutzer sie wieder aufnimmt.
CREATE TABLE ignored_folders (
  folder_name TEXT PRIMARY KEY COLLATE NOCASE,
  ignored_at  TEXT NOT NULL
);
