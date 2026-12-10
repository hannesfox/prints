//! Inhaltsadressierter Blob-Speicher in `.printvault/objects/<xx>/<rest>`.
//!
//! - Blob-Name = blake3-Hash des Inhalts (hex), erste 2 Zeichen = Unterordner.
//! - Schreiben: in `tmp/` kopieren (dabei hashen) → fsync → umbenennen → read-only.
//! - Auslesen: in eine versteckte Nachbardatei des Ziels kopieren (dabei Hash prüfen)
//!   → fsync → umbenennen. So entsteht nie eine halb geschriebene Arbeitskopie.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::library::LibraryLayout;

const BUF_SIZE: usize = 256 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlobInfo {
    pub hash: String,
    pub size: u64,
}

/// Ergebnis der Prüfung eines einzelnen Blobs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlobState {
    Ok,
    Missing,
    Corrupt,
}

/// Blob-Datei auf der Festplatte (für GC).
#[derive(Debug, Clone)]
pub struct StoredBlob {
    pub hash: String,
    pub path: PathBuf,
    pub size: u64,
    pub modified: Option<SystemTime>,
}

#[derive(Debug, Clone)]
pub struct ObjectStore {
    objects: PathBuf,
    tmp: PathBuf,
}

impl ObjectStore {
    pub fn new(objects: impl Into<PathBuf>, tmp: impl Into<PathBuf>) -> Self {
        Self {
            objects: objects.into(),
            tmp: tmp.into(),
        }
    }

    pub fn from_layout(layout: &LibraryLayout) -> Self {
        Self::new(layout.objects_dir(), layout.tmp_dir())
    }

    pub fn blob_path(&self, hash: &str) -> PathBuf {
        let split = hash.len().min(2);
        let (dir, rest) = hash.split_at(split);
        self.objects.join(dir).join(rest)
    }

    pub fn contains(&self, hash: &str) -> bool {
        self.blob_path(hash).is_file()
    }

    /// Hash + Größe einer Datei, streamend gelesen.
    pub fn hash_file(path: &Path) -> io::Result<BlobInfo> {
        let mut file = File::open(path)?;
        hash_copy(&mut file, &mut io::sink())
    }

    /// Legt den Inhalt von `src` als Blob ab (dedupliziert). Liefert den Hash des
    /// tatsächlich gespeicherten Inhalts.
    pub fn store_file(&self, src: &Path) -> io::Result<BlobInfo> {
        fs::create_dir_all(&self.tmp)?;
        let tmp = self.tmp.join(format!("blob-{}", uuid::Uuid::new_v4()));
        let written = (|| {
            let mut input = File::open(src)?;
            let mut out = File::create(&tmp)?;
            let info = hash_copy(&mut input, &mut out)?;
            out.sync_all()?;
            Ok::<_, io::Error>(info)
        })();
        let info = match written {
            Ok(info) => info,
            Err(e) => {
                let _ = fs::remove_file(&tmp);
                return Err(e);
            }
        };

        let dest = self.blob_path(&info.hash);
        if dest.is_file() {
            // Gleicher Inhalt existiert schon.
            let _ = fs::remove_file(&tmp);
            return Ok(info);
        }
        let parent = dest.parent().unwrap_or(&self.objects).to_path_buf();
        let placed = fs::create_dir_all(&parent).and_then(|_| {
            set_readonly(&tmp)?;
            fs::rename(&tmp, &dest)
        });
        if let Err(e) = placed {
            make_writable(&tmp);
            let _ = fs::remove_file(&tmp);
            return Err(e);
        }
        sync_dir(&parent);
        Ok(info)
    }

    /// Prüft, ob der Blob vorhanden ist und sein Inhalt zum Namen passt.
    pub fn verify_blob(&self, hash: &str) -> io::Result<BlobState> {
        match Self::hash_file(&self.blob_path(hash)) {
            Ok(info) if info.hash == hash => Ok(BlobState::Ok),
            Ok(_) => Ok(BlobState::Corrupt),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(BlobState::Missing),
            Err(e) => Err(e),
        }
    }

