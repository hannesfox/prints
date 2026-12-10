-- 0002_file_fingerprint.sql – Größe + mtime der Arbeitskopie beim letzten Abgleich.
-- Erlaubt beim Re-Scan, unveränderte Dateien ohne erneutes Hashen zu überspringen.
ALTER TABLE files ADD COLUMN seen_size INTEGER;
ALTER TABLE files ADD COLUMN seen_mtime_ns INTEGER;
