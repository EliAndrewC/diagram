// A hand-in stopped on a conflict no rule resolves leaves the plan review record unmerged, and it must not leave it holding the base's
// side only. The pick makes the record's driver fail so that the merge runs in process, and for a failed driver git keeps the base's
// text (`ours`, in a pick) with no markers, so a builder who resolved the code and added the tree would drop its own verdicts without a
// sign. At the stop the working tree therefore holds the record's three-way merge, left unmerged for the resume to merge again beside
// the plan as resolved.

use super::{commit, done, handed, handed_out, landed, pool};
use l7r_gate_core::ci::fixtures::{git, put};
use serde_json::{json, Value};

const REVIEW: &str = "specs/451-x/plan-review.json";

// A record holding T00's verdict and `task`'s.
fn record(task: Option<&str>) -> String {
    let mut tasks = json!({"T00": {"verdict": "CLEAR", "reviewed": "2026-11-26"}});
    if let Some(t) = task {
        tasks[t] = json!({"verdict": "CLEAR", "reviewed": "2026-11-27"});
    }
    serde_json::to_string_pretty(&json!({"tasks": tasks})).unwrap() + "\n"
}

// The tasks `text`'s record holds a verdict for.
fn verdicts(text: &str) -> Vec<String> {
    let v: Value = serde_json::from_str(text).unwrap_or_else(|e| panic!("{e}: {text}"));
    let mut got: Vec<String> = v["tasks"].as_object().unwrap().keys().cloned().collect();
    got.sort();
    got
}

#[test]
fn a_stopped_hand_in_leaves_the_record_holding_both_sides_verdicts() {
    let (_dir, root, tree) = pool("hand-in-record");
    // the clone's driver as sync-with-main.sh defines it; the pick fails it whatever it is
    git(&root, &["config", "merge.plan-review.driver", "cp %A %A"]);
    commit(
        &root,
        "the record",
        &[
            (
                ".gitattributes",
                "specs/*/plan-review.json merge=plan-review\n",
            ),
            (REVIEW, &record(None)),
        ],
    );
    handed_out(&root, &tree);
    commit(
        &root,
        "the clone's",
        &[
            ("rust/lib.rs", "fn clone() {}\n"),
            (REVIEW, &record(Some("T02"))),
        ],
    );
    put(&tree, "rust/lib.rs", "fn builder() {}\n");
    put(&tree, REVIEW, &record(Some("T01")));
    let said = handed(&tree, "clone", &super::clear);
    assert_eq!(said.code, 2, "{}", said.stderr);
    has_path(&said.stderr, "rust/lib.rs (a line that is not prose");
    has_path(
        &said.stderr,
        "specs/451-x/plan-review.json (its rule would resolve it",
    );
    // left unmerged for the resume, but holding both sides' verdicts
    assert_eq!(
        git(&tree, &["diff", "--name-only", "--diff-filter=U"]),
        "rust/lib.rs\nspecs/451-x/plan-review.json"
    );
    let left = std::fs::read_to_string(tree.join(REVIEW)).unwrap();
    assert_eq!(verdicts(&left), ["T00", "T01", "T02"]);
    // the builder resolves the code and adds the whole tree, the record with it
    put(&tree, "rust/lib.rs", "fn both() {}\n");
    git(&tree, &["add", "-A"]);
    let resumed = handed(&tree, "clone", &super::clear);
    landed(&resumed);
    let held = git(&root, &["show", &format!("{}:{REVIEW}", super::DONE)]);
    assert_eq!(verdicts(&held), ["T00", "T01", "T02"]);
    assert!(done(&root).1.contains(REVIEW));
}

// Catches a new feature's second hand-in stopping on the record its first one added: it lands at once, both reviews in the record.
#[test]
fn a_hand_in_meeting_a_record_the_base_added_too_keeps_both_sides_verdicts() {
    let (_dir, root, tree) = pool("hand-in-record-added");
    handed_out(&root, &tree);
    commit(&root, "the clone's", &[(REVIEW, &record(Some("T02")))]);
    put(&tree, "rust/lib.rs", "fn builder() {}\n");
    put(&tree, REVIEW, &record(Some("T01")));
    landed(&handed(&tree, "clone", &super::clear));
    let held = git(&root, &["show", &format!("{}:{REVIEW}", super::DONE)]);
    assert_eq!(verdicts(&held), ["T00", "T01", "T02"]);
}

fn has_path(text: &str, want: &str) {
    assert!(text.contains(want), "{want:?} not in:\n{text}");
}
