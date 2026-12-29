// The hand-in's own ledger rows, written into its tree.

use karo_gate_core::ci::fixtures::put;
use karo_os::tempdir::TempDir;

use super::super::super::tests::has;
use super::super::tests::begun;
use super::written;

fn tree(tag: &str) -> TempDir {
    let dir = TempDir::new(tag);
    begun(&dir);
    karo_gate_core::ci::fixtures::tasks(&dir, "specs/open/features/900-flow", &["T01 one"]);
    dir
}

fn with_ledger(dir: &TempDir) {
    let at = format!("{}/2026-11.md", karo_records::ledger::folder::DIR);
    put(dir, &at, &karo_records::ledger::folder::head("2026-11", 1));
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
    karo_records::features::testkit::review(
        &dir.join("specs/open/features/900-flow"),
        &format!("{record}\n"),
    );
    // a tree without the ledger, as a build from before the ledger's move finds it: said, no row written, so no mark either
    let said = written(&dir, "900", &tasks, "");
    has(&said, "no review ledger at ");
    assert!(!dir.join(karo_records::ledger::folder::DIR).exists());
    with_ledger(&dir);
    assert_eq!(written(&dir, "900", &tasks, ""), "");
    let rows =
        karo_records::ledger::folder::read(&dir.join(karo_records::ledger::folder::DIR)).unwrap();
    assert!(rows.contains("task T01"), "{rows}");
    // no specs directory of the feature: nothing asked
    assert_eq!(written(&dir, "901", &tasks, ""), "");
}

#[test]
fn a_write_that_cannot_run_is_said() {
    let dir = tree("hand-in-rows-unread");
    // a ledger that is no text: the write raises on reading it
    std::fs::create_dir_all(dir.join(".tooling/logs")).unwrap();
    std::fs::write(dir.join(karo_records::ledger::folder::DIR), [0xff, 0xfe]).unwrap();
    let said = written(&dir, "900", &["T01".to_owned()], "");
    has(&said, "hand-in: the ledger's rows could not be written: ");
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
