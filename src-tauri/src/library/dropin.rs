//! Drag & Drop: Dateien und Ordner von außerhalb in die Bibliothek übernehmen.
//!
//! Anders als beim Speichern aus dem Slicer (Watcher, Fall A) wird hier
//! **kopiert**: Das Original (z. B. im Download-Ordner) bleibt unangetastet.
//! - ohne Zielprojekt: jede Datei wird ein neues Projekt, ein Ordner wird ein
//!   Projekt mit allen enthaltenen 3D-Dateien (relative Pfade bleiben).
//! - mit Zielprojekt: Dateien kommen in dieses Projekt; gibt es dort schon eine
//!   Datei gleichen Namens, wird der Inhalt deren neue Version.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use walkdir::WalkDir;

use super::organizer::rel_path;
use super::{io_err, naming, LibraryError, LibraryService};
use crate::db::queries;
use crate::formats::{self, FileKind};
use crate::vcs::{self, VersionSource};

pub const MSG_DROPPED: &str = "Per Drag & Drop hinzugefügt";
pub const MSG_DROPPED_UPDATE: &str = "Per Drag & Drop aktualisiert";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DroppedProject {
    pub project_id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DropIssue {
    /// Name der Datei bzw. des Ordners (ohne Verzeichnis davor)
    pub name: String,
    pub message: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DropReport {
    pub new_projects: Vec<DroppedProject>,
    /// Alle betroffenen Projekte (für `library://changed`)
    pub project_ids: Vec<String>,
    pub files_added: u32,
    pub new_versions: u32,
    /// Inhalt war identisch mit der aktuellen Version
    pub unchanged: u32,
    /// Keine unterstützten 3D-Dateien bzw. schon in der Bibliothek
    pub skipped: Vec<DropIssue>,
    pub errors: Vec<DropIssue>,
}

/// Eine gezogene Datei oder ein gezogener Ordner mit den gefundenen 3D-Dateien.
struct DropItem {
    /// Projektname (Dateistamm bzw. Ordnername)
    name: String,
    /// (Quelle, relativer Pfad mit `/`)
    files: Vec<(PathBuf, String)>,
    is_dir: bool,
}

fn display_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.display().to_string())
}

/// Unterstützte Dateien eines Ordners (ohne versteckte/temporäre, ohne Links).
fn collect_dir(dir: &Path) -> Vec<(PathBuf, String)> {
    let mut files: Vec<(PathBuf, String)> = WalkDir::new(dir)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| {
            e.depth() == 0 || !formats::is_ignored_name(&e.file_name().to_string_lossy())
        })
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file() && formats::is_candidate(e.path()))
        .filter_map(|e| {
            let rel = e.path().strip_prefix(dir).ok()?;
            let parts: Option<Vec<&str>> =
                rel.components().map(|c| c.as_os_str().to_str()).collect();
            let rel = parts?.join("/");
            naming::is_safe_relative_path(&rel).then(|| (e.path().to_path_buf(), rel))
        })
        .collect();
    files.sort_by_key(|f| f.1.to_lowercase());
    files
}

impl LibraryService {
    /// Übernimmt gezogene Pfade (siehe Modulbeschreibung). Fehler einzelner
    /// Dateien brechen nicht ab, sie stehen im Bericht.
    pub fn import_dropped(
        &self,
        paths: &[PathBuf],
        target_project: Option<&str>,
    ) -> Result<DropReport, LibraryError> {
        let _op = self.begin_operation()?;
        let mut report = DropReport::default();
        let target = match target_project {
            Some(id) => Some(self.project_target(id)?),
            None => None,
        };

        let root = self
            .root()
            .canonicalize()
            .unwrap_or_else(|_| self.root().to_path_buf());
        let mut items = Vec::new();
        for path in paths {
            let name = display_name(path);
            let canon = path.canonicalize().unwrap_or_else(|_| path.clone());
            if canon.starts_with(&root) {
                report.skipped.push(DropIssue {
                    name,
                    message: "liegt bereits in der Bibliothek".into(),
                });
                continue;
            }
            let meta = match fs::symlink_metadata(path) {
                Ok(m) => m,
                Err(e) => {
                    report.errors.push(DropIssue {
                        name,
                        message: e.to_string(),
                    });
                    continue;
                }
            };
            let item = if meta.is_dir() {
                DropItem {
                    name: name.clone(),
                    files: collect_dir(path),
                    is_dir: true,
                }
            } else if meta.is_file() && formats::is_candidate(path) {
                let stem = Path::new(&name)
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| name.clone());
                DropItem {
                    name: stem,
                    files: vec![(path.clone(), name.clone())],
                    is_dir: false,
                }
            } else {
                DropItem {
                    name: name.clone(),
                    files: Vec::new(),
                    is_dir: false,
                }
            };
            if item.files.is_empty() {
                report.skipped.push(DropIssue {
                    name,
                    message: "kein unterstützter Dateityp".into(),
                });
                continue;
            }
            items.push(item);
        }

