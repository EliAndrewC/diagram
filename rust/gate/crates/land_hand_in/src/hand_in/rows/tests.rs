// The hand-in's own ledger rows, written into its tree.

use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::put;

use super::super::super::tests::has;
use super::super::tests::begun;
use super::written;

fn tree(tag: &str) -> TempDir {
    let dir = TempDir::new(tag);
    begun(&dir);
    put(
        &dir,
        "specs/900-flow/tasks.md",
        "# Tasks\n\n- [ ] T01 one\n",
    );
    dir
}

#[test]
fn the_hand_in_s_own_plan_review_row_is_written_into_its_tree() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let dir = tree("hand-in-rows");
    let tasks = vec!["T01".to_owned()];
    // T01's plan review, open as its task is before the tick: the hand-in's own row
    let pass = serde_json::json!({"date": "2026-12-14", "check": "spec-fidelity", "agent": "flow-t01",
        "subject": "MODE 4: PLAN REVIEW of one task's section - feature 900-flow, task T01 (one)",
        "segment": 0, "wall": "5 s", "tokens": "1k in (0k cached) / 0.5k out"});
    put(&dir, ".git/check-passes.jsonl", &format!("{pass}\n"));
    let record = serde_json::json!({"feature": "900-flow", "tasks": {"T01": {"verdict": "CLEAR", "reviewed": "2026-12-14"}}});
    put(
        &dir,
        "specs/900-flow/plan-review.json",
        &format!("{record}\n"),
    );
    assert_eq!(written(&dir, "900", &tasks, ""), "");
    let rows =
        l7r_records::ledger::folder::read(&dir.join(l7r_records::ledger::folder::DIR)).unwrap();
    assert!(rows.contains("task T01"), "{rows}");
    // no specs directory of the feature: nothing asked
    assert_eq!(written(&dir, "901", &tasks, ""), "");
}

#[test]
fn a_write_that_cannot_run_is_said_for_each_write() {
    let dir = tree("hand-in-rows-unread");
    // a ledger that is no text: both writes raise on reading it
    std::fs::create_dir_all(dir.join("docs/records")).unwrap();
    std::fs::write(dir.join(l7r_records::ledger::folder::DIR), [0xff, 0xfe]).unwrap();
    let said = written(&dir, "900", &["T01".to_owned()], "");
    has(&said, "could not be written (--write-plan-reviews)");
    has(&said, "could not be written (--write)");
}

#[test]
fn a_commit_whose_rows_were_written_carries_the_mark_on_its_trailers() {
    use super::{stamped, MARK};
    // on the trailer block the message ends in, so `Co-Authored-By` stays a trailer
    let co = "486 T09: x\n\nCo-Authored-By: A <a@b>\n";
    assert_eq!(
        stamped(co, true),
        format!("486 T09: x\n\nCo-Authored-By: A <a@b>\n{MARK}\n")
    );
    // a message with no trailer: a paragraph of its own
    assert_eq!(
        stamped("486 T09: x: y", true),
        format!("486 T09: x: y\n\n{MARK}\n")
    );
    assert_eq!(stamped("Fix: y\n", true), format!("Fix: y\n\n{MARK}\n"));
    assert_eq!(
        stamped("486 T09: x\n\nDecisions: none\nnot a trailer here", true),
        format!("486 T09: x\n\nDecisions: none\nnot a trailer here\n\n{MARK}\n")
    );
    // a write that failed: no mark, so the landing reads the hand-in as one that carried no rows
    assert_eq!(stamped(co, false), co);
}
