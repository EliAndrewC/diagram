// The correctness tier's start and the lock of the lane's tree. The tier is spawned through that tree's launcher, which builds a
// stale `karo-gate` before it `exec`s. So the start builds that tool itself under the tree's lock where the lock is free, and where
// another holds the tree it spawns the launcher told to build nothing. The programs the start asks are answered in the test and the
// tier's runner is this process (`runner::stand_in`); a real one is started and stopped in the module's `tests`.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use karo_gate_core::Reply;
use karo_os::tempdir::TempDir;

use super::{holder, lock_path, stand, start_by, verified};
use crate::locks::LAUNCHER;
use crate::runner::stand_in::{answer, ok, Answered, Up};

const WAIT_S: f64 = 3.0;

// A git common directory whose `git` says that both tiers' branches stand, and a launcher whose build exits with `code`. Each build
// notes in `built` whether another could then take the lane's tree.
struct World {
    _answered: Answered,
    _dir: TempDir,
    common: PathBuf,
    built: Rc<Cell<Option<bool>>>,
    up: Up,
}

fn world(tag: &str, code: i32) -> World {
    let dir = TempDir::new(tag);
    let common = dir.join("clone/.git");
    std::fs::create_dir_all(&common).unwrap();
    let built = Rc::new(Cell::new(None));
    let (seen, at) = (Rc::clone(&built), common.clone());
    let answered = answer(move |program, words| match (program, words) {
        ("git", ["rev-parse", "-q", "--verify", _]) => Some(ok("aaaa\n")),
        (p, []) if p.ends_with(LAUNCHER) => {
            let free = crate::tree_lock::take(&at, "t").unwrap().is_some();
            seen.set(Some(free));
            Some((
                code,
                String::new(),
                "error[E0425]: cannot find value\n".to_owned(),
            ))
        }
        _ => None,
    });
    let up = Up::new(lock_path(&common));
    World {
        _answered: answered,
        _dir: dir,
        common,
        built,
        up,
    }
}

impl World {
    fn start(&mut self) -> Reply {
        let up = &mut self.up;
        let mut spawn = |c: &mut std::process::Command| {
            up.spawn(c);
            Ok(())
        };
        let exe = self.common.join(LAUNCHER);
        start_by(&self.common, &exe, ("setsid", &mut spawn), 0.0)
    }
}

fn started() -> String {
    let pid = std::process::id();
    format!("lane: the correctness tier's runner started (pid {pid})\n")
}

// With the lane's tree free the start builds the stale tool itself under the tree's lock, and the spawned launcher finds it fresh,
// so no build runs outside the lock.
#[test]
fn a_start_with_the_lane_s_tree_free_builds_a_stale_tool_under_its_lock() {
    let mut w = world("check-start-built", 0);
    let done = w.start();
    assert_eq!((done.stdout, done.code), (started(), 0));
    assert_eq!(w.built.get(), Some(false));
    let (words, unbuilt) = w.up.spawned.pop().unwrap();
    assert_eq!((words[0].as_str(), unbuilt), ("setsid", false));
    // The tree's lock is let go after the build.
    assert!(crate::tree_lock::take(&w.common, "t").unwrap().is_some());
}

// A build that fails starts nothing, and its words are kept.
#[test]
fn a_build_that_fails_starts_no_tier_runner_and_its_words_are_kept() {
    let mut w = world("check-start-build-fails", 101);
    let failed = w.start();
    assert_eq!(failed.code, 1);
    assert!(w.up.spawned.is_empty());
    let kept = w.common.join("karo-lane").join(crate::built::BUILD_LOG);
    let named = format!("lane: the build's words are kept in {}\n", kept.display());
    assert!(failed.stderr.contains("could not be built (exit 101)"));
    assert!(failed.stderr.contains("error[E0425]"));
    assert!(failed.stderr.ends_with(&named), "{}", failed.stderr);
}

