//! ONE HAND-IN A TASK FROM ONE REPAIR BUILDER (468 T202, T200's rest): a tree briefed for a repair of several tasks hands in a
//! subset of them, the tree kept held for the rest, each done line answering its own tasks of the entry; a task handed in already
//! is refused, and the last of them releases the tree.

use l7r_gate_core::ci::fixtures::{git, put};

use super::repairs::{stacking, two_dones};
use super::{done, held};
use crate::builder_tree::tests::{common_of, pool_of, words};

/// The pool log's last `done` line.
fn last_done(root: &std::path::Path) -> String {
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    log.lines()
        .rfind(|l| l.contains("\"event\":\"done\""))
        .unwrap()
        .to_owned()
}

/// RED FIRST: on the old code the first hand-in, `T=T01` of a tree held by `T01,T02`, was refused ("is held by 9001 T01,T02"), so
/// one builder briefed for both handed both in as one commit.
#[test]
fn a_repair_s_builder_hands_in_each_task_and_keeps_its_tree_for_the_rest() {
    let (dir, root, mut e, b1) = held("done-repair-subset", "T01");
    e.apply = stacking(&dir);
    let (one, two) = two_dones(&root, &e, &b1);
    let lane_dir = common_of(&root).join("l7r-lane");
    put(&lane_dir, "repairs.jsonl", &format!("{{\"utc\": \"2026-11-26T12:00:00Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T01\", \"T02\"], \"kind\": \"fix\", \"ejected\": [\"{one}\", \"{two}\"], \"batch\": \"9001-1\", \"why\": \"red\", \"units\": [], \"attempt\": \"/c/a.log\"}}\n"));
    put(&lane_dir, "lane.jsonl", &[&one, &two].map(|c| format!("{{\"utc\": \"2026-11-26T12:00:01Z\", \"event\": \"eject\", \"batch\": \"9001-1\", \"change\": \"{c}\", \"repair\": \"r1\", \"why\": \"red\"}}\n")).concat());
    let r = crate::builder_brief::run(
        &words(&["T01,T02", "9001", "fix", "", "", "", "", "", "", "r1"]),
        &root,
        &e,
        "",
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    // a hand-in's form (the land crate's) says the lane's line after the tree's
    let f = crate::builder_done::found(&words(&["T01", "9001"]), &root, "9001 T01: x", "").unwrap();
    assert_eq!(f.tasks(), ["T01"]);
    let said = f.stays("abc", &[], "", Some("staged")).stdout;
    assert!(
        said.ends_with("the tree is not free\nhanded in to the lane (make lane for its place)\n"),
        "{said}"
    );
    // T01's repair first: T02's change set aside
    git(&b1, &["rm", "-q", "--cached", "scripts/m.py"]);
    std::fs::remove_file(b1.join("scripts/m.py")).unwrap();
    put(&b1, "scripts/n.py", "n = 2\n");
    let first = done(&root, &e, "T01", "9001 T01: the repair", "");
    assert_eq!(first.code, 0, "{}", first.stderr);
    let stays = format!("builder-done: {} stays held by 9001 T01,T02 for T02 (repair r1): build it there, then make builder-done T=T02 F=9001 MSG=\"<subject>\" - no next dispatch, the tree is not free\n", b1.display());
    assert!(first.stdout.contains(&stays), "{}", first.stdout);
    let held_now: Vec<_> = pool_of(&root).into_iter().filter(|t| !t.free()).collect();
    assert_eq!(held_now.len(), 1);
    assert_eq!(held_now[0].tasks, ["T01", "T02"]);
    let line = last_done(&root);
    assert!(line.contains("\"detail\":\"9001 T01\""), "{line}");
    assert!(line.contains("\"repair_of\":\"r1\""), "{line}");
    let open = l7r_shared::builder_queue::repairs::open(&common_of(&root));
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].tasks, ["T02"]);
    let t01 = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
    assert_eq!(git(&b1, &["rev-parse", "HEAD"]), t01);
    assert_eq!(
        git(&root, &["show", "--name-only", "--format=", &t01]),
        "scripts/n.py"
    );
    // a task handed in already from this tree is refused, nothing done
    put(&b1, "scripts/m.py", "m = 2\n");
    let again = done(&root, &e, "T01,T02", "9001 T01 T02: again", "");
    assert_eq!(again.code, 2, "{}", again.stdout);
    let refused = format!("builder-done: refused - 9001 T01 was handed in from {} already: hand in the rest, make builder-done T=T02 F=9001 MSG=...\n", b1.display());
    assert_eq!(again.stderr, refused);
    // the last task: its own commit, the tree released, the entry answered
    let last = done(&root, &e, "T02", "9001 T02: the repair", "");
    assert_eq!(last.code, 0, "{}", last.stderr);
    assert!(!last.stdout.contains("stays held"), "{}", last.stdout);
    assert!(pool_of(&root)
        .iter()
        .all(l7r_shared::builder_pool::Tree::free));
    assert!(last_done(&root).contains("\"detail\":\"9001 T02\""));
    let t02 = git(&root, &["rev-parse", "refs/l7r/done/9001-T02"]);
    assert_eq!(
        git(&root, &["show", "--name-only", "--format=", &t02]),
        "scripts/m.py"
    );
    assert!(l7r_shared::builder_queue::repairs::open(&common_of(&root)).is_empty());
}

/// A tree briefed for no repair still hands in its whole hold: a subset is refused as before.
#[test]
fn a_subset_of_a_hold_briefed_for_no_repair_is_refused() {
    let (_dir, root, e, b1) = held("done-subset-plain", "T01,T02");
    put(&b1, "scripts/n.py", "n = 1\n");
    let part = done(&root, &e, "T01", "9001 T01: one", "");
    assert_eq!(part.code, 2);
    assert!(
        part.stderr
            .contains("is held by 9001 T01,T02: make builder-done T=T01,T02 F=9001"),
        "{}",
        part.stderr
    );
}
