// THE REGISTRY'S TURN (477 T195): on 2026-12-08 the registry kept four released trees held for 1-2.7 hours, their releases on the
// pool's log, because a command waited 10 s for the lock file, then took it from a holder that was alive and wrote over that
// holder's read - a take reads the registry before a release and wrote it after. A turn is now waited for while its holder lives,
// so a release behind a long turn, and two releases at once, are each kept.

use std::path::Path;
use std::time::Duration;

use l7r_base::builder_pool::{self, Tree};

use super::{common_of, coordinator_entry, env, layout_world, words};
use crate::builder_tree::turn::lock_by;
use crate::builder_tree::{lock, run};

// A held entry for `tree`, by 9001's `task`, its directory gone (a release then reads no tree, parks nothing).
fn held(tree: &Path, task: &str) -> Tree {
    Tree {
        tree: tree.to_path_buf(),
        feature: "9001".to_owned(),
        tasks: vec![task.to_owned()],
        since: String::new(),
    }
}

// A release of 9001's `task` run beside the test's thread, as another command would be.
fn release_beside(dir: &Path, root: &Path, task: &str) -> std::thread::JoinHandle<i32> {
    let (dir, root, task) = (dir.to_path_buf(), root.to_path_buf(), task.to_owned());
    std::thread::spawn(move || run(&words(&["release", &task, "9001"]), &root, &env(&dir)).code)
}

fn holders(common: &Path) -> Vec<Vec<String>> {
    builder_pool::read(common)
        .into_iter()
        .map(|t| t.tasks)
        .collect()
}

#[test]
fn a_release_behind_a_long_turn_waits_for_it_and_is_kept() {
    let (dir, root) = layout_world("pool-turn-long");
    let common = common_of(&root);
    let all = [coordinator_entry(&root), held(&dir.join("b1"), "T01")];
    builder_pool::write(&common, &all).unwrap();
    // a take's turn: the registry read, then git calls on each free tree past the release's wait (1 tenth here, 10 s live)
    let turn = lock(&common, 1);
    let read = builder_pool::read_all(&common);
    let release = release_beside(&dir, &root, "T01");
    std::thread::sleep(Duration::from_millis(600));
    builder_pool::write(&common, &read).unwrap();
    drop(turn);
    assert_eq!(release.join().unwrap(), 0);
    assert_eq!(holders(&common), [Vec::<String>::new()]);
}

// 494 T49: a release takes the briefing lock the runner's resume of the task holds, so a tree is never freed under a brief: 496
// T21's tree was freed twelve seconds after the runner had briefed it again there (2026-12-19).
#[test]
fn a_release_waits_for_the_task_s_briefing_and_is_refused_where_it_does_not_end() {
    use crate::builder_brief::run_held::{briefing, briefing_path};
    let (dir, root) = layout_world("pool-release-briefing");
    let common = common_of(&root);
    let all = [coordinator_entry(&root), held(&dir.join("b1"), "T01")];
    builder_pool::write(&common, &all).unwrap();
    let held_still = || holders(&common) == [vec!["T01".to_owned()]];
    // the runner's brief outlasting the wait: nothing freed, its holder named, whichever release asks
    let lock = briefing(&common, "9001 T01", 4343);
    for args in [["release", "T01", "9001"], ["landed", "9001", "T01"]] {
        let r = run(&words(&args), &root, &env(&dir));
        assert!(
            r.stderr.contains(
                "9001 T01's briefing lock is taken by the lane's runner's brief of it (pid 4343)"
            ),
            "{args:?}: {} {}",
            r.stdout,
            r.stderr
        );
        assert!(held_still());
    }
    // one that ends inside it: freed after it, not before
    let release = release_beside(&dir, &root, "T01");
    std::thread::sleep(Duration::from_millis(400));
    assert!(held_still());
    drop(lock);
    assert_eq!(release.join().unwrap(), 0);
    assert_eq!(holders(&common), [Vec::<String>::new()]);
    // a release the holder itself runs passes
    builder_pool::write(&common, &all).unwrap();
    let own = briefing(&common, "9001 T01", std::process::id());
    assert_eq!(release_beside(&dir, &root, "T01").join().unwrap(), 0);
    drop(own);
    // 494 T78: a release that takes the lock names itself in it
    builder_pool::write(&common, &all).unwrap();
    assert_eq!(release_beside(&dir, &root, "T01").join().unwrap(), 0);
    let stamp = std::fs::read_to_string(briefing_path(&common, "9001", "T01")).unwrap();
    assert_eq!(
        stamp,
        format!("{} a release of its tree", std::process::id())
    );
}

#[test]
fn two_releases_at_once_are_both_kept() {
    let (dir, root) = layout_world("pool-turn-two");
    let common = common_of(&root);
    let all = [
        coordinator_entry(&root),
        held(&dir.join("b1"), "T01"),
        held(&dir.join("b2"), "T02"),
    ];
    builder_pool::write(&common, &all).unwrap();
    // both wait behind one turn, so they start together when it ends
    let turn = lock(&common, 1);
    let first = release_beside(&dir, &root, "T01");
    let second = release_beside(&dir, &root, "T02");
    std::thread::sleep(Duration::from_millis(300));
    drop(turn);
    assert_eq!((first.join().unwrap(), second.join().unwrap()), (0, 0));
    assert_eq!(holders(&common), [Vec::<String>::new(), Vec::new()]);
}

#[test]
fn a_turn_asked_inside_one_is_the_outer_s_and_an_unopened_file_holds_none() {
    let (dir, root) = layout_world("pool-turn-nested");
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
    let (_dir, root) = layout_world("pool-turn-unstarted");
    let common = common_of(&root);
    let turn = lock(&common, 1);
    // the first wait ends with the file open but no `flock` child started by its deadline (464 T26, a load spike), the next asks
    let asked = common.clone();
    let waiting = std::thread::spawn(move || {
        let first = std::cell::Cell::new(true);
        let got = lock_by(&asked, 1, |path, timeout| {
            if first.replace(false) {
                return Err(std::io::Error::other("no flock child started"));
            }
            l7r_base::tool::flock_within(path, timeout)
        });
        got.0.is_some()
    });
    std::thread::sleep(Duration::from_millis(300));
    // still waiting while the turn is held: no unguarded write
    assert!(!waiting.is_finished());
    drop(turn);
    assert!(waiting.join().unwrap());
}
