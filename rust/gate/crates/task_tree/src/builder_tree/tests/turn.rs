// The registry's turn is waited for while its holder lives. A command that took it from a live holder would write over that
// holder's reading, and a holder that read the registry before a release would write the released tree back as held. So a release
// behind a long turn, and two releases at once, are each kept.
//
// The holder is described (`told::Told::held_lock`), so a wait is asked for and ended with no second thread and no clock; two releases
// at once, and a turn given back, take the real `flock`.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use l7r_base::builder_pool::{self, Tree};

use super::{common_of, coordinator_entry, env, words};
use crate::builder_tree::turn::lock_by;
use crate::builder_tree::{lock, run, Env};
use crate::told::{layout_world, Told};

// A held entry for `tree`, by 9001's `task`, its directory gone (a release then reads no tree, parks nothing).
fn held(tree: &Path, task: &str) -> Tree {
    Tree {
        tree: tree.to_path_buf(),
        feature: "9001".to_owned(),
        tasks: vec![task.to_owned()],
        since: String::new(),
    }
}

// A release of 9001's `task`: with no `lock_tries` its first ask of a held lock is not waited for, and the wait after it goes on until
// the holder's end.
fn release(dir: &Path, root: &Path, task: &str) -> i32 {
    let e = Env {
        lock_tries: 0,
        ..env(dir)
    };
    run(&words(&["release", task, "9001"]), root, &e).code
}

// [`release`] on another thread, as another command would run it.
fn release_beside(told: &Told, root: &Path, task: &'static str) -> std::thread::JoinHandle<i32> {
    let share = told.sharing();
    let (dir, root) = (told.path().to_path_buf(), root.to_path_buf());
    std::thread::spawn(move || {
        share();
        release(&dir, &root, task)
    })
}

fn holders(common: &Path) -> Vec<Vec<String>> {
    builder_pool::read(common)
        .into_iter()
        .map(|t| t.tasks)
        .collect()
}

// Whether a holder's last act has run, and that act: `last`, then the mark.
fn ending(last: impl FnOnce() + Send + 'static) -> (Arc<AtomicBool>, impl FnOnce() + Send) {
    let ended = Arc::new(AtomicBool::new(false));
    let mark = Arc::clone(&ended);
    (ended, move || {
        last();
        mark.store(true, Ordering::Relaxed);
    })
}

#[test]
fn a_release_behind_a_long_turn_waits_for_it_and_is_kept() {
    let (dir, root) = layout_world("pool-turn-long");
    let common = common_of(&root);
    let all = [coordinator_entry(&root), held(&dir.join("b1"), "T01")];
    builder_pool::write(&common, &all).unwrap();
    // a take's turn: the registry read, git calls on each free tree, then that reading written back as the turn ends. The release takes
    // its briefing lock, finds the turn held, says that it waits, finds it held again, and waits until it ends
    let at = common.clone();
    let (ended, last) = ending(move || {
        assert_eq!(holders(&at), [["T01"]]);
        builder_pool::write(&at, &all).unwrap();
    });
    dir.held_lock(1, 2, last);
    assert_eq!(release(&dir, &root, "T01"), 0);
    assert!(ended.load(Ordering::Relaxed));
    assert_eq!(holders(&common), [Vec::<String>::new()]);
}

