// A runner lives while its lock is held, and only then.

use super::{lock_held, runner_lives, RUNNER_LOCK};
use l7r_base::names::lane_dir;
use l7r_base::tempdir::TempDir;
use l7r_base::tool::flock;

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