// While a landing by hand holds the lane's tree, the start builds nothing and spawns the launcher told to build nothing either. The
// stale tool runs, and the runner rebuilds it later under the lock. A tree with no tool built starts no runner, and the refusal
// says why.
#[test]
fn a_start_under_a_held_lane_tree_spawns_the_launcher_unbuilt() {
    let mut w = world("check-start-held", 0);
    let _held = crate::tree_lock::take(&w.common, "a hand landing of 461 T192 (pid 1)")
        .unwrap()
        .unwrap();
    let done = w.start();
    assert_eq!((done.stdout, done.code), (started(), 0));
    assert_eq!(w.built.get(), None);
    assert!(w.up.spawned.pop().unwrap().1);
    w.up.end();
    w.up.comes = false;
    let failed = w.start();
    assert_eq!(failed.code, 1);
    assert!(failed.stderr.ends_with("lane: the lane's tree was held by a hand landing of 461 T192 (pid 1), so its tool was not built before the spawn (461 T115): a tree with no tool built starts no runner - run make lane-start again once its holder lets it go\n"), "{}", failed.stderr);
}

// A tree lock that cannot be opened starts nothing, and the refusal names it.
#[test]
fn a_tree_lock_that_cannot_be_opened_starts_no_tier_runner() {
    let mut w = world("check-start-tree-lock-error", 0);
    std::fs::create_dir_all(crate::tree_lock::path(&w.common)).unwrap();
    let said = w.start();
    assert_eq!(said.code, 1);
    assert!(w.up.spawned.is_empty());
    assert!(said.stderr.contains("land-alone.lock"), "{}", said.stderr);
}

// A git that could not answer is asked again until it does. Then a branch that stands is read as standing and a "not a commit"
// (exit 1) as missing. A git that never answers within the wait is said, and never read as a branch missing.
#[test]
fn a_git_that_cannot_answer_is_asked_again_never_read_as_a_branch_missing() {
    let common = Path::new("/nowhere");
    let asked = Cell::new(0);
    let flaky = |_: &str| {
        asked.set(asked.get() + 1);
        if asked.get() < 3 {
            Err("Bad address (os error 14)".to_owned())
        } else {
            Ok(true)
        }
    };
    assert_eq!(stand(common, WAIT_S, &flaky), Ok(true));
    assert_eq!(asked.get(), 4);
    let develop_missing = |r: &str| Ok(r.contains("staging"));
    assert_eq!(stand(common, WAIT_S, &develop_missing), Ok(false));
    let never = |_: &str| Err("exit status: 128 fatal: x".to_owned());
    assert_eq!(
        stand(common, 0.05, &never),
        Err("git -C /nowhere could not say whether refs/heads/staging^{commit} stands: exit status: 128 fatal: x".to_owned())
    );
    let run = |code: i32| {
        verified(Ok(std::process::Output {
            status: std::os::unix::process::ExitStatusExt::from_raw(code << 8),
            stdout: Vec::new(),
            stderr: b"said\n".to_vec(),
        }))
    };
    assert_eq!(run(0), Ok(true));
    assert_eq!(run(1), Ok(false));
    assert_eq!(run(128), Err("exit status: 128 said".to_owned()));
    assert_eq!(
        verified(Err(std::io::Error::other("no git"))),
        Err("no git".to_owned())
    );
}

// Where git cannot say whether the branches stand, the start starts nothing and says so with exit 1, not "no branches" with exit 0.
#[test]
fn a_start_git_cannot_answer_for_starts_nothing_and_says_why() {
    let common = Path::new("/nowhere/no-clone");
    let said = super::start(common, Path::new("/x"), "setsid", 0.0);
    assert_eq!(said.code, 1);
    assert_eq!(said.stdout, "");
    assert!(
        said.stderr.starts_with(&format!("lane: git -C {} could not say whether refs/heads/staging^{{commit}} stands: exit status: 128", common.display()))
            && said.stderr.ends_with(" - the correctness tier's runner is not started; run make lane-start again\n"),
        "{}",
        said.stderr
    );
    assert!(holder(common).is_none());
}