    /// Kopiert den Blob neben `dest` (versteckte Datei) und prüft dabei den Hash.
    /// Erst `StagedFile::commit` ersetzt `dest`. Fehlender Blob → `NotFound`,
    /// beschädigter Blob → `InvalidData`.
    pub fn stage_copy(&self, hash: &str, dest: &Path) -> io::Result<StagedFile> {
        let dir = dest
            .parent()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Ziel ohne Ordner"))?;
        let name = dest
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        // Führender Punkt: der Watcher ignoriert die Zwischendatei.
        let tmp = dir.join(format!(".{name}.pv-{}", uuid::Uuid::new_v4()));
        let staged = StagedFile {
            tmp,
            dest: dest.to_path_buf(),
            done: false,
        };
        let mut input = File::open(self.blob_path(hash))?;
        let mut out = File::create(&staged.tmp)?;
        let info = hash_copy(&mut input, &mut out)?;
        out.sync_all()?;
        drop(out);
        if info.hash != hash {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Blob {hash} ist beschädigt"),
            ));
        }
        Ok(staged)
    }

    /// Löscht einen Blob. Liefert die freigegebene Größe (0, wenn er fehlte).
    pub fn remove_blob(&self, hash: &str) -> io::Result<u64> {
        let path = self.blob_path(hash);
        let size = match fs::metadata(&path) {
            Ok(m) => m.len(),
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(0),
            Err(e) => return Err(e),
        };
        make_writable(&path);
        fs::remove_file(&path)?;
        if let Some(parent) = path.parent() {
            // Leeren Unterordner aufräumen; Fehler (nicht leer) sind egal.
            let _ = fs::remove_dir(parent);
        }
        Ok(size)
    }

    /// Alle Blob-Dateien auf der Festplatte.
    pub fn list_blobs(&self) -> io::Result<Vec<StoredBlob>> {
        let mut out = Vec::new();
        let dirs = match fs::read_dir(&self.objects) {
            Ok(d) => d,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(out),
            Err(e) => return Err(e),
        };
        for dir in dirs {
            let dir = dir?;
            if !dir.file_type()?.is_dir() {
                continue;
            }
            let prefix = dir.file_name().to_string_lossy().into_owned();
            for entry in fs::read_dir(dir.path())? {
                let entry = entry?;
                let meta = entry.metadata()?;
                if !meta.is_file() {
                    continue;
                }
                out.push(StoredBlob {
                    hash: format!("{prefix}{}", entry.file_name().to_string_lossy()),
                    path: entry.path(),
                    size: meta.len(),
                    modified: meta.modified().ok(),
                });
            }
        }
        Ok(out)
    }
}

/// Vorbereitete Kopie, die erst mit `commit` an ihren Platz kommt.
/// Ohne `commit` wird die Zwischendatei beim Verwerfen gelöscht.
#[derive(Debug)]
pub struct StagedFile {
    tmp: PathBuf,
    dest: PathBuf,
    done: bool,
}

impl StagedFile {
    pub fn dest(&self) -> &Path {
        &self.dest
    }

    /// Ersetzt das Ziel atomar (rename; unter Windows mit REPLACE_EXISTING).
    pub fn commit(mut self) -> io::Result<()> {
        fs::rename(&self.tmp, &self.dest)?;
        self.done = true;
        if let Some(dir) = self.dest.parent() {
            sync_dir(dir);
        }
        Ok(())
    }
}

impl Drop for StagedFile {
    fn drop(&mut self) {
        if !self.done {
            let _ = fs::remove_file(&self.tmp);
        }
    }
}

/// Kopiert `input` nach `output` und berechnet dabei blake3-Hash und Größe.
fn hash_copy(input: &mut impl Read, output: &mut impl Write) -> io::Result<BlobInfo> {
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0u8; BUF_SIZE];
    let mut size = 0u64;
    loop {
        let n = match input.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        hasher.update(&buf[..n]);
        output.write_all(&buf[..n])?;
        size += n as u64;
    }
    output.flush()?;
    Ok(BlobInfo {
        hash: hasher.finalize().to_hex().to_string(),
        size,
    })
}

fn set_readonly(path: &Path) -> io::Result<()> {
    let mut perms = fs::metadata(path)?.permissions();
    perms.set_readonly(true);
    fs::set_permissions(path, perms)
}

/// Unter Windows lassen sich schreibgeschützte Dateien nicht löschen.
#[cfg(windows)]
fn make_writable(path: &Path) {
    if let Ok(meta) = fs::metadata(path) {
        let mut perms = meta.permissions();
        #[allow(clippy::permissions_set_readonly_false)] // nur Windows: Attribut entfernen
        perms.set_readonly(false);
        let _ = fs::set_permissions(path, perms);
    }
}

