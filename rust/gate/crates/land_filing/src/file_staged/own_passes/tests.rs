// The session's filing refused on its own old passes, and let through on a day's own, another open task's, an answered one, an escape
// with a reason and a paperwork dispatch's tree.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put, tasks};
use karo_os::tempdir::TempDir;
use serde_json::json;

use super::super::super::tests::has;
use super::super::file;
use super::super::tests::{World, HOME, UNSET};
use super::{days_ago, refusal};

const COST: &str = "5 s | 1k in (0k cached) / 0.5k out |";

fn pass(date: &str, subject: &str) -> String {
    let p = json!({"date": date, "check": "escalation-check", "agent": subject, "subject": subject, "segment": 0,
        "wall": "5 s", "tokens": "1k in (0k cached) / 0.5k out"});
    format!("{p}\n")
}

// A repository whose log holds `passes`, T02 of 900-flow open.
fn repo(tag: &str, passes: &str) -> TempDir {
    let dir = TempDir::new(tag);
    crate::held::init(&dir);
    tasks(&dir, "specs/open/features/900-flow", &["T02 two"]);
    put(&dir, ".git/check-passes.jsonl", passes);
    let month = format!("{}/2026-10.md", karo_records::ledger::folder::DIR);
    put(
        &dir,
        &month,
        &karo_records::ledger::folder::head("2026-10", 1),
    );
    dir
}

fn logged(log: &Path) -> String {
    std::fs::read_dir(log)
        .into_iter()
        .flatten()
        .map(|f| std::fs::read_to_string(f.unwrap().path()).unwrap())
        .collect()
}

#[test]
fn an_old_pass_of_the_session_s_stops_its_filing_until_the_same_filing_carries_its_row() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.push_refuses.
    let w = World::new("own-passes-filing", UNSET);
    put(
        &w.root,
        ".git/check-passes.jsonl",
        &pass("2026-11-01", "Judge this draft"),
    );
    let month = format!("{}/2026-10.md", karo_records::ledger::folder::DIR);
    put(
        &w.root,
        &month,
        &karo_records::ledger::folder::head("2026-10", 1),
    );
    tasks(&w.root, HOME, &["T77 filed"]);
    let (head, tip) = (w.rev("HEAD"), w.rev("refs/heads/staging"));
    let said = file(&w.root, "a filing", &[], None);
    assert_eq!(said.code, 2, "{}{}", said.stdout, said.stderr);
    has(&said.stderr, "file-staged: refused - nothing done");
    has(&said.stderr, "Judge this draft");
    assert_eq!(
        (w.rev("HEAD"), w.rev("refs/heads/staging")),
        (head, tip.clone())
    );
    let row = format!(
        "| 2026-11-01 | escalation-check | s | KEEP | - | nothing | - | nothing | {COST}\n"
    );
    put(
        &w.root,
        ".tooling/logs/review-ledger/2026-11.md",
        &format!("## Review checks, measured (feature 294 on)\n\n| date | check | subject | verdict | finding | class | author missed? | acted on | wall | tokens |\n|---|---|---|---|---|---|---|---|---|---|\n{row}"),
    );
    let said = file(&w.root, "a filing", &[], None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert_ne!(w.rev("refs/heads/staging"), tip);
    let filed = git(
        &w.root,
        &[
            "show",
            "refs/heads/staging:.tooling/logs/review-ledger/2026-11.md",
        ],
    );
    has(&filed, COST);
}

#[test]
fn a_recent_pass_and_another_open_task_s_stop_nothing() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only.
    let theirs = "MODE 4: PLAN REVIEW of one task's section - feature 900-flow, task T02 (two)";
    // the day before the wait's end is the first left alone
    let passes = pass(&days_ago(0), "today's")
        + &pass(&days_ago(1), "yesterday's")
        + &pass("2026-11-01", theirs);
    let dir = repo("own-passes-left", &passes);
    let log = dir.join("log");
    assert_eq!(refusal(&dir, "", "", &log), None);
    assert_eq!(logged(&log), "");
    // two days old: refused, and it alone is named, with the write that takes it
    let old = pass(&days_ago(2), "the old one");
    put(&dir, ".git/check-passes.jsonl", &(passes + &old));
    let why = refusal(&dir, "", "", &log).unwrap();
    has(&why, "ledger-owed: 1 check pass(es)");
    has(&why, "the old one");
    has(
        &why,
        &format!("make ledger-owed BEFORE={} WRITE=", days_ago(1)),
    );
    has(&logged(&log), "session-passes-owed");
}

#[test]
fn the_push_s_escape_lets_a_filing_through_with_a_reason_and_is_logged_either_way() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.push_refuses.
    let dir = repo("own-passes-escape", &pass("2026-11-01", "one"));
    let log = dir.join("log");
    has(
        &refusal(&dir, "", "x", &log).unwrap(),
        "LEDGER_ROWS_OK needs a REASON",
    );
    has(&logged(&log), "LEDGER_ROWS_OK-no-reason");
    assert_eq!(refusal(&dir, "", "the transcript is gone", &log), None);
    has(&logged(&log), "ledger-rows-ok");
}

// Its transcripts are those of the home the filing is given, here the test's own: a pass's logged cost is counted again from there.
#[test]
fn a_pass_is_priced_from_the_filing_s_own_home() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.push_refuses.
    let bare = json!({"date": "2026-11-01", "check": "escalation-check", "agent": "own-home", "subject": "one", "segment": 0, "wall": "5 s", "tokens": "1k in (0k cached) / 0.5k out"});
    let dir = repo("own-passes-home", &format!("{bare}\n"));
    let home = super::super::plan_rows::tests::home_of(&dir, "own-home");
    assert!(refusal(&dir, &home, "", &dir.join("log")).is_some());
    let kept = std::fs::read_to_string(
        dir.join(".git")
            .join(karo_gate_review_ledger::reviews::ledger_passes::SETTLED),
    );
    has(&kept.unwrap(), "42 s");
}

#[test]
fn a_paperwork_dispatch_s_tree_is_not_asked() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only.
    let dir = repo("own-passes-paperwork", &pass("2026-11-01", "one"));
    let mark = json!({"dispatch": "spec-cycle", "since": "2026-11-01T00:00:00Z"});
    put(
        &dir,
        &format!(".git/{}", karo_gate_task_base::paperwork_tree::MARK),
        &mark.to_string(),
    );
    assert_eq!(refusal(&dir, "", "", &dir.join("log")), None);
}
