// A REPAIR'S ID ASKED OF A TREE HELD AS ITS TASK (477 T653, the round arbiter's ask:r576-cannot-tick): `make builder-done T=<r>
// F=main` holds no pool tree, so its refusal names the tree held as the repair's task and the commands to run there - the hand-in
// where that tree's last brief names the repair, the brief where it names none, the handout where no tree holds the task - and
// adds nothing for several tasks or an id no open repair has. Red before `repair_held.rs`: "holds no pool tree" alone.

use std::io::Write as _;
use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;

use super::held;
use crate::builder_tree::tests::{common_of, words};
use crate::builder_tree::Env;

// T01's repair r1, ejecting the clone's HEAD, open: its entry and its `eject` line.
fn ejected(root: &Path) {
    ejected_of(root, "T01");
}

// [`ejected`] with the repair's one task `task`.
fn ejected_of(root: &Path, task: &str) {
    let sha = git(root, &["rev-parse", "HEAD"]);
    let lane = common_of(root).join("l7r-lane");
    put(&lane, "repairs.jsonl", &format!("{{\"utc\": \"2026-12-16T16:10:24Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"{task}\"], \"kind\": \"fix\", \"ejected\": [\"{sha}\"], \"batch\": \"check-1\", \"why\": \"red\", \"units\": [\"rust/x test\"], \"attempt\": \"/c/.git/l7r-lane/attempts/check-1.log\"}}\n"));
    put(&lane, "lane.jsonl", &format!("{{\"utc\": \"2026-12-16T16:10:24Z\", \"event\": \"eject\", \"batch\": \"check-1\", \"change\": \"{sha}\", \"repair\": \"r1\", \"why\": \"red\"}}\n"));
}

// A `brief` line of the pool's log for `tree` as 9001 T01, naming `repair`.
fn briefed(root: &Path, tree: &Path, repair: &str) {
    let brief = format!("{{\"utc\": \"2026-12-16T16:28:31Z\", \"event\": \"brief\", \"tree\": \"{}\", \"detail\": \"9001 T01\", \"kind\": \"fix\", \"repair\": \"{repair}\"}}\n", tree.display());
    let mut log = std::fs::OpenOptions::new()
        .append(true)
        .open(common_of(root).join("builder-pool.log"))
        .unwrap();
    log.write_all(brief.as_bytes()).unwrap();
}

// `make builder-done T=<tasks> F=main` from `tree`: its stderr, refused.
fn by_id(tree: &Path, e: &Env, tasks: &str) -> String {
    let said: Reply = super::run(&words(&[tasks, "main"]), tree, e, "a fix", "");
    assert_eq!(said.code, 2, "{}{}", said.stdout, said.stderr);
    said.stderr
}

#[test]
fn a_repair_s_id_names_the_tree_held_as_its_task_and_the_hand_in_there() {
    let (_dir, root, e, b1) = held("done-repair-held", "T01");
    ejected(&root);
    let tree = b1.display();
    // its last brief naming no repair: brief it first
    let unbriefed = by_id(&b1, &e, "r1");
    let brief = format!("{tree} is held as 9001 T01: brief it with REPAIR=r1 (make builder-brief T=T01 F=9001 KIND=fix REPAIR=r1), then make builder-done T=T01 F=9001 there");
    assert!(unbriefed.contains(&brief), "{unbriefed}");
    // briefed for it: the hand-in there is the repair's
    briefed(&root, &b1, "r1");
    let there = by_id(&b1, &e, "r1");
    let hand_in = format!("{tree} is held as 9001 T01, its last brief naming REPAIR=r1: make builder-done T=T01 F=9001 there is r1's hand-in");
    assert!(there.contains(&hand_in), "{there}");
}

#[test]
fn where_no_tree_holds_the_task_the_handout_is_named_and_other_asks_add_nothing() {
    let (_dir, root, e, b2) = held("done-repair-unheld", "T02");
    ejected(&root);
    let none = by_id(&b2, &e, "r1");
    let handout = "r1 is 9001 T01's repair and no tree holds it: make builder-next hands one out (make builder-brief T=T01 F=9001 KIND=fix REPAIR=r1), carry in the work a stopped hand-in kept at refs/l7r/hand-in/9001-T01, then make builder-done T=T01 F=9001 from it";
    assert!(none.contains(handout), "{none}");
    // several tasks, and an id no open repair has: the refusal alone
    for tasks in ["r1,r2", "r9"] {
        let bare = by_id(&b2, &e, tasks);
        assert!(
            bare.ends_with("(make builder-trees lists them)\n"),
            "{bare}"
        );
    }
}

// 490 T69: a repair whose first task is another feature's names the scratch ref the hand-in keeps, under that task's own feature.
#[test]
fn a_repair_of_another_feature_s_task_names_the_scratch_ref_under_that_feature() {
    let (_dir, root, e, b2) = held("done-repair-spanning", "T02");
    ejected_of(&root, "9002:T07");
    let said = by_id(&b2, &e, "r1");
    let kept =
        "kept at refs/l7r/hand-in/9002-T07, then make builder-done T=9002:T07 F=9001 from it";
    assert!(said.contains(kept), "{said}");
}
