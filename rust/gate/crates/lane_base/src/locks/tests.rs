// The runners' lock read: free, held by a live process that wrote its pid, or held with another's pid in the file.

use l7r_shared::tool::flock;

use l7r_gate_core::ci::fixtures::scratch;

use super::*;

// The lock file at `path` made, locked by this process and naming it, as a runner writes its own pid; free once dropped.
pub fn locked(path: &Path) -> Lock {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let pid = std::process::id();
    std::fs::write(path, format!("{pid}\n")).unwrap();
    let f = std::fs::File::open(path).unwrap();
    assert!(flock(&f, "-n"));
    Lock(f)
}

// A lock this process holds, let go by `flock -u`: a copy of the descriptor in a child another test forks would keep it past a close.
pub struct Lock(std::fs::File);

impl Drop for Lock {
    fn drop(&mut self) {
        assert!(flock(&self.0, "-u"));
    }
}

#[test]
fn the_holder_is_the_pid_the_file_names_only_where_that_process_holds_the_lock() {
    let dir = scratch("lane-locks");
    let common = dir.path();
    let path = lock_path(common);
    assert!(path.ends_with("l7r-lane/lane.lock"));
    assert!(stop_path(common).ends_with("l7r-lane/stop-request"));
    // no file: free, and held by no process
    assert!(!held(common));
    assert!(!holds(std::process::id(), &path));
    let held_lock = locked(&path);
    assert!(held(common));
    assert_eq!(holder(common), Some(std::process::id()));
    // the last runner's pid still in the file (461 T62): held, by no one it names
    std::fs::write(&path, "1\n").unwrap();
    assert_eq!(holder(common), None);
    drop(held_lock);
    assert!(!held(common));
    assert_eq!(holder(common), None);
    assert_eq!(
        argv(Path::new("/b/l7r-gate"), Path::new("/c/.git")),
        ["/b/l7r-gate", "lane", "--work", "/c/.git"]
    );
}

#[test]
fn a_wait_ends_when_done_or_at_its_bound() {
    let asked = std::cell::Cell::new(0);
    let third = || {
        asked.set(asked.get() + 1);
        asked.get() == 3
    };
    assert!(within(60.0, third));
    assert!(!within(-1.0, || false));
}

#[test]
fn a_knob_is_its_number_or_its_default_and_any_other_word_is_refused() {
    let env = |k: &str| match k {
        "A" => Some(" 2.5 ".to_owned()),
        "B" => Some("soon".to_owned()),
        _ => None,
    };
    assert_eq!(knob(&env, "A", 1.0), Ok(2.5));
    assert_eq!(knob(&env, "C", 1.0), Ok(1.0));
    let refused = "lane: B=soon is no number of seconds\n".to_owned();
    assert_eq!(knob(&env, "B", 1.0), Err(refused));
}