// A release takes the briefing lock that the runner's resume of the task holds, so that a tree is never freed under a brief.
#[test]
fn a_release_waits_for_the_task_s_briefing_and_is_refused_where_it_does_not_end() {
    use crate::run_held::{briefing, briefing_path};
    let (dir, root) = layout_world("pool-release-briefing");
    let common = common_of(&root);
    let all = [coordinator_entry(&root), held(&dir.join("b1"), "T01")];
    builder_pool::write(&common, &all).unwrap();
    // the runner's brief outlasting the wait: nothing freed, its holder named, whichever release asks
    let lock = briefing(&common, "9001 T01", 4343);
    let unwaited = Env {
        lock_tries: 0,
        ..env(&dir)
    };
    for args in [["release", "T01", "9001"], ["landed", "9001", "T01"]] {
        dir.held_lock(0, 2, || {});
        let r = run(&words(&args), &root, &unwaited);
        assert!(
            r.stderr.contains(
                "9001 T01's briefing lock is taken by the lane's runner's brief of it (pid 4343)"
            ),
            "{args:?}: {} {}",
            r.stdout,
            r.stderr
        );
        assert_eq!(holders(&common), [["T01"]]);
    }
    // one that ends inside the wait: freed after it, not before
    let at = common.clone();
    let (ended, last) = ending(move || assert_eq!(holders(&at), [["T01"]]));
    dir.held_lock(0, 2, last);
    let waited = run(&words(&["release", "T01", "9001"]), &root, &env(&dir));
    assert_eq!(waited.code, 0, "{}", waited.stderr);
    assert!(ended.load(Ordering::Relaxed));
    assert_eq!(holders(&common), [Vec::<String>::new()]);
    drop(lock);
    // a release the holder itself runs passes, its own lock asked once
    builder_pool::write(&common, &all).unwrap();
    let own = briefing(&common, "9001 T01", std::process::id());
    dir.held_lock(0, 1, || {});
    assert_eq!(release(&dir, &root, "T01"), 0);
    drop(own);
    // a release that takes the lock names itself in it
    builder_pool::write(&common, &all).unwrap();
    assert_eq!(release(&dir, &root, "T01"), 0);
    let stamp = std::fs::read_to_string(briefing_path(&common, "9001", "T01")).unwrap();
    assert_eq!(
        stamp,
        format!("{} a release of its tree", std::process::id())
    );
}

#[test]
fn two_releases_at_once_are_both_kept() {
    let (dir, root) = layout_world("pool-turn-two");
    dir.real_locks();
    let common = common_of(&root);
    let all = [
        coordinator_entry(&root),
        held(&dir.join("b1"), "T01"),
        held(&dir.join("b2"), "T02"),
    ];
    builder_pool::write(&common, &all).unwrap();
    // both started behind one turn, the kernel's own, which ends under them
    let turn = lock(&common, 1);
    let first = release_beside(&dir, &root, "T01");
    let second = release_beside(&dir, &root, "T02");
    drop(turn);
    assert_eq!((first.join().unwrap(), second.join().unwrap()), (0, 0));
    assert_eq!(holders(&common), [Vec::<String>::new(), Vec::new()]);
}

#[test]
fn a_turn_asked_inside_one_is_the_outer_s_and_an_unopened_file_holds_none() {
    let (dir, root) = layout_world("pool-turn-nested");
    dir.real_locks();
    let common = common_of(&root);
    let outer = lock(&common, 1);
    // the same thread asks again (a step that takes its own turn, called inside another's): no wait on itself
    let inner = lock(&common, 1);
    assert!(outer.0.is_some() && inner.0.is_none());
    drop(inner);
    drop(outer);
    // given back: another thread has it at once
    let common_again = common.clone();
    let taken = std::thread::spawn(move || lock(&common_again, 1).0.is_some());
    assert!(taken.join().unwrap());
    // a common directory that is a file: no lock file can be opened, so none is held (and the registry's write says why)
    let file = dir.join("not-a-dir");
    std::fs::write(&file, "").unwrap();
    assert!(lock(&file, 1).0.is_none());
}

#[test]
fn a_first_wait_with_no_flock_started_waits_on_for_a_turn_still_held() {
    let (dir, root) = layout_world("pool-turn-unstarted");
    let common = common_of(&root);
    // the first wait ends with the file open but no `flock` child started by its deadline, as in a load spike; the next asks, finds
    // the turn held, and has it only once its holder ends: no unguarded write
    let (ended, last) = ending(|| {});
    dir.held_lock(0, 1, last);
    let first = std::cell::Cell::new(true);
    let got = lock_by(&common, 1, |path, timeout| {
        if first.replace(false) {
            return Err(std::io::Error::other("no flock child started"));
        }
        l7r_base::tool::flock_within(path, timeout)
    });
    assert!(got.0.is_some() && ended.load(Ordering::Relaxed));
}