#[cfg(not(windows))]
fn make_writable(_path: &Path) {}

/// Ordner-Eintrag dauerhaft machen (nur Unix nötig/möglich).
#[cfg(unix)]
fn sync_dir(dir: &Path) {
    if let Ok(f) = File::open(dir) {
        let _ = f.sync_all();
    }
}

#[cfg(not(unix))]
fn sync_dir(_dir: &Path) {}

#[cfg(test)]
mod tests {
    use super::*;

    fn store(dir: &Path) -> ObjectStore {
        ObjectStore::new(dir.join("objects"), dir.join("tmp"))
    }

    #[test]
    fn stores_content_addressed_and_readonly() {
        let dir = tempfile::tempdir().unwrap();
        let s = store(dir.path());
        let src = dir.path().join("a.stl");
        fs::write(&src, b"solid a").unwrap();

        let info = s.store_file(&src).unwrap();
        assert_eq!(info.size, 7);
        assert_eq!(info.hash, blake3::hash(b"solid a").to_hex().to_string());
        let path = s.blob_path(&info.hash);
        assert!(path.starts_with(dir.path().join("objects").join(&info.hash[..2])));
        assert_eq!(fs::read(&path).unwrap(), b"solid a");
        assert!(fs::metadata(&path).unwrap().permissions().readonly());
        // tmp ist wieder leer
        assert_eq!(fs::read_dir(dir.path().join("tmp")).unwrap().count(), 0);
    }

    #[test]
    fn same_content_is_stored_once() {
        let dir = tempfile::tempdir().unwrap();
        let s = store(dir.path());
        fs::write(dir.path().join("a"), b"x").unwrap();
        fs::write(dir.path().join("b"), b"x").unwrap();
        let a = s.store_file(&dir.path().join("a")).unwrap();
        let b = s.store_file(&dir.path().join("b")).unwrap();
        assert_eq!(a, b);
        assert_eq!(s.list_blobs().unwrap().len(), 1);
    }

    #[test]
    fn stage_copy_writes_writable_file_only_on_commit() {
        let dir = tempfile::tempdir().unwrap();
        let s = store(dir.path());
        let src = dir.path().join("a");
        fs::write(&src, b"inhalt").unwrap();
        let info = s.store_file(&src).unwrap();

        let dest = dir.path().join("out.3mf");
        fs::write(&dest, b"alt").unwrap();
        let staged = s.stage_copy(&info.hash, &dest).unwrap();
        assert_eq!(fs::read(&dest).unwrap(), b"alt");
        staged.commit().unwrap();
        assert_eq!(fs::read(&dest).unwrap(), b"inhalt");
        assert!(!fs::metadata(&dest).unwrap().permissions().readonly());

        // Verworfene Kopie hinterlässt nichts.
        drop(s.stage_copy(&info.hash, &dir.path().join("x.stl")).unwrap());
        let leftovers: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .filter_map(Result::ok)
            .filter(|e| e.file_name().to_string_lossy().contains(".pv-"))
            .collect();
        assert!(leftovers.is_empty());
    }

    #[test]
    fn detects_missing_and_corrupt_blobs() {
        let dir = tempfile::tempdir().unwrap();
        let s = store(dir.path());
        let src = dir.path().join("a");
        fs::write(&src, b"inhalt").unwrap();
        let info = s.store_file(&src).unwrap();
        assert_eq!(s.verify_blob(&info.hash).unwrap(), BlobState::Ok);

        let path = s.blob_path(&info.hash);
        make_writable_for_test(&path);
        fs::write(&path, b"kaputt").unwrap();
        assert_eq!(s.verify_blob(&info.hash).unwrap(), BlobState::Corrupt);
        let err = s.stage_copy(&info.hash, &dir.path().join("o")).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);

        s.remove_blob(&info.hash).unwrap();
        assert_eq!(s.verify_blob(&info.hash).unwrap(), BlobState::Missing);
    }

    fn make_writable_for_test(path: &Path) {
        let mut perms = fs::metadata(path).unwrap().permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        perms.set_readonly(false);
        fs::set_permissions(path, perms).unwrap();
    }
}
