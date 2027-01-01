//! Sicherung: die gesamte Bibliothek (Projektordner + `.printvault` mit
//! Verlauf) als ZIP-Datei in einen frei wählbaren Ordner.
//!
//! - Die Datenbank wird per `VACUUM INTO` als konsistenter Schnappschuss
//!   gesichert (nie die laufende Datei samt WAL).
//! - Blobs werden nur hinzugefügt, nie verändert; während der Sicherung ist
//!   das Aufräumen (`run_gc`) gesperrt, damit kein gesicherter Verweis ins
//!   Leere zeigt.
//! - Geschrieben wird erst nach `<Name>.zip.part`, umbenannt wird nach
//!   erfolgreicher Prüfung.
//! - Wiederherstellen: ZIP entpacken und den Ordner als Bibliothek wählen.

use std::fs::{self, File};
use std::io::{self, BufWriter, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use chrono::{DateTime, Datelike, Local, Timelike};
use serde::Serialize;
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use super::{io_err, LibraryError, LibraryService, INTERNAL_DIR};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupReport {
    /// Absoluter Pfad der fertigen ZIP-Datei
    pub path: String,
    /// Größe der ZIP-Datei in Bytes
    pub size: u64,
    pub files: u64,
}

/// Fortschritt in Bytes der Quelldateien.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupProgress {
    pub done: u64,
    pub total: u64,
}

/// Setzt die Sperre beim Verlassen zurück (auch bei Fehlern).
struct RunningGuard<'a>(&'a std::sync::atomic::AtomicBool);

impl Drop for RunningGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

/// Bereits komprimierte Formate (3MF ist ein ZIP) nicht erneut packen.
fn is_compressed(path: &Path) -> bool {
    let mut head = [0u8; 4];
    let read = File::open(path).and_then(|mut f| f.read_exact(&mut head));
    read.is_ok() && (head == *b"PK\x03\x04" || head == [0x89, b'P', b'N', b'G'])
}

fn zip_time(path: &Path) -> Option<zip::DateTime> {
    let modified = fs::metadata(path).ok()?.modified().ok()?;
    let t: DateTime<Local> = modified.into();
    zip::DateTime::from_date_and_time(
        u16::try_from(t.year()).ok()?,
        t.month() as u8,
        t.day() as u8,
        t.hour() as u8,
        t.minute() as u8,
        t.second() as u8,
    )
    .ok()
}

/// `Prints-Backup_<Bibliothek>_JJJJ-MM-TT_HH-MM.zip`, bei Konflikt `_2`, …
fn backup_file_name(target_dir: &Path, library_name: &str, now: DateTime<Local>) -> PathBuf {
    let base = format!(
        "Prints-Backup_{}_{}",
        super::naming::sanitize(library_name),
        now.format("%Y-%m-%d_%H-%M")
    );
    let mut n = 1;
    loop {
        let name = if n == 1 {
            format!("{base}.zip")
        } else {
            format!("{base}_{n}.zip")
        };
        let p = target_dir.join(name);
        if !p.exists() && !p.with_extension("zip.part").exists() {
            return p;
        }
        n += 1;
    }
}

/// Abgebrochene Sicherungen dieser Bibliothek (`.zip.part`, älter als ein Tag).
fn remove_stale_parts(target: &Path, root: &Path) {
    let name = root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Bibliothek".into());
    let prefix = format!("Prints-Backup_{}_", super::naming::sanitize(&name));
    for e in fs::read_dir(target).into_iter().flatten().flatten() {
        let file = e.file_name().to_string_lossy().into_owned();
        let old = e
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|m| m.elapsed().ok())
            .is_some_and(|a| a.as_secs() > 24 * 60 * 60);
        if old && file.starts_with(&prefix) && file.ends_with(".zip.part") {
            let _ = fs::remove_file(e.path());
        }
    }
}

impl LibraryService {
    pub fn backup_running(&self) -> bool {
        self.backup_running.load(Ordering::SeqCst)
    }

    /// Sichert die Bibliothek nach `target_dir`. `progress` wird regelmäßig
    /// mit gesicherten / gesamten Bytes aufgerufen.
    pub fn create_backup(
        &self,
        target_dir: &Path,
        mut progress: impl FnMut(BackupProgress),
    ) -> Result<BackupReport, LibraryError> {
        if !target_dir.is_dir() {
            return Err(LibraryError::NotADirectory(target_dir.to_path_buf()));
        }
        let root = self.root().canonicalize().map_err(io_err(self.root()))?;
        let target = target_dir.canonicalize().map_err(io_err(target_dir))?;
        if target.starts_with(&root) {
            return Err(LibraryError::BackupInsideLibrary);
        }
        if self
            .backup_running
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Err(LibraryError::BackupRunning);
        }
        let _running = RunningGuard(&self.backup_running);

        remove_stale_parts(&target, self.root());