        for item in items {
            match &target {
                Some((project_id, folder)) => {
                    for (src, rel) in &item.files {
                        // Gezogener Ordner: Unterordner im Projekt anlegen
                        let rel = if item.is_dir {
                            format!("{}/{rel}", naming::sanitize(&item.name))
                        } else {
                            rel.clone()
                        };
                        self.drop_into_project(project_id, folder, src, &rel, &mut report);
                    }
                    if !report.project_ids.contains(project_id) {
                        report.project_ids.push(project_id.clone());
                    }
                }
                None => self.drop_as_new_project(&item, &mut report),
            }
        }
        Ok(report)
    }

    fn project_target(&self, id: &str) -> Result<(String, String), LibraryError> {
        let folder: String = self
            .db
            .conn()?
            .query_row(
                "SELECT folder_name FROM projects WHERE id = ?1 AND deleted_at IS NULL",
                [id],
                |r| r.get(0),
            )
            .map_err(|_| LibraryError::ProjectNotFound(id.into()))?;
        let dir = self.safe_project_dir(&folder)?;
        fs::create_dir_all(&dir).map_err(io_err(&dir))?;
        Ok((id.to_string(), folder))
    }

    /// Kopiert `src` über den Object-Store nach `dest` (geprüft, atomar) und
    /// kündigt das dem Watcher an.
    fn copy_in(&self, src: &Path, dest: &Path) -> Result<(), LibraryError> {
        let blob = self.store.store_file(src).map_err(io_err(src))?;
        if let Some(dir) = dest.parent() {
            fs::create_dir_all(dir).map_err(io_err(dir))?;
        }
        self.suppress.register(dest, Some(&blob.hash));
        let staged = self
            .store
            .stage_copy(&blob.hash, dest)
            .map_err(io_err(dest))?;
        staged.commit().map_err(io_err(dest))?;
        Ok(())
    }

    fn drop_as_new_project(&self, item: &DropItem, report: &mut DropReport) {
        let result = (|| -> Result<DroppedProject, LibraryError> {
            let today = chrono::Local::now().date_naive();
            let now = vcs::now_iso();
            let taken = self.taken_folder_names()?;
            let folder = naming::project_folder_name(&item.name, today, |n| {
                taken.contains(&n.to_lowercase())
            });
            let dir = self.safe_project_dir(&folder)?;
            fs::create_dir(&dir).map_err(io_err(&dir))?;
            let project_id = {
                let conn = self.db.conn()?;
                let id = queries::insert_project(&conn, &item.name, &folder, &now)?;
                queries::refresh_search_index(&conn, &id)?;
                id
            };
            for (src, rel) in &item.files {
                let dest = rel_path(self.root(), &folder, rel);
                let added = self.copy_in(src, &dest).and_then(|()| {
                    self.add_file_to_project(
                        &project_id,
                        &folder,
                        rel,
                        VersionSource::Import,
                        MSG_DROPPED,
                    )
                });
                match added {
                    Ok(_) => report.files_added += 1,
                    Err(e) => report.errors.push(DropIssue {
                        name: display_name(src),
                        message: e.to_string(),
                    }),
                }
            }
            Ok(DroppedProject {
                project_id,
                name: item.name.clone(),
            })
        })();
        match result {
            Ok(p) => {
                report.project_ids.push(p.project_id.clone());
                report.new_projects.push(p);
            }
            Err(e) => report.errors.push(DropIssue {
                name: item.name.clone(),
                message: e.to_string(),
            }),
        }
    }

    fn drop_into_project(
        &self,
        project_id: &str,
        folder: &str,
        src: &Path,
        rel: &str,
        report: &mut DropReport,
    ) {
        let result = (|| -> Result<(), LibraryError> {
            let existing: Option<String> = self
                .db
                .conn()?
                .query_row(
                    "SELECT id FROM files WHERE project_id = ?1 AND lower(file_name) = lower(?2)",
                    [project_id, rel],
                    |r| r.get(0),
                )
                .ok();
            match existing {
                Some(file_id) => {
                    // Über eine Kopie in tmp/, die dann die Arbeitskopie ersetzt.
                    let tmp = self
                        .layout
                        .tmp_dir()
                        .join("drop")
                        .join(uuid::Uuid::new_v4().to_string())
                        .join(display_name(src));
                    self.copy_in(src, &tmp)?;
                    let outcome = self.adopt_loose_into_file(
                        &tmp,
                        &file_id,
                        VersionSource::Manual,
                        MSG_DROPPED_UPDATE,
                    );
                    if let Some(dir) = tmp.parent() {
                        let _ = fs::remove_dir_all(dir);
                    }
                    if outcome?.is_created() {
                        report.new_versions += 1;
                    } else {
                        report.unchanged += 1;
                    }
                }
                None => {
                    FileKind::from_path(Path::new(rel))
                        .ok_or_else(|| LibraryError::UnsupportedFile(src.to_path_buf()))?;
                    let dest = rel_path(self.root(), folder, rel);
                    if dest.exists() {
                        return Err(LibraryError::TargetExists(dest));
                    }
                    self.copy_in(src, &dest)?;
                    self.add_file_to_project(
                        project_id,
                        folder,
                        rel,
                        VersionSource::Import,
                        MSG_DROPPED,
                    )?;
                    report.files_added += 1;
                }
            }
            Ok(())
        })();
        if let Err(e) = result {
            report.errors.push(DropIssue {
                name: display_name(src),
                message: e.to_string(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vcs::history::list_versions;

    struct Env {
        _dir: tempfile::TempDir,
        outside: PathBuf,
        lib: LibraryService,
    }

    fn env() -> Env {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("lib");
        let outside = dir.path().join("Downloads");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&outside).unwrap();
        let lib = LibraryService::open(&root).unwrap();
        Env {
            _dir: dir,
            outside,
            lib,
        }
    }

    fn write(p: &Path, content: &[u8]) -> PathBuf {
        if let Some(d) = p.parent() {
            fs::create_dir_all(d).unwrap();
        }
        fs::write(p, content).unwrap();
        p.to_path_buf()
    }

    #[test]
    fn dropped_files_become_projects_and_originals_stay() {
        let e = env();
        let a = write(&e.outside.join("Benchy.3mf"), b"benchy");
        let b = write(&e.outside.join("Halter.stl"), b"halter");
        let txt = write(&e.outside.join("readme.txt"), b"x");

        let r = e
            .lib
            .import_dropped(&[a.clone(), b.clone(), txt], None)
            .unwrap();
        assert_eq!(r.new_projects.len(), 2);
        assert_eq!(r.files_added, 2);
        assert_eq!(r.skipped.len(), 1);
        assert!(r.errors.is_empty(), "{:?}", r.errors);
        assert!(a.is_file() && b.is_file(), "Originale bleiben liegen");

        let today = chrono::Local::now().date_naive().format("%Y-%m-%d");
        let wc = e
            .lib
            .root()
            .join(format!("Benchy_{today}"))
            .join("Benchy.3mf");
        assert_eq!(fs::read(wc).unwrap(), b"benchy");
        assert_eq!(e.lib.project_count().unwrap(), 2);
    }

    #[test]
    fn dropped_folder_becomes_one_project_with_subpaths() {
        let e = env();
        let d = e.outside.join("Drohne");
        write(&d.join("Rahmen.stl"), b"r");
        write(&d.join("Teile/Arm.step"), b"a");
        write(&d.join(".versteckt/x.stl"), b"h");
        write(&d.join("Notiz.txt"), b"n");

        let r = e.lib.import_dropped(&[d], None).unwrap();
        assert_eq!(r.new_projects.len(), 1);
        assert_eq!(r.new_projects[0].name, "Drohne");
        assert_eq!(r.files_added, 2);
        let detail = e.lib.get_project(&r.new_projects[0].project_id).unwrap();
        let mut names: Vec<_> = detail.files.iter().map(|f| f.file_name.clone()).collect();
        names.sort();
        assert_eq!(names, ["Rahmen.stl", "Teile/Arm.step"]);
    }

    #[test]
    fn drop_onto_project_adds_files_and_versions() {
        let e = env();
        let first = write(&e.outside.join("Benchy.3mf"), b"v1");
        let r = e.lib.import_dropped(&[first], None).unwrap();
        let pid = r.new_projects[0].project_id.clone();

        // gleicher Name → neue Version; neuer Name → neue Datei; gleicher Inhalt → nichts
        let v2 = write(&e.outside.join("neu/Benchy.3mf"), b"v2");
        let extra = write(&e.outside.join("Rumpf.stl"), b"rumpf");
        let r = e
            .lib
            .import_dropped(&[v2.clone(), extra], Some(&pid))
            .unwrap();
        assert!(r.errors.is_empty(), "{:?}", r.errors);
        assert_eq!((r.new_versions, r.files_added), (1, 1));
        assert!(r.new_projects.is_empty());
        assert!(v2.is_file());

        let detail = e.lib.get_project(&pid).unwrap();
        assert_eq!(detail.files.len(), 2);
        let benchy = detail
            .files
            .iter()
            .find(|f| f.file_name == "Benchy.3mf")
            .unwrap();
        let versions = list_versions(&e.lib.db().conn().unwrap(), &benchy.id).unwrap();
        assert_eq!(versions.len(), 2);
        let (wc, _) = e.lib.file_target(&benchy.id).unwrap();
        assert_eq!(fs::read(wc).unwrap(), b"v2");

        let r = e.lib.import_dropped(&[v2], Some(&pid)).unwrap();
        assert_eq!((r.new_versions, r.unchanged), (0, 1));
        // tmp/drop wird aufgeräumt
        let drop_tmp = e.lib.layout().tmp_dir().join("drop");
        assert!(!drop_tmp.exists() || fs::read_dir(drop_tmp).unwrap().count() == 0);
    }

    #[test]
    fn files_inside_library_are_skipped() {
        let e = env();
        let inside = write(&e.lib.root().join("lose.stl"), b"x");
        let r = e.lib.import_dropped(&[inside], None).unwrap();
        assert_eq!(r.skipped.len(), 1);
        assert_eq!(e.lib.project_count().unwrap(), 0);
    }

    #[test]
    fn name_conflicts_get_suffix() {
        let e = env();
        let a = write(&e.outside.join("a/Teil.stl"), b"1");
        let b = write(&e.outside.join("b/Teil.stl"), b"2");
        let r = e.lib.import_dropped(&[a, b], None).unwrap();
        assert_eq!(r.new_projects.len(), 2);
        let today = chrono::Local::now().date_naive().format("%Y-%m-%d");
        assert!(e.lib.root().join(format!("Teil_{today}_2")).is_dir());
    }

    #[test]
    fn unknown_target_project_is_an_error() {
        let e = env();
        let a = write(&e.outside.join("x.stl"), b"1");
        assert!(matches!(
            e.lib.import_dropped(&[a], Some("nope")),
            Err(LibraryError::ProjectNotFound(_))
        ));
    }
}
