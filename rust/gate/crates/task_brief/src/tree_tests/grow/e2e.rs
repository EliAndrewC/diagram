// The grow kept on real `git`: three hand-ins of a grown hold, each committing in the pool tree and applying that commit onto `staging`
// through the hand-in's own chain of git commands; the other grows stand on a repository described
// in memory (`told`), which starts no `git`.

use std::path::PathBuf;

use karo_gate_core::ci::fixtures::{commit, git, put};

use super::{brief, hold, joined_in, STAGING};
use crate::world::{common_of, layout_world, pool_of, staged, words};

// [`super::joined`] on real `git`.
fn joined(tag: &str) -> (karo_os::tempdir::TempDir, PathBuf, PathBuf, [String; 3]) {
    let (dir, root) = layout_world(tag);
    let (held, root, tree, commits) = joined_in((Box::new(dir), root), staged, false);
    (*held, root, tree, commits)
}

// The hand-in history kept across a grow: T01 is handed in from a hold grown to T01,T02, then a third ejection joins T03 and the
// restart grows the hold again. Where the grow's `take` line ended the hold's reading, T01's `done` line would no longer be counted:
// T01 could be handed in a second time, and the last hand-in would leave T01 in the rest and the tree never released.
#[test]
fn a_task_handed_in_before_a_grow_stays_handed_in_and_the_last_hand_in_releases_the_tree() {
    let (dir, root, tree, _) = joined("pool-grow-handed");
    let e = staged(&dir);
    let r = brief(&root, "T01,T02", &e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let done = |tasks: &str| {
        // off its task branch before the commit, as `make builder-done` commits
        git(&tree, &["checkout", "-q", "--detach"]);
        crate::builder_done::run(
            &words(&[tasks, "9001"]),
            &root,
            &e,
            &format!("9001 {tasks}: the repair"),
            "",
        )
    };
    std::fs::write(tree.join("scripts/n.py"), "n = 2\n").unwrap();
    let first = done("T01");
    assert_eq!(first.code, 0, "{}", first.stderr);
    assert_eq!(hold(&root, &tree), ["T01", "T02"]);
    // a third ejection joins T03 to r1: its change reverted on staging, the restart's brief names every task
    let back = git(&root, &["rev-parse", "--abbrev-ref", "HEAD"]);
    git(&root, &["checkout", "-q", "--detach", STAGING]);
    commit(&root, "scripts/k.py", "k = 1\n");
    let c3 = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["revert", "--no-edit", &c3]);
    let s3 = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", STAGING, &s3]);
    git(&root, &["checkout", "-q", &back]);
    let lane = common_of(&root).join("karo-lane");
    let repairs = std::fs::read_to_string(lane.join("repairs.jsonl")).unwrap();
    put(
        &lane,
        "repairs.jsonl",
        &repairs.replace("\"T01\", \"T02\"]", "\"T01\", \"T02\", \"T03\"]"),
    );
    let ejects = std::fs::read_to_string(lane.join("lane.jsonl")).unwrap();
    put(&lane, "lane.jsonl", &format!("{ejects}{{\"utc\": \"2026-12-05T10:00:02Z\", \"event\": \"eject\", \"batch\": \"check-1\", \"change\": \"{c3}\", \"repair\": \"r1\", \"why\": \"red\"}}\n"));
    // the restart names the entry as it now stands: T01 answered, T02 and T03 open
    let r = brief(&root, "T02,T03", &e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stderr
            .contains("grown from 9001 T01,T02 to 9001 T01,T02,T03"),
        "{}",
        r.stderr
    );
    std::fs::write(tree.join("scripts/m.py"), "m = 2\n").unwrap();
    let second = done("T02");
    assert_eq!(second.code, 0, "{}", second.stderr);
    assert!(
        second
            .stdout
            .contains("stays held by 9001 T01,T02,T03 for T03 (repair r1)"),
        "{}",
        second.stdout
    );
    // T01 is not handed in twice
    let again = done("T01");
    assert_eq!(again.code, 2, "{}", again.stdout);
    assert!(
        again.stderr.contains("9001 T01 was handed in from"),
        "{}",
        again.stderr
    );
    std::fs::write(tree.join("scripts/k.py"), "k = 2\n").unwrap();
    let last = done("T03");
    assert_eq!(last.code, 0, "{}", last.stderr);
    assert!(!last.stdout.contains("stays held"), "{}", last.stdout);
    assert!(pool_of(&root)
        .iter()
        .all(karo_text::builder_pool::Tree::free));
}
