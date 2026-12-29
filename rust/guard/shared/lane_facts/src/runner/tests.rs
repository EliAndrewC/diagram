// A runner lives while its lock is held, and only then.

use super::{holder_at, holds, lock_held, runner_lives, RUNNER_LOCK};
use karo_os::tempdir::TempDir;
use karo_os::tool::flock;
use karo_text::names::lane_dir;

// What it would catch: a lock file left by a runner that ended read as a runner alive, or the asking leaving the lock held.
#[test]
fn a_runner_lives_while_its_lock_is_held() {
    let t = TempDir::new("runner-lock");
    assert!(!runner_lives(t.path()), "no lock file");
    let file = lane_dir(t.path()).join(RUNNER_LOCK);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let lock = std::fs::File::create(&file).unwrap();
    assert!(!runner_lives(t.path()), "a file no one holds");
    assert!(flock(&lock, "-x"));
    assert!(runner_lives(t.path()) && !lock_held(t.path(), "other.lock"));
    assert!(flock(&lock, "-u"));
    assert!(!runner_lives(t.path()));
}

// What it would catch: the last runner's pid, still in the file while a new runner holds the lock, read as the live one's.
#[test]
fn the_holder_is_the_pid_the_file_names_only_where_that_process_holds_the_lock() {
    let t = TempDir::new("runner-holder");
    let file = t.path().join(RUNNER_LOCK);
    let me = std::process::id();
    assert!(holder_at(&file).is_none() && !holds(me, &file), "no file");
    let lock = std::fs::File::create(&file).unwrap();
    std::fs::write(&file, format!("{me}\n")).unwrap();
    assert_eq!(holder_at(&file), None, "a file no one holds");
    assert!(flock(&lock, "-x"));
    assert_eq!(holder_at(&file), Some(me));
    for other in [
        std::os::unix::process::parent_id().to_string(),
        "nobody".to_owned(),
    ] {
        std::fs::write(&file, other).unwrap();
        assert_eq!(holder_at(&file), None);
    }
    assert!(flock(&lock, "-u"));
}
