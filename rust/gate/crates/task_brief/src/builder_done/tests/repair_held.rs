// A REPAIR'S ID ASKED OF A TREE HELD AS ITS TASK (477 T653, the round arbiter's ask:r576-cannot-tick): `make builder-done T=<r>
// F=main` holds no pool tree, so its refusal names the tree held as the repair's task and the commands to run there - the hand-in
// where that tree's last brief names the repair, the brief where it names none, the handout where no tree holds the task - and
// adds nothing for several tasks or an id no open repair has. Red before `repair_held.rs`: "holds no pool tree" alone.

use serde_json::json;

use super::bare::World;
use super::{world, OLD};

// `make builder-done T=<tasks> F=main` from the builder's tree: its stderr, refused.
fn by_id(w: &World, tasks: &str) -> String {
    let said = w.run(&[tasks, "main"], "a fix", "");
    w.refused(&said, "holds no pool tree");
    said.stderr
}

#[test]
fn a_repair_s_id_names_the_tree_held_as_its_task_and_the_hand_in_there() {
    let w = world("done-repair-held", "T01");
    w.repair(&["T01"], OLD);
    let tree = w.b1.display();
    // its last brief naming no repair: brief it first
    let unbriefed = by_id(&w, "r1");
    let brief = format!("{tree} is held as 9001 T01: brief it with REPAIR=r1 (make builder-brief T=T01 F=9001 KIND=fix REPAIR=r1), then make builder-done T=T01 F=9001 there");
    assert!(unbriefed.contains(&brief), "{unbriefed}");
    // briefed for it: the hand-in there is the repair's
    w.log("brief", "9001 T01", &json!({"kind": "fix", "repair": "r1"}));
    let there = by_id(&w, "r1");
    let hand_in = format!("{tree} is held as 9001 T01, its last brief naming REPAIR=r1: make builder-done T=T01 F=9001 there is r1's hand-in");
    assert!(there.contains(&hand_in), "{there}");
}

#[test]
fn where_no_tree_holds_the_task_the_handout_is_named_and_other_asks_add_nothing() {
    let w = world("done-repair-unheld", "T02");
    w.repair(&["T01"], OLD);
    let none = by_id(&w, "r1");
    let handout = "r1 is 9001 T01's repair and no tree holds it: make builder-next hands one out (make builder-brief T=T01 F=9001 KIND=fix REPAIR=r1), carry in the work a stopped hand-in kept at refs/l7r/hand-in/9001-T01, then make builder-done T=T01 F=9001 from it";
    assert!(none.contains(handout), "{none}");
    // several tasks, and an id no open repair has: the refusal alone
    for tasks in ["r1,r2", "r9"] {
        let bare = by_id(&w, tasks);
        let alone = bare.ends_with("(make builder-trees lists them)\n");
        assert!(alone, "{bare}");
    }
}

// 490 T69: a repair whose first task is another feature's names the scratch ref the hand-in keeps, under that task's own feature.
#[test]
fn a_repair_of_another_feature_s_task_names_the_scratch_ref_under_that_feature() {
    let w = world("done-repair-spanning", "T02");
    w.repair(&["9002:T07"], OLD);
    let said = by_id(&w, "r1");
    let kept =
        "kept at refs/l7r/hand-in/9002-T07, then make builder-done T=9002:T07 F=9001 from it";
    assert!(said.contains(kept), "{said}");
}
