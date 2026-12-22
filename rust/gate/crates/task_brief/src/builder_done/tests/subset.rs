// ONE HAND-IN A TASK FROM ONE REPAIR BUILDER (468 T202, T200's rest): a tree briefed for a repair of several tasks hands in a
// subset of them, the tree kept held for the rest, each done line answering its own tasks of the entry; a task handed in already
// is refused, and the last of them releases the tree.

use serde_json::json;

use super::{world, OLD, SHA, T01};

// RED FIRST: on the old code the first hand-in, `T=T01` of a tree held by `T01,T02`, was refused ("is held by 9001 T01,T02"), so
// one builder briefed for both handed both in as one commit.
#[test]
fn a_repair_s_builder_hands_in_each_task_and_keeps_its_tree_for_the_rest() {
    let w = world("done-repair-subset", "T01,T02");
    w.repair(&["T01", "T02"], OLD);
    let brief = json!({"kind": "fix", "repair": "r1"});
    w.log("brief", "9001 T01,T02", &brief);
    // a hand-in's form (the land crate's) says the lane's line after the tree's
    let f = w.found("T01", "9001 T01: x").ok().unwrap();
    assert_eq!(
        (f.tasks(), &f.rest[..]),
        (&["T01".to_owned()][..], &["T02".to_owned()][..])
    );
    let said = f.stays("abc", &[], Some("staged")).stdout;
    let lane = "the tree is not free\nhanded in to the lane (make lane for its place)\n";
    assert!(said.ends_with(lane), "{said}");
    // T01's repair first: kept and logged, the tree not released
    w.change("??", "scripts/n.py", "n = 2\n");
    let first = w.done("T01", "9001 T01: the repair");
    assert_eq!(first.code, 0, "{}", first.stderr);
    let at = w.b1.display();
    let stays = format!("builder-done: {at} stays held by 9001 T01,T02 for T02 (repair r1): build it there, then make builder-done T=T02 F=9001 MSG=\"<subject>\" - no next dispatch, the tree is not free\n");
    assert!(first.stdout.ends_with(&stays), "{}", first.stdout);
    assert_eq!(w.acts()[2..], [format!("update-ref {T01} {SHA}")]);
    let line = w.last("done");
    assert_eq!(
        (&line["detail"], &line["repair_of"]),
        (&json!("9001 T01"), &json!("r1"))
    );
    // the entry stays open for the rest
    let open = l7r_queue::builder_queue::repairs::open(&w.common);
    assert_eq!(
        (open.len(), &open[0].tasks[..]),
        (1, &["T02".to_owned()][..])
    );
}

// Catches a task handed in already from the tree taken again, or the last of a repair's tasks not releasing the tree or not
// answering the entry.
#[test]
fn a_task_handed_in_is_not_taken_again_and_the_last_releases_the_tree() {
    let w = world("done-repair-last", "T01,T02");
    w.repair(&["T01", "T02"], OLD);
    let brief = json!({"kind": "fix", "repair": "r1"});
    w.log("brief", "9001 T01,T02", &brief);
    let first = json!({"commit": SHA, "repair_of": "r1"});
    w.log("done", "9001 T01", &first);
    w.change("??", "scripts/n.py", "n = 2\n");
    let at = w.b1.display();
    let again = w.done("T01,T02", "9001 T01 T02: again");
    let refused = format!("builder-done: refused - 9001 T01 was handed in from {at} already: hand in the rest, make builder-done T=T02 F=9001 MSG=...\n");
    assert_eq!((again.code, again.stderr), (2, refused));
    assert!(w.acts().is_empty());
    // the last task: its own commit, the tree released, the entry answered
    let last = w.done("T02", "9001 T02: the repair");
    assert_eq!(last.code, 0, "{}", last.stderr);
    assert!(!last.stdout.contains("stays held"), "{}", last.stdout);
    assert_eq!(w.acts()[3], "release 9001 T02");
    assert_eq!(w.last("done")["detail"], "9001 T02");
    assert!(l7r_queue::builder_queue::repairs::open(&w.common).is_empty());
}

// A tree briefed for no repair still hands in its whole hold: a subset is refused as before.
#[test]
fn a_subset_of_a_hold_briefed_for_no_repair_is_refused() {
    let w = world("done-subset-plain", "T01,T02");
    w.log("brief", "9001 T01,T02", &json!({"kind": "fix"}));
    w.change("??", "scripts/n.py", "n = 1\n");
    let whole = "is held by 9001 T01,T02: make builder-done T=T01,T02 F=9001";
    w.refused(&w.done("T01", "9001 T01: one"), whole);
}
