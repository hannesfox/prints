//! „Datei fertig geschrieben?“ (CLAUDE.md 8.2)
//!
//! 1. Größe + mtime lesen, warten, erneut lesen – müssen gleich sein.
//! 2. Datei zum Lesen öffnen können (Windows: Sperre durch den Slicer → später erneut).
//! 3. Bei 3MF: ZIP muss sich öffnen lassen.
//!
//! Geprüft wird stapelweise: ein Warteintervall für alle Dateien gemeinsam.

use std::collections::HashMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use crate::formats::FileKind;

#[derive(Debug, Clone, Copy)]
pub struct StabilityConfig {
    pub interval: Duration,
    pub timeout: Duration,
}

impl Default for StabilityConfig {
    fn default() -> Self {
        Self {
            interval: Duration::from_millis(1000),
            timeout: Duration::from_secs(30),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unstable {
    /// Datei ist verschwunden (z. B. Temp-Datei des Slicers umbenannt).
    Vanished,
    /// Innerhalb des Zeitlimits nicht zur Ruhe gekommen / nicht lesbar.
    TimedOut(String),
}

#[derive(Debug, Default)]
pub struct StabilityResult {
    pub stable: Vec<PathBuf>,
    pub unstable: Vec<(PathBuf, Unstable)>,
}

type Snapshot = (u64, Option<SystemTime>);

fn snapshot(path: &Path) -> Option<Snapshot> {
    let m = fs::metadata(path).ok()?;
    if !m.is_file() {
        return None;
    }
    Some((m.len(), m.modified().ok()))
}

/// Ist die Datei lesbar und (bei 3MF) ein vollständiges ZIP?
fn readable(path: &Path) -> Result<(), String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    if FileKind::from_path(path) == Some(FileKind::ThreeMf) {
        zip::ZipArchive::new(file).map_err(|e| format!("3MF unvollständig: {e}"))?;
    }
    Ok(())
}

/// Wartet, bis alle `paths` stabil sind (oder verschwinden / das Zeitlimit erreichen).
pub fn wait_until_stable(paths: Vec<PathBuf>, cfg: StabilityConfig) -> StabilityResult {
    let deadline = Instant::now() + cfg.timeout;
    let mut result = StabilityResult::default();
    let mut pending: HashMap<PathBuf, Option<Snapshot>> =
        paths.into_iter().map(|p| (p, None)).collect();
    let mut last_error: HashMap<PathBuf, String> = HashMap::new();

    loop {
        let mut still = HashMap::new();
        for (path, before) in pending {
            let Some(now) = snapshot(&path) else {
                result.unstable.push((path, Unstable::Vanished));
                continue;
            };
            if before == Some(now) {
                match readable(&path) {
                    Ok(()) => {
                        result.stable.push(path);
                        continue;
                    }
                    Err(e) => {
                        last_error.insert(path.clone(), e);
                    }
                }
            }
            still.insert(path, Some(now));
        }
        pending = still;
        if pending.is_empty() {
            break;
        }
        if Instant::now() + cfg.interval > deadline {
            for (path, _) in pending {
                let reason = last_error
                    .remove(&path)
                    .unwrap_or_else(|| "Datei wird noch geschrieben".to_string());
                result.unstable.push((path, Unstable::TimedOut(reason)));
            }
            break;
        }
        std::thread::sleep(cfg.interval);
    }
    result.stable.sort();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn fast() -> StabilityConfig {
        StabilityConfig {
            interval: Duration::from_millis(50),
            timeout: Duration::from_millis(600),
        }
    }

    fn valid_3mf(path: &Path) {
        let file = File::create(path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        zip.start_file("3D/3dmodel.model", zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"<model/>").unwrap();
        zip.finish().unwrap();
    }

    #[test]
    fn finished_files_are_stable() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.stl");
        let b = dir.path().join("b.3mf");
        fs::write(&a, b"solid").unwrap();
        valid_3mf(&b);
        let r = wait_until_stable(vec![a.clone(), b.clone()], fast());
        assert_eq!(r.stable.len(), 2, "{r:?}");
    }

    #[test]
    fn growing_file_waits_until_done() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("gross.stl");
        fs::write(&p, b"").unwrap();
        let writer_path = p.clone();
        let writer = std::thread::spawn(move || {
            let mut f = fs::OpenOptions::new()
                .append(true)
                .open(writer_path)
                .unwrap();
            for _ in 0..6 {
                f.write_all(&[b'x'; 1024]).unwrap();
                f.sync_all().unwrap();
                std::thread::sleep(Duration::from_millis(40));
            }
        });
        let cfg = StabilityConfig {
            interval: Duration::from_millis(60),
            timeout: Duration::from_secs(5),
        };
        let r = wait_until_stable(vec![p.clone()], cfg);
        writer.join().unwrap();
        assert_eq!(r.stable, vec![p.clone()]);
        assert_eq!(fs::metadata(&p).unwrap().len(), 6 * 1024);
    }

    #[test]
    fn truncated_3mf_times_out() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("halb.3mf");
        fs::write(&p, b"PK\x03\x04kaputt").unwrap();
        let r = wait_until_stable(vec![p.clone()], fast());
        assert!(r.stable.is_empty());
        assert!(matches!(&r.unstable[0].1, Unstable::TimedOut(msg) if msg.contains("3MF")));
    }

    #[test]
    fn vanished_file_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        let r = wait_until_stable(vec![dir.path().join("weg.stl")], fast());
        assert_eq!(r.unstable[0].1, Unstable::Vanished);
    }
}