        // 1. Datenbank-Schnappschuss
        let tmp_dir = self
            .layout
            .tmp_dir()
            .join(format!("backup-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&tmp_dir).map_err(io_err(&tmp_dir))?;
        let result = self.write_backup(&root, &target, &tmp_dir, &mut progress);
        let _ = fs::remove_dir_all(&tmp_dir);
        result
    }

    fn write_backup(
        &self,
        root: &Path,
        target_dir: &Path,
        tmp_dir: &Path,
        progress: &mut impl FnMut(BackupProgress),
    ) -> Result<BackupReport, LibraryError> {
        let db_copy = tmp_dir.join("library.db");
        {
            // Unter der Schreibsperre: ein laufendes Aufräumen ist dann fertig,
            // neue starten wegen `backup_running` nicht.
            let _guard = self.write_lock()?;
            let conn = self.db.conn()?;
            conn.execute("VACUUM INTO ?1", [db_copy.to_string_lossy().as_ref()])?;
        }

        // 2. Dateien sammeln (ohne tmp/ und die laufende DB)
        let internal = root.join(INTERNAL_DIR);
        let skip_dir = internal.join("tmp");
        let mut files: Vec<(PathBuf, String, u64)> = Vec::new();
        for entry in WalkDir::new(root)
            .follow_links(false)
            .into_iter()
            .filter_entry(|e| e.path() != skip_dir)
        {
            let entry = entry.map_err(|e| LibraryError::Io {
                path: e.path().map(Path::to_path_buf).unwrap_or_default(),
                source: io::Error::other(e.to_string()),
            })?;
            if !entry.file_type().is_file() {
                continue;
            }
            let path = entry.path();
            if path.parent() == Some(internal.as_path())
                && path
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with("library.db"))
            {
                continue;
            }
            let Ok(rel) = path.strip_prefix(root) else {
                continue;
            };
            let Some(rel) = rel
                .components()
                .map(|c| c.as_os_str().to_str())
                .collect::<Option<Vec<_>>>()
            else {
                return Err(LibraryError::InvalidPathEncoding(path.to_path_buf()));
            };
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            files.push((path.to_path_buf(), rel.join("/"), size));
        }
        let db_size = fs::metadata(&db_copy).map(|m| m.len()).unwrap_or(0);
        files.push((db_copy, format!("{INTERNAL_DIR}/library.db"), db_size));
        files.sort_by(|a, b| a.1.cmp(&b.1));

        // 3. ZIP schreiben
        let library_name = root
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Bibliothek".into());
        let top = super::naming::sanitize(&library_name);
        let final_path = backup_file_name(target_dir, &library_name, Local::now());
        let part = final_path.with_extension("zip.part");
        let total: u64 = files.iter().map(|f| f.2).sum();

        let written = (|| -> Result<(), LibraryError> {
            let out = File::create(&part).map_err(io_err(&part))?;
            let mut zip = ZipWriter::new(BufWriter::with_capacity(1 << 20, out));
            let mut done = 0u64;
            progress(BackupProgress { done, total });
            for (path, rel, size) in &files {
                let method = if is_compressed(path) {
                    CompressionMethod::Stored
                } else {
                    CompressionMethod::Deflated
                };
                let mut options = SimpleFileOptions::default()
                    .compression_method(method)
                    .compression_level((method == CompressionMethod::Deflated).then_some(1))
                    .large_file(*size >= u64::from(u32::MAX))
                    .unix_permissions(0o644);
                if let Some(t) = zip_time(path) {
                    options = options.last_modified_time(t);
                }
                zip.start_file(format!("{top}/{rel}"), options)
                    .map_err(|e| zip_err(&part, e))?;
                let mut src = File::open(path).map_err(io_err(path))?;
                io::copy(&mut src, &mut zip).map_err(io_err(path))?;
                done += size;
                progress(BackupProgress { done, total });
            }
            let mut out = zip.finish().map_err(|e| zip_err(&part, e))?;
            out.flush().map_err(io_err(&part))?;
            let file = out
                .into_inner()
                .map_err(|e| io_err(&part)(e.into_error()))?;
            file.sync_all().map_err(io_err(&part))?;
            Ok(())
        })();
        if let Err(e) = written {
            let _ = fs::remove_file(&part);
            return Err(e);
        }

        // 4. Prüfen: lässt sich öffnen, alle Einträge vorhanden
        let entries = File::open(&part)
            .map_err(io_err(&part))
            .and_then(|f| open_archive_len(f).map_err(|e| zip_err(&part, e)));
        match entries {
            Ok(n) if n == files.len() => {}
            Ok(n) => {
                let _ = fs::remove_file(&part);
                return Err(LibraryError::Io {
                    path: part,
                    source: io::Error::other(format!(
                        "Sicherung unvollständig ({n} von {} Dateien)",
                        files.len()
                    )),
                });
            }
            Err(e) => {
                let _ = fs::remove_file(&part);
                return Err(e);
            }
        }
        fs::rename(&part, &final_path).map_err(io_err(&final_path))?;
        let size = fs::metadata(&final_path).map(|m| m.len()).unwrap_or(0);
        tracing::info!(path = %final_path.display(), size, files = files.len(), "Sicherung erstellt");
        Ok(BackupReport {
            path: final_path.to_string_lossy().into_owned(),
            size,
            files: files.len() as u64,
        })
    }
}

