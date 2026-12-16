#[path = "support/crash.rs"]
mod crash_support;
use foldersync_engine::*;
use std::fs;
#[test]
fn crash_child_process() {
    let Ok(root) = std::env::var("FOLDERSYNC_CRASH_FIXTURE") else {
        return;
    };
    let root = std::path::PathBuf::from(root);
    assert!(
        root.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("FolderSync-crash-")
    );
    let mut e = Engine::open(&root.join("state")).unwrap();
    let t = e.tasks().unwrap().remove(0);
    let p = e.preview(&t.id).unwrap();
    crash_support::interrupt_during_write(&root, &t.b, 1);
    e.apply(&p.id, true).unwrap();
}
#[test]
fn termination_midcopy_preserves_original_and_recovers_staging() {
    let d = tempfile::Builder::new()
        .prefix("FolderSync-crash-")
        .tempdir()
        .unwrap();
    let a = d.path().join("A");
    let b = d.path().join("B");
    fs::create_dir(&a).unwrap();
    fs::create_dir(&b).unwrap();
    let mut e = Engine::open(&d.path().join("state")).unwrap();
    let mut t = Task {
        a,
        b,
        ..Task::default()
    };
    e.save_task(&t).unwrap();
    fs::write(t.a.join("f"), "original").unwrap();
    let p = e.preview(&t.id).unwrap();
    e.apply(&p.id, true).unwrap();
    t.bandwidth_kib = 256;
    e.save_task(&t).unwrap();
    fs::write(t.a.join("f"), vec![42; 1024 * 1024]).unwrap();
    drop(e);
    crash_support::crash_writer(
        d.path(),
        "crash_child_process",
        "FOLDERSYNC_CRASH_FIXTURE",
        1,
    );
    assert_eq!(fs::read(t.b.join("f")).unwrap(), b"original");
    assert_eq!(fs::read(t.a.join("f")).unwrap(), vec![42; 1024 * 1024]);
    let mut e = Engine::open(&d.path().join("state")).unwrap();
    assert!(
        e.history(&t.id)
            .unwrap()
            .iter()
            .any(|p| p.status == "Interrupted")
    );
    assert!(
        !fs::read_dir(&t.b).unwrap().any(|e| e
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".foldersync-stage-")),
        "Owned staging files must be recovered"
    );
    let p = e.preview(&t.id).unwrap();
    e.apply(&p.id, true).unwrap();
    assert_eq!(
        fs::read(t.a.join("f")).unwrap(),
        fs::read(t.b.join("f")).unwrap()
    );
    drop(e);
    crash_support::assert_clean(d.path());
    d.close().unwrap();
}

#[test]
fn reconnect_reaps_only_registered_stages_on_the_original_volume() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    let task = Task {
        a: dir.path().join("A"),
        b: dir.path().join("B"),
        ..Task::default()
    };
    fs::create_dir(&task.a).unwrap();
    fs::create_dir(&task.b).unwrap();
    let mut engine = Engine::open(&state).unwrap();
    engine.save_task(&task).unwrap();
    drop(engine);
    let db = rusqlite::Connection::open(state.join("foldersync.sqlite3")).unwrap();
    let owned = task
        .b
        .join(format!(".foldersync-stage-{}", uuid::Uuid::new_v4()));
    let other = task.b.join(".foldersync-stage-foreign");
    fs::write(&owned, "partial").unwrap();
    fs::write(&other, "keep").unwrap();
    db.execute(
        "INSERT INTO staging VALUES(?,?)",
        rusqlite::params![owned.to_string_lossy(), task.id],
    )
    .unwrap();
    drop(db);
    let offline = dir.path().join("offline");
    fs::rename(&task.b, &offline).unwrap();
    fs::create_dir(&task.b).unwrap();
    fs::write(&owned, "unrelated").unwrap();
    let mut engine = Engine::open(&state).unwrap();
    assert!(engine.preview(&task.id).is_err());
    assert_eq!(fs::read(&owned).unwrap(), b"unrelated");
    fs::rename(&task.b, dir.path().join("different")).unwrap();
    fs::rename(&offline, &task.b).unwrap();
    engine.preview(&task.id).unwrap();
    assert!(!owned.exists());
    assert_eq!(fs::read(other).unwrap(), b"keep");
}

#[test]
fn restart_reconciles_version_creation_and_retirement() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    let task = Task {
        a: dir.path().join("A"),
        b: dir.path().join("B"),
        ..Task::default()
    };
    fs::create_dir(&task.a).unwrap();
    fs::create_dir(&task.b).unwrap();
    let mut engine = Engine::open(&state).unwrap();
    engine.save_task(&task).unwrap();
    for data in ["original", "replacement"] {
        fs::write(task.a.join("f"), data).unwrap();
        let p = engine.preview(&task.id).unwrap();
        engine.apply(&p.id, false).unwrap();
    }
    let v = engine.versions(&task.id).unwrap().remove(0);
    drop(engine);
    // Model crashes immediately after publication, before expiry and after unlink.
    for phase in 0..3 {
        let db = rusqlite::Connection::open(state.join("foldersync.sqlite3")).unwrap();
        db.execute(
            "INSERT INTO version_intents SELECT id,json FROM versions",
            [],
        )
        .unwrap();
        if phase == 0 {
            db.execute("DELETE FROM versions", []).unwrap();
        }
        if phase == 2 {
            fs::remove_file(&v.stored).unwrap();
        }
        drop(db);
        let engine = Engine::open(&state).unwrap();
        let versions = engine.versions(&task.id).unwrap();
        if phase == 2 {
            assert!(versions.is_empty());
        } else {
            assert_eq!(versions.len(), 1);
            assert_eq!(versions[0].id, v.id);
            assert_eq!(fs::read(&v.stored).unwrap(), b"original");
        }
        assert_eq!(fs::read(task.b.join("f")).unwrap(), b"replacement");
        drop(engine);
        crash_support::assert_clean(dir.path());
    }
}
