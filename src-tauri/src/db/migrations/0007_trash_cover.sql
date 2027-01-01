-- „Zuletzt gelöscht“: Projekt bleibt samt Verlauf erhalten, bis es endgültig gelöscht wird.
-- folder_name wird dann zu "deleted-<id>" (der echte Name wird wieder frei),
-- deleted_folder merkt sich den ursprünglichen Ordnernamen.
ALTER TABLE projects ADD COLUMN deleted_at TEXT;
ALTER TABLE projects ADD COLUMN deleted_folder TEXT;
-- Eigenes Titelbild (Foto), Dateiname in .printvault/covers
ALTER TABLE projects ADD COLUMN cover_image TEXT;
CREATE INDEX idx_projects_deleted ON projects(deleted_at);
