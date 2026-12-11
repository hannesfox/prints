-- 0004_thumbnail_render.sql – Rendern des Vorschaubilds im Frontend ist fehlgeschlagen.
-- Verhindert endlose Wiederholungen; wird beim Öffnen der Bibliothek zurückgesetzt.
ALTER TABLE versions ADD COLUMN thumbnail_failed INTEGER NOT NULL DEFAULT 0;
