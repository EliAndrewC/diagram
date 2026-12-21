// 489 T87 (the GM 2026-12-18: "I don't want to see the same information represented in two places. So, like, if we say that there's a
// fix-up running, then we shouldn't also say that there's a fix-up running elsewhere in the same status line"): a builder a stage's
// phrase names as running has no mark in the head; one no phrase names keeps it. The tools' rebuild said once is `tree_hold.rs`'s.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{put, repo};
use serde_json::{json, Value};

use super::super::pool_log;
use super::super::stuck::{red5, tier5};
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
    assert!(whole(root).contains(" · main change waiting on r624 (queued) · "));
    assert_eq!(head(root), "1 + 2fix");
    // the GM's case: the phrase says it runs, so its mark goes and r625's, which no phrase names, stands
    pool_log(root, &[brief(root, 1, "r624")]);
    assert!(whole(root).contains(" · main change waiting on r624 (running) · "));
    assert_eq!(head(root), "1 + 1fix");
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
    assert_eq!(head(root), "1 + 1fix");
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

// 497 T31: the conflict's repair held validation and an ejected change's held promotion (r653 and r654, 2026-12-20), and the line
// said both under promotion. Each stage names the repair that holds it, once.
#[test]
fn a_taking_of_main_the_lane_declines_for_is_said_by_validation_and_not_by_promotion() {
    let dir = repo("lane-segment-once-validation");
    let root = dir.path();
    held(root, &[("489", "T1"), ("main", "r653")]);
    let main = "5ae3ba203679ea7d545dab5b67f14ccc0f48725c";
    let batch = format!("main-{main}");
    owed(
        root,
        &[("r653", "", "integrate", "main", &batch)],
        &["r653"],
    );
    pool_log(root, &[brief(root, 1, "r653")]);
    let conflict =
        json!({"event": "take-main", "main": main, "conflict": ["carry.rs"], "repair": "r653"});
    let phrase = "(stuck - main conflict: r653 running)";
    let own = "main change waiting on r653 (running)";
    let says = |words: &str| {
        let line = whole(root);
        assert!(line.contains(words), "{line}");
    };
    // the lane declines nothing for it: it holds neither stage, and is said in its own words (494 T60)
    then(root, std::slice::from_ref(&conflict));
    says(&format!(" · {own} · validation queue empty"));
    assert!(!whole(root).contains("stuck"));
    let why =
        "a taking of origin/main 5ae3ba2036 is in flight: develop e7fe8a002e does not hold it";
    let declines = json!({"event": "declines", "why": why, "at": 1.0});
    then(root, std::slice::from_ref(&declines));
    says(&format!(" · validation queue empty {phrase}"));
    assert_eq!(whole(root).matches("r653").count(), 1);
    assert_eq!(head(root), "1");
    // the conflict's line naming no repair: the cause alone
    let unnamed = json!({"event": "take-main", "main": main, "conflict": ["carry.rs"]});
    then(root, &[unnamed, declines.clone()]);
    says(" · validation queue empty (stuck - main conflict)");
    then(root, std::slice::from_ref(&conflict));
    then(root, std::slice::from_ref(&declines));
    // a batch formed since: the lane no longer stands for it
    let batch = json!({"utc": "2026-12-20T02:00:00Z", "event": "batch", "batch": "lane-9", "changes": ["a"]});
    then(root, &[batch]);
    says(&format!(" · {own} · 1 validating"));
    // the lane declining again with that batch still open: the batch's phrase says the conflict that holds what follows it
    then(root, &[declines]);
    says(" · 1 validating since ");
    says("(gate; stuck - main conflict: r653 running)");
    assert!(!whole(root).contains(own), "{}", whole(root));
    // validation off stands for no repair
    validation_off(root);
    says(&format!(" · {own} · validation off"));
}
