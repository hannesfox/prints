//! Fälle A–D (CLAUDE.md 8.4–8.7) mit temporären Bibliotheken.

use std::fs;
use std::sync::mpsc;
use std::time::Instant;

use super::*;
use crate::vcs::history::list_versions;

fn fast_cfg() -> WatchConfig {
    WatchConfig {
        debounce: Duration::from_millis(200),
        stability: StabilityConfig {
            interval: Duration::from_millis(30),
            timeout: Duration::from_secs(3),
        },
        retry_delays: vec![Duration::from_millis(10)],
        poll_interval: Duration::from_millis(200),
    }
}

struct Env {
    dir: tempfile::TempDir,
    lib: Arc<LibraryService>,
    p: Processor,
}

fn env() -> Env {
    let dir = tempfile::tempdir().unwrap();
    let lib = Arc::new(LibraryService::open(dir.path()).unwrap());
    let p = Processor::new(lib.clone(), fast_cfg());
    Env { dir, lib, p }
}

impl Env {
    fn path(&self, rel: &str) -> PathBuf {
        self.dir.path().join(rel)
    }
    fn write(&self, rel: &str, content: &[u8]) -> PathBuf {
        let p = self.path(rel);
        if let Some(d) = p.parent() {
            fs::create_dir_all(d).unwrap();
        }
        fs::write(&p, content).unwrap();
        p
    }
    fn today_folder(&self, stem: &str) -> String {
        format!("{stem}_{}", Local::now().date_naive().format("%Y-%m-%d"))
    }
    fn file_id(&self, name: &str) -> String {
        self.lib
            .db()
            .conn()
            .unwrap()
            .query_row("SELECT id FROM files WHERE file_name = ?1", [name], |r| {
                r.get(0)
            })
            .unwrap()
    }
    fn versions(&self, name: &str) -> Vec<crate::vcs::VersionInfo> {
        let id = self.file_id(name);
        list_versions(&self.lib.db().conn().unwrap(), &id).unwrap()
    }
    fn project_count(&self) -> u64 {
        self.lib.project_count().unwrap()
    }
}

#[test]
fn case_a_new_loose_file_becomes_project() {
    let e = env();
    let src = e.write("Benchy.stl", b"v1");
    let out = e.p.process(vec![src.clone()]);
    assert!(
        matches!(&out[..], [WatchOutcome::NewProject { name, .. }] if name == "Benchy"),
        "{out:?}"
    );
    assert!(!src.exists());
    let folder = e.today_folder("Benchy");
    assert_eq!(
        fs::read(e.path(&format!("{folder}/Benchy.stl"))).unwrap(),
        b"v1"
    );
}

#[test]
fn case_a_saving_again_creates_version_not_duplicate() {
    let e = env();
    e.p.process(vec![e.write("Benchy.stl", b"v1")]);
    // Slicer speichert erneut in den Hauptordner.
    let out = e.p.process(vec![e.write("Benchy.stl", b"v2")]);
    assert!(
        matches!(&out[..], [WatchOutcome::NewVersion { number: 2, file_name, .. }] if file_name == "Benchy.stl"),
        "{out:?}"
    );
    assert_eq!(e.project_count(), 1);
    let folder = e.today_folder("Benchy");
    assert_eq!(
        fs::read(e.path(&format!("{folder}/Benchy.stl"))).unwrap(),
        b"v2"
    );
    assert!(!e.path("Benchy.stl").exists());
}

#[test]
fn case_a_multiple_matches_use_most_recently_updated_project() {
    let e = env();
    e.write("Alt/Teil.stl", b"alt");
    e.write("Neu/Teil.stl", b"neu");
    e.p.process(vec![e.path("Alt")]);
    std::thread::sleep(Duration::from_millis(5));
    e.p.process(vec![e.path("Neu")]);
    let out = e.p.process(vec![e.write("Teil.stl", b"v2")]);
    assert!(
        matches!(&out[..], [WatchOutcome::NewVersion { .. }]),
        "{out:?}"
    );
    assert_eq!(fs::read(e.path("Neu/Teil.stl")).unwrap(), b"v2");
    assert_eq!(fs::read(e.path("Alt/Teil.stl")).unwrap(), b"alt");
}

