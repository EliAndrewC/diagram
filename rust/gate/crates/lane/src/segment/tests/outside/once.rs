// 489 T87 (the GM 2026-12-18: "I don't want to see the same information represented in two places. So, like, if we say that there's a
// fix-up running, then we shouldn't also say that there's a fix-up running elsewhere in the same status line"): a builder a stage's
// phrase names as running has no mark in the head; one no phrase names keeps it. The tools' rebuild said once is `tree_hold.rs`'s.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{put, repo};
use serde_json::{json, Value};

use super::super::{pool_log, red5, tier5};
use super::{head, held, owed, validation_off, whole};

// `more` written after the lane's log's lines.
fn then(root: &Path, more: &[Value]) {
    let at = ".git/l7r-lane/lane.jsonl";
    let before = std::fs::read_to_string(root.join(at)).unwrap();
    let more: String = more.iter().map(|l| l.to_string() + "\n").collect();
    put(root, at, &format!("{before}{more}"));
}

// The `brief` line of `repair` into the tree `b<i>`.
fn brief(root: &Path, i: usize, repair: &str) -> Value {
    json!({"utc": "2026-12-18T15:02:00Z", "event": "brief", "tree": format!("{}/b{i}", root.display()), "repair": repair, "kind": "fix"})
}

#[test]
fn a_repair_the_stuck_phrase_names_as_running_has_no_mark_and_another_keeps_its_own() {
    let dir = repo("lane-segment-once-repair");
    let root = dir.path();
    held(root, &[("489", "T1"), ("main", "r624"), ("main", "r625")]);
    let rows = [
        ("r624", "", "integrate", "main", "main-abc"),
        ("r625", "", "integrate", "develop", "check-3128"),
    ];
    owed(root, &rows, &["r624", "r625"]);
    let conflict =
        json!({"event": "take-main", "main": "abc", "conflict": ["a.rs"], "repair": "r624"});
    then(root, &[conflict]);
    // the phrase says the repair waits: its builder at work is said by the mark alone
    assert!(whole(root).contains("(stuck - main conflict: r624 queued)"));
    assert_eq!(head(root), "1 + 2LR");
    // the GM's case: the phrase says it runs, so its mark goes and r625's, which no phrase names, stands
    pool_log(root, &[brief(root, 1, "r624")]);
    assert!(whole(root).contains("(stuck - main conflict: r624 running)"));
    assert_eq!(head(root), "1 + 1LR");
}

#[test]
fn the_fix_up_the_open_batch_s_state_names_has_no_mark_and_a_parked_batch_s_keeps_it() {
    let dir = repo("lane-segment-once-fix-up");
    let root = dir.path();
    held(root, &[("489", "T7"), ("490", "T8")]);
    owed(
        root,
        &[("r7", "489-x", "fixup", "fixup", "lane-5")],
        &["r7"],
    );
    assert!(whole(root).contains("(gate + fix-up)"), "{}", whole(root));
    assert_eq!(head(root), "1");
    // validation off names no fix-up: the mark is the one place its builder is said
    validation_off(root);
    assert!(whole(root).contains("validation off"), "{}", whole(root));
    assert_eq!(head(root), "1 + 1FU");
}

// A red merge's entry answered as the same red as an open repair (468 T141) is no repair of its own: the phrase named the answered
// entry `r5 queued` while the head's mark said the builder of the one red's repair, r4, at work.
#[test]
fn a_red_filed_twice_names_the_one_open_repair_and_its_builder_once() {
    let dir = repo("lane-segment-once-duplicate");
    let root = dir.path();
    held(root, &[("489", "T1"), ("main", "r4")]);
    let rows = [
        ("r4", "", "integrate", "main", "main-abc"),
        ("r5", "", "integrate", "main", "main-def"),
    ];
    owed(root, &rows, &["r4"]);
    then(
        root,
        &red5(&[tier5(
            "owed",
            &json!({"why": "check-red", "repair": "r5", "duplicate_of": "r4", "info": true}),
        )]),
    );
    pool_log(root, &[brief(root, 1, "r4")]);
    let line = whole(root);
    assert!(
        line.contains("(stuck - main merge red: r4 running)"),
        "{line}"
    );
    assert_eq!(head(root), "1");
}
