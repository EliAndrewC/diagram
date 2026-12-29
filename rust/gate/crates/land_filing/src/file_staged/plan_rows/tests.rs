// The session's plan reviews' rows written by `make file-staged` before its commit.

use karo_gate_core::ci::fixtures::{git, put};
use karo_os::tempdir::TempDir;

use super::super::super::tests::has;
use super::written;

// A home inside `dir` holding `agent`'s transcript, 42 s long; its path.
pub fn home_of(dir: &TempDir, agent: &str) -> String {
    let turns = "{\"timestamp\": \"2026-12-14T00:00:00Z\", \"message\": {\"role\": \"user\", \"content\": \"go\"}}\n{\"requestId\": \"r\", \"timestamp\": \"2026-12-14T00:00:42Z\", \"message\": {\"usage\": {\"input_tokens\": 1000, \"output_tokens\": 500}, \"content\": [{\"type\": \"text\", \"text\": \"ok\"}]}}\n";
    let home = dir.join(".git/home");
    let at = format!(".claude/projects/p/s/subagents/agent-{agent}.jsonl");
    put(&home, &at, turns);
    home.display().to_string()
}

#[test]
fn a_recorded_plan_review_of_no_open_task_is_written_into_the_clone_s_ledger() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let dir = TempDir::new("file-staged-plan-rows");
    crate::held::init(&dir);
    // T01 ticked, so no hand-in is left to write its plan review's row: the filing writes it
    karo_gate_core::ci::fixtures::tasks(&dir, "specs/open/features/900-flow", &["T02 two"]);
    karo_gate_core::ci::fixtures::tasks_done(&dir, "specs/open/features/900-flow", &["T01 one"]);
    let pass = serde_json::json!({"date": "2026-12-14", "check": "spec-fidelity", "agent": "flow-t01",
        "subject": "MODE 4: PLAN REVIEW of one task's section - feature 900-flow, task T01 (one)",
        "segment": 0, "wall": "5 s", "tokens": "1k in (0k cached) / 0.5k out"});
    put(&dir, ".git/check-passes.jsonl", &format!("{pass}\n"));
    let month = format!("{}/2026-10.md", karo_records::ledger::folder::DIR);
    put(
        &dir,
        &month,
        &karo_records::ledger::folder::head("2026-10", 1),
    );
    let record = serde_json::json!({"feature": "900-flow", "tasks": {"T01": {"verdict": "CLEAR", "reviewed": "2026-12-14"}}});
    karo_records::features::testkit::review(
        &dir.join("specs/open/features/900-flow"),
        &format!("{record}\n"),
    );
    assert_eq!(written(&dir, &home_of(&dir, "flow-t01")), "");
    let rows =
        karo_records::ledger::folder::read(&dir.join(karo_records::ledger::folder::DIR)).unwrap();
    // its cost counted again from its transcript under the filing's own home
    assert!(rows.contains("task T01"), "{rows}");
    assert!(rows.contains("| 42 s |"), "{rows}");
}

#[test]
fn a_write_that_cannot_run_is_said() {
    let dir = TempDir::new("file-staged-plan-rows-unread");
    crate::held::init(&dir);
    std::fs::create_dir_all(dir.join(".tooling/logs")).unwrap();
    std::fs::write(dir.join(karo_records::ledger::folder::DIR), [0xff, 0xfe]).unwrap();
    let said = written(&dir, &home_of(&dir, "flow-t01"));
    has(
        &said,
        "file-staged: the plan reviews' ledger rows could not be written",
    );
}