#[test]
fn case_b_change_in_project_folder_creates_version() {
    let e = env();
    e.p.process(vec![e.write("Benchy.stl", b"v1")]);
    let folder = e.today_folder("Benchy");
    let wc = e.write(&format!("{folder}/Benchy.stl"), b"v2");
    let out = e.p.process(vec![wc.clone()]);
    assert!(
        matches!(&out[..], [WatchOutcome::NewVersion { number: 2, .. }]),
        "{out:?}"
    );
    // Erneutes Event ohne Inhaltsänderung → nichts.
    assert!(e.p.process(vec![wc]).is_empty());
}

#[test]
fn case_c_new_file_in_project_folder() {
    let e = env();
    e.p.process(vec![e.write("Benchy.stl", b"v1")]);
    let folder = e.today_folder("Benchy");
    let out =
        e.p.process(vec![e.write(&format!("{folder}/Rumpf.stl"), b"rumpf")]);
    assert!(
        matches!(&out[..], [WatchOutcome::NewFile { file_name, .. }] if file_name == "Rumpf.stl"),
        "{out:?}"
    );
    assert_eq!(e.project_count(), 1);
}

#[test]
fn case_d_deleted_working_copy_keeps_history() {
    let e = env();
    e.p.process(vec![e.write("Benchy.stl", b"v1")]);
    let folder = e.today_folder("Benchy");
    let wc = e.path(&format!("{folder}/Benchy.stl"));
    fs::remove_file(&wc).unwrap();
    let out = e.p.process(vec![wc]);
    assert!(
        matches!(&out[..], [WatchOutcome::Changed { .. }]),
        "{out:?}"
    );
    let versions = e.versions("Benchy.stl");
    assert_eq!(versions.len(), 1);
}

#[test]
fn case_d_renamed_project_folder_is_reassigned() {
    let e = env();
    e.p.process(vec![e.write("Benchy.stl", b"v1")]);
    let folder = e.today_folder("Benchy");
    fs::rename(e.path(&folder), e.path("Mein Benchy")).unwrap();
    let out = e.p.process(vec![e.path(&folder), e.path("Mein Benchy")]);
    assert!(
        out.iter().any(|o| matches!(o, WatchOutcome::ProjectMoved { folder_name, .. } if folder_name == "Mein Benchy")),
        "{out:?}"
    );
    assert_eq!(e.project_count(), 1);
    // Danach normal weiter versioniert.
    let out = e.p.process(vec![e.write("Mein Benchy/Benchy.stl", b"v2")]);
    assert!(
        matches!(&out[..], [WatchOutcome::NewVersion { number: 2, .. }]),
        "{out:?}"
    );
}

#[test]
fn case_d_new_subfolder_from_outside_is_imported() {
    let e = env();
    e.write("Drohne/Rahmen.stl", b"r");
    e.write("Drohne/Teile/Arm.stl", b"a");
    e.write("Drohne/foto.jpg", b"x");
    let out = e.p.process(vec![e.path("Drohne")]);
    let new_projects = out
        .iter()
        .filter(|o| matches!(o, WatchOutcome::NewProject { .. }))
        .count();
    assert_eq!(new_projects, 1, "{out:?}");
    assert!(e.path("Drohne/Teile/Arm.stl").exists());
    let n: i64 = e
        .lib
        .db()
        .conn()
        .unwrap()
        .query_row("SELECT COUNT(*) FROM files", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 2);
}

#[test]
fn ignores_internal_hidden_temp_and_unsupported_files() {
    let e = env();
    let paths = vec![
        e.write(".printvault/tmp/x.stl", b"x"),
        e.write(".Benchy.stl", b"x"),
        e.write("Benchy.stl.tmp", b"x"),
        e.write("~lock.stl", b"x"),
        e.write("notiz.txt", b"x"),
    ];
    assert!(e.p.process(paths).is_empty());
    assert_eq!(e.project_count(), 0);
}

