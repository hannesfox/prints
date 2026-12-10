-- 0003_version_analysis.sql – Wurden Metadaten/Vorschaubild einer Version schon ausgelesen?
ALTER TABLE versions ADD COLUMN analyzed INTEGER NOT NULL DEFAULT 0;
CREATE INDEX idx_versions_pending ON versions(analyzed) WHERE analyzed = 0;
CREATE INDEX idx_projects_name ON projects(name COLLATE NOCASE);
