// 486 T09: the session's plan reviews' rows written by `make file-staged` before its commit.

use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::tests::has;
use super::written;

#[test]
fn a_recorded_plan_review_of_no_open_task_is_written_into_the_clone_s_ledger() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let dir = TempDir::new("file-staged-plan-rows");
    git(&dir, &["init", "-q"]);
    // T01 ticked, so no hand-in is left to write its plan review's row: the filing writes it, as the push did (385 T72)
    put(
        &dir,
        "specs/900-flow/tasks.md",
        "# Tasks\n\n- [x] T01 one\n- [ ] T02 two\n",
    );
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
    assert_eq!(written(&dir), "");
    let rows =
        l7r_records::ledger::folder::read(&dir.join(l7r_records::ledger::folder::DIR)).unwrap();
    assert!(rows.contains("task T01"), "{rows}");
}

#[test]
fn a_write_that_cannot_run_is_said() {
    let dir = TempDir::new("file-staged-plan-rows-unread");
    git(&dir, &["init", "-q"]);
    std::fs::create_dir_all(dir.join("docs/records")).unwrap();
    std::fs::write(dir.join(l7r_records::ledger::folder::DIR), [0xff, 0xfe]).unwrap();
    let said = written(&dir);
    has(
        &said,
        "file-staged: the plan reviews' ledger rows could not be written",
    );
}