#[test]
fn own_writes_do_not_loop() {
    let e = env();
    let src = e.write("Benchy.stl", b"v1");
    e.p.process(vec![src.clone()]);
    let folder = e.today_folder("Benchy");
    // Die Events, die unser eigenes Verschieben auslöst:
    let echo = vec![
        src,
        e.path(&folder),
        e.path(&format!("{folder}/Benchy.stl")),
    ];
    assert!(e.p.process(echo).is_empty());
    // Wiederherstellen schreibt die Arbeitskopie → ebenfalls kein Echo.
    let wc = e.write(&format!("{folder}/Benchy.stl"), b"v2");
    e.p.process(vec![wc.clone()]);
    let v1 = e.versions("Benchy.stl")[1].clone();
    e.lib.restore_version(&v1.id).unwrap();
    assert!(e.p.process(vec![wc]).is_empty());
    assert_eq!(e.versions("Benchy.stl").len(), 3);
}

#[test]
fn half_written_3mf_is_not_imported() {
    let e = env();
    let p = e.write("Benchy.3mf", b"PK\x03\x04halb");
    let mut cfg = fast_cfg();
    cfg.stability.timeout = Duration::from_millis(200);
    let out = Processor::new(e.lib.clone(), cfg).process(vec![p.clone()]);
    assert!(matches!(&out[..], [WatchOutcome::Failed { .. }]), "{out:?}");
    assert!(p.exists());
    assert_eq!(e.project_count(), 0);
}

/// Echter Watcher: Datei speichern → Projekt entsteht; erneut speichern → neue Version.
#[test]
fn live_watcher_end_to_end() {
    let e = env();
    let (tx, rx) = mpsc::channel();
    let handle = start(e.lib.clone(), fast_cfg(), move |s| {
        let _ = tx.send(s);
    })
    .unwrap();

    let wait_for = |pred: &dyn Fn(&WatchOutcome) -> bool| {
        let deadline = Instant::now() + Duration::from_secs(20);
        while Instant::now() < deadline {
            if let Ok(WatchSignal::Batch(b)) = rx.recv_timeout(Duration::from_millis(200)) {
                if b.iter().any(pred) {
                    return true;
                }
            }
        }
        false
    };

    // Watcher kurz anlaufen lassen (FSEvents liefert sonst evtl. nichts).
    std::thread::sleep(Duration::from_millis(300));
    e.write("Benchy.stl", b"solid v1");
    assert!(
        wait_for(&|o| matches!(o, WatchOutcome::NewProject { .. })),
        "kein neues Projekt"
    );

    e.write("Benchy.stl", b"solid v2");
    assert!(
        wait_for(&|o| matches!(o, WatchOutcome::NewVersion { number: 2, .. })),
        "keine neue Version"
    );
    assert_eq!(e.project_count(), 1);
    drop(handle);
}

#[test]
fn own_rename_is_not_a_new_project_or_version() {
    let e = env();
    let src = e.write("Benchy.stl", b"v1");
    e.p.process(vec![src]);
    let id: String = e
        .lib
        .db()
        .conn()
        .unwrap()
        .query_row("SELECT id FROM projects", [], |r| r.get(0))
        .unwrap();
    let old = e.path(&e.today_folder("Benchy"));
    let folder = e.lib.rename_project(&id, "Boot").unwrap();
    // Events, die ein echter Watcher melden würde: alter und neuer Ordner + Datei.
    let new = e.path(&folder);
    let out = e.p.process(vec![
        old.clone(),
        old.join("Benchy.stl"),
        new.clone(),
        new.join("Benchy.stl"),
    ]);
    assert!(
        out.iter()
            .all(|o| matches!(o, WatchOutcome::Changed { .. })),
        "{out:?}"
    );
    assert_eq!(e.project_count(), 1);
    assert_eq!(e.versions("Benchy.stl").len(), 1);
}

#[test]
fn ignored_folder_is_not_adopted() {
    let e = env();
    let src = e.write("Benchy.stl", b"v1");
    e.p.process(vec![src]);
    let id: String = e
        .lib
        .db()
        .conn()
        .unwrap()
        .query_row("SELECT id FROM projects", [], |r| r.get(0))
        .unwrap();
    e.lib
        .delete_project(&id, crate::library::manage::DeleteMode::LibraryOnly)
        .unwrap();
    let changed = e.write(&format!("{}/Benchy.stl", e.today_folder("Benchy")), b"v2");
    let out = e.p.process(vec![changed]);
    assert!(out.is_empty(), "{out:?}");
    assert_eq!(e.project_count(), 0);
}
