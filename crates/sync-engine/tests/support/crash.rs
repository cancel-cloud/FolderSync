// Crash inside the process doing the writes. A launcher PID may refer to a
// wrapper. Killing it can leave the actual writer running during recovery.
use std::{
    fs,
    path::Path,
    process::Command,
    thread,
    time::{Duration, Instant},
};

const CRASH: i32 = 86;
const TIMEOUT: i32 = 87;

pub fn interrupt_during_write(root: &Path, destination: &Path, count: usize) {
    let destination = destination.to_owned();
    fs::write(root.join("ready"), b"ready").unwrap();
    thread::spawn(move || {
        let start = Instant::now();
        loop {
            let partial = fs::read_dir(&destination)
                .unwrap()
                .filter_map(Result::ok)
                .filter(|item| {
                    item.file_name()
                        .to_string_lossy()
                        .starts_with(".foldersync-stage-")
                        // Open the file: Windows directory listings can cache a zero
                        // length until the writing handle closes.
                        && fs::File::open(item.path()).and_then(|f| f.metadata())
                            .is_ok_and(|m| m.is_file() && m.len() >= 256 * 1024 && m.len() < 1024 * 1024)
                })
                .count();
            if partial == count {
                // No Rust destructors, engine shutdown, transaction cleanup or worker joins.
                #[cfg(windows)]
                {
                    use windows_sys::Win32::System::Threading::{
                        GetCurrentProcess, TerminateProcess,
                    };
                    // SAFETY: the pseudo-handle always refers to this disposable
                    // test writer, never the launcher or a process selected by PID.
                    unsafe {
                        TerminateProcess(GetCurrentProcess(), CRASH as u32);
                    }
                    panic!(
                        "TerminateProcess returned: {}",
                        std::io::Error::last_os_error()
                    );
                }
                #[cfg(not(windows))]
                std::process::exit(CRASH);
            }
            if start.elapsed() > Duration::from_secs(30) {
                std::process::exit(TIMEOUT);
            }
            thread::sleep(Duration::from_millis(5));
        }
    });
}

pub fn crash_writer(root: &Path, test: &str, variable: &str, count: usize) {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture"])
        .env(variable, root)
        .spawn()
        .unwrap();
    let mut start = Instant::now();
    let mut ready = false;
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            assert_eq!(
                status.code(),
                Some(CRASH),
                "{test} exited without confirming partial writes: {status}"
            );
            break;
        }
        if !ready && root.join("ready").is_file() {
            ready = true;
            start = Instant::now();
        }
        if start.elapsed() > Duration::from_secs(45) {
            let killed = child.kill();
            let deadline = Instant::now() + Duration::from_secs(5);
            while Instant::now() < deadline && child.try_wait().unwrap().is_none() {
                thread::sleep(Duration::from_millis(25));
            }
            panic!(
                "{test} timed out (ready={ready}, kill={killed:?}, status={:?})",
                child.try_wait()
            );
        }
        thread::sleep(Duration::from_millis(10));
    }
    let db = rusqlite::Connection::open(root.join("state/foldersync.sqlite3")).unwrap();
    let paths = db
        .prepare("SELECT path FROM staging")
        .unwrap()
        .query_map([], |r| r.get::<_, String>(0))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    let mut partial = 0;
    for path in paths {
        let path = Path::new(&path);
        assert_eq!(path.parent(), Some(root.join("B").as_path()));
        if path.try_exists().unwrap() {
            assert!((1..1024 * 1024).contains(&fs::metadata(path).unwrap().len()));
            partial += 1;
        }
    }
    assert_eq!(partial, count);
    let applying: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM runs WHERE status='Applying'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(applying, 1);
}

pub fn assert_clean(root: &Path) {
    let db = rusqlite::Connection::open(root.join("state/foldersync.sqlite3")).unwrap();
    let pending: i64 = db
        .query_row(
            "SELECT (SELECT COUNT(*) FROM staging) + (SELECT COUNT(*) FROM displaced) + (SELECT COUNT(*) FROM version_intents)",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(pending, 0);
    for entry in walkdir::WalkDir::new(root) {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        assert!(
            !name.starts_with(".foldersync-stage-") && !name.starts_with(".foldersync-displaced-"),
            "leftover {name}"
        );
    }
}