fn open_archive_len<R: Read + Seek>(r: R) -> zip::result::ZipResult<usize> {
    Ok(zip::ZipArchive::new(r)?.len())
}

fn zip_err(path: &Path, e: zip::result::ZipError) -> LibraryError {
    LibraryError::Io {
        path: path.to_path_buf(),
        source: io::Error::other(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vcs::VersionSource;

    fn lib_with_projects() -> (tempfile::TempDir, PathBuf, LibraryService) {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("Meine Bibliothek");
        fs::create_dir_all(&root).unwrap();
        let lib = LibraryService::open(&root).unwrap();
        let day = chrono::NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        for (name, content) in [
            ("Benchy.3mf", &b"PK\x03\x04benchy"[..]),
            ("Halter.stl", b"solid x"),
        ] {
            let src = root.join(name);
            fs::write(&src, content).unwrap();
            lib.create_project_from_loose(
                &src,
                day,
                "2026-12-10T10:00:00Z",
                VersionSource::Import,
                "Importiert",
            )
            .unwrap();
        }
        fs::write(lib.layout().tmp_dir().join("muell"), b"x").unwrap();
        let target = dir.path().join("Sicherungen");
        fs::create_dir_all(&target).unwrap();
        (dir, target, lib)
    }

    fn entries(zip_path: &Path) -> Vec<String> {
        let mut a = zip::ZipArchive::new(File::open(zip_path).unwrap()).unwrap();
        let mut names: Vec<String> = (0..a.len())
            .map(|i| a.by_index(i).unwrap().name().unwrap().to_string())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn backup_contains_projects_history_and_db_snapshot() {
        let (_d, target, lib) = lib_with_projects();
        let mut calls = Vec::new();
        let r = lib.create_backup(&target, |p| calls.push(p)).unwrap();

        let path = PathBuf::from(&r.path);
        assert!(path.is_file());
        assert!(path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("Prints-Backup_Meine Bibliothek_"));
        assert!(!path.with_extension("zip.part").exists());
        assert_eq!(calls.last().unwrap().done, calls.last().unwrap().total);

        let names = entries(&path);
        assert!(names.contains(&"Meine Bibliothek/Benchy_2026-12-10/Benchy.3mf".to_string()));
        assert!(names.contains(&"Meine Bibliothek/Halter_2026-12-10/Halter.stl".to_string()));
        assert!(names.contains(&"Meine Bibliothek/.printvault/library.db".to_string()));
        assert!(names.contains(&"Meine Bibliothek/.printvault/library.json".to_string()));
        assert_eq!(
            names
                .iter()
                .filter(|n| n.contains("/.printvault/objects/"))
                .count(),
            2
        );
        assert!(!names
            .iter()
            .any(|n| n.contains("/tmp/") || n.ends_with("-wal") || n.ends_with("-shm")));
        assert_eq!(r.files as usize, names.len());
        // Schnappschuss-Ordner wieder weg
        assert!(!fs::read_dir(lib.layout().tmp_dir()).unwrap().any(|e| e
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with("backup-")));
    }

    #[test]
    fn restored_backup_opens_as_library() {
        let (d, target, lib) = lib_with_projects();
        let r = lib.create_backup(&target, |_| {}).unwrap();
        let restore = d.path().join("Wiederhergestellt");
        let mut a = zip::ZipArchive::new(File::open(&r.path).unwrap()).unwrap();
        a.extract(&restore).unwrap();

        let restored = LibraryService::open(&restore.join("Meine Bibliothek")).unwrap();
        assert_eq!(restored.project_count().unwrap(), 2);
        assert_eq!(restored.info().library_id, lib.info().library_id);
        let report = restored.verify().unwrap();
        assert!(
            report.missing_blobs.is_empty() && report.corrupt_blobs.is_empty(),
            "{report:?}"
        );
    }

    #[test]
    fn target_inside_library_is_rejected() {
        let (_d, _t, lib) = lib_with_projects();
        let inside = lib.root().join("Benchy_2026-12-10");
        assert!(matches!(
            lib.create_backup(&inside, |_| {}),
            Err(LibraryError::BackupInsideLibrary)
        ));
    }

    #[test]
    fn gc_waits_while_backup_runs_and_second_backup_is_rejected() {
        let (_d, target, lib) = lib_with_projects();
        lib.backup_running.store(true, Ordering::SeqCst);
        assert!(matches!(lib.run_gc(), Err(LibraryError::BackupRunning)));
        assert!(matches!(
            lib.create_backup(&target, |_| {}),
            Err(LibraryError::BackupRunning)
        ));
        lib.backup_running.store(false, Ordering::SeqCst);
        assert!(lib.run_gc().is_ok());
    }

    #[test]
    fn second_backup_same_minute_gets_suffix() {
        let (_d, target, lib) = lib_with_projects();
        let now = Local::now();
        fs::write(backup_file_name(&target, "Lib", now), b"x").unwrap();
        let second = backup_file_name(&target, "Lib", now);
        assert!(second.to_string_lossy().ends_with("_2.zip"));
        drop(lib);
    }
}
