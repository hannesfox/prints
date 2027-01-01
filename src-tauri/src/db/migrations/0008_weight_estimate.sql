-- 0008_weight_estimate.sql – 3MF ohne Gewichtsangabe erneut auslesen (jetzt mit Schätzung)
UPDATE versions SET analyzed = 0
WHERE file_id IN (SELECT id FROM files WHERE kind = '3mf')
  AND id NOT IN (SELECT version_id FROM meta WHERE key = 'weight_g');
