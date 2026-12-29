// A pass's rows: by hand, filled from the reply, and a plan review's from its record.

use std::path::Path;

use serde_json::json;

use super::super::super::tests::put;
use super::super::settle::Transcripts;
use super::super::tests::{as_pass, pass, transcript, world};
use super::{filled_row, in_the_record, plan_review_rows, row_for, session_of, Pass};

fn one(line: &str) -> Pass {
    as_pass(line)
}

#[test]
fn the_row_by_hand_fills_what_was_measured() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let mut p = one(&pass("c", "a", "", &json!({})));
    p.remove("date");
    assert_eq!(
        row_for(&p),
        "| ? | c | ? | ? | ? | ? | ? | ? | 5 s | 1k in (0k cached) / 0.5k out |"
    );
}

#[test]
fn a_filled_row_reads_the_agents_reply() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    // Asserts HOUSE_STYLE_CORRECTED.tool_writes_corrected.
    let (_d, env) = world("rows-filled", &[]);
    let root = Path::new(&env.home).join(".claude/projects");
    let reply = "\n# Heading\n```python\n  - **the caption sits wrong** -\nmore";
    put(
        &root,
        "p/s/subagents/agent-r.jsonl",
        &transcript(&json!("go"), reply),
    );
    let long = "y".repeat(130);
    put(
        &root,
        "p/s/subagents/agent-long.jsonl",
        &transcript(&json!("go"), &format!("{long}\n")),
    );
    put(
        &root,
        "p/s/subagents/agent-dash.jsonl",
        &transcript(&json!("go"), "---"),
    );
    let row = filled_row(
        &one(&pass("c", "r", &"s".repeat(90), &json!({}))),
        "here",
        &mut Transcripts::new(&root),
        &root,
    )
    .unwrap();
    assert!(row.starts_with(&format!(
        "| 2026-11-01 | c | {} | see reply | the caption sits wrong | judgment |",
        "s".repeat(80)
    )));
    let row = filled_row(
        &one(&pass("c", "long", "", &json!({}))),
        "here",
        &mut Transcripts::new(&root),
        &root,
    )
    .unwrap();
    assert!(row.contains(&format!(
        "| ? | see reply | {} | judgment |",
        "y".repeat(110)
    )));
    let row = filled_row(
        &one(&pass("c", "dash", "", &json!({}))),
        "here",
        &mut Transcripts::new(&root),
        &root,
    )
    .unwrap();
    assert!(row.contains("| see reply | - |"));
    // the reply's first line in the house style, a quotation held: the ledger is Markdown, so straight quotes hold too
    let brit = format!("behavio{}", "ur");
    put(
        &root,
        "p/s/subagents/agent-brit.jsonl",
        &transcript(
            &json!("go"),
            &format!("the {brit} \u{2013} off, \u{201c}{brit}\u{201d} and \"{brit}\" held\n"),
        ),
    );
    let row = filled_row(
        &one(&pass("c", "brit", "", &json!({}))),
        "here",
        &mut Transcripts::new(&root),
        &root,
    )
    .unwrap();
    let want = format!(
        "| see reply | the behavior - off, \u{201c}{brit}\u{201d} and \"{brit}\" held | judgment |"
    );
    assert!(row.contains(&want));
    let mut p = one(&pass("c", "", "", &json!({})));
    p.remove("check");
    assert!(filled_row(&p, "here", &mut Transcripts::new(&root), &root)
        .unwrap_err()
        .contains("KeyError"));
    assert_eq!(
        session_of(
            &one(&pass("c", "r", "", &json!({}))),
            &mut Transcripts::new(&root)
        ),
        "s"
    );
    assert_eq!(
        session_of(
            &one(&pass("c", "", "", &json!({}))),
            &mut Transcripts::new(&root)
        ),
        ""
    );
}

// Only a plan review's row takes its tasks' cell: another spec-fidelity pass naming a feature and a task, and a plan review naming
// no task and no bundle, keep the subject's head.
#[test]
fn a_pass_that_is_no_task_s_plan_review_keeps_its_subject() {
    let (_d, env) = world("rows-no-plan", &[]);
    let root = Path::new(&env.home).join(".claude/projects");
    for subject in [
        "MODE 2 of feature 449-x, task T6",
        "MODE 4: PLAN REVIEW of feature 449-x blocks",
    ] {
        let p = one(&pass("spec-fidelity", "", subject, &json!({})));
        let row = filled_row(&p, "here", &mut Transcripts::new(&root), &env.cwd).unwrap();
        assert!(row.contains(&format!("| {subject} |")), "{row}");
    }
}

// A review dispatched before its task moved (`make task-move`) names the old slug, whose directory is gone; its record answers from
// the successor, under the new id.
#[test]
fn a_moved_task_s_review_is_found_in_its_successor_s_record() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let (_d, env) = world("rows-moved", &[]);
    let repo = env.cwd.clone();
    let mut p = one(&pass(
        "spec-fidelity",
        "zz",
        "MODE 4: PLAN REVIEW of feature 900-flow task T01",
        &json!({}),
    ));
    p.insert("date".to_owned(), json!("2026-12-18"));
    karo_records::features::testkit::review(
        &repo.join("specs/open/features/901-flow-2"),
        r#"{"tasks": {"T02": {"reviewed": "2026-12-18"}}}"#,
    );
    put(
        &repo,
        "specs/task-map.tsv",
        "900 T01\t901 T02\t2026-12-18\n",
    );
    assert!(in_the_record(&p, &repo).unwrap());
}

#[test]
fn a_plan_reviews_record_answers_by_task_or_block() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let (_d, env) = world("rows-record", &[]);
    let repo = env.cwd.clone();
    let p = |subject: &str, date: Option<&str>| {
        let mut m = one(&pass("spec-fidelity", "zz", subject, &json!({})));
        match date {
            Some(d) => m.insert("date".to_owned(), json!(d)),
            None => m.remove("date"),
        };
        m
    };
    let task = "MODE 4: PLAN REVIEW of feature 449-x task T6";
    let blocks = "MODE 4: PLAN REVIEW of feature 449-x blocks";
    assert!(in_the_record(&p(task, Some("2026-11-01")), &repo).unwrap());
    assert!(!in_the_record(&p(task, Some("2026-11-09")), &repo).unwrap());
    assert!(in_the_record(&p(blocks, Some("2026-11-02")), &repo).unwrap());
    assert!(!in_the_record(&p("no feature named", None), &repo).unwrap());
    assert!(!in_the_record(&p("feature 449-none task T1", None), &repo).unwrap());
    let unknown = "MODE 4: PLAN REVIEW of feature 449-x task T9";
    assert!(!in_the_record(&p(unknown, Some("2026-11-01")), &repo).unwrap());
    // a closed task's verdict in the review's archived parts answers too
    let part = "plan-review/001-T9-T9.json";
    let index = json!({"parts": {"plan-review.json": [part]}, "tasks": {"plan-review.json": {"T9": [part]}}});
    put(
        &repo,
        "specs/open/features/449-x/archive/index.json",
        &index.to_string(),
    );
    put(
        &repo,
        &format!("specs/open/features/449-x/archive/{part}"),
        r#"{"tasks": {"T9": {"reviewed": "2026-11-01"}}}"#,
    );
    assert!(in_the_record(&p(unknown, Some("2026-11-01")), &repo).unwrap());
    let record = |text: &str| {
        karo_records::features::testkit::review(&repo.join("specs/open/features/449-x"), text)
    };
    record("{");
    assert!(!in_the_record(&p(task, None), &repo).unwrap());
    record("[1]");
    assert!(in_the_record(&p(task, None), &repo).is_err());
    record(r#"{"tasks": {"T6": null}}"#);
    assert!(in_the_record(&p(task, None), &repo).is_err());
    record(r#"{"tasks": {"T6": {"reviewed": null}}}"#);
    assert!(in_the_record(&p(task, None), &repo).unwrap());
    assert!(!in_the_record(&p(task, Some("2026-11-01")), &repo).unwrap());
    record(r#"{"tasks": [], "blocks": [1]}"#);
    assert!(in_the_record(&p(blocks, None), &repo).is_err());
    assert!(plan_review_rows(&[p(blocks, None)], &mut Transcripts::new(&repo), &repo).is_err());
    record(r#"{"blocks": {}}"#);
    assert!(!in_the_record(&p(blocks, None), &repo).unwrap());
}

// A plan review's record named after a line of many `recorded` words. Both patterns are searched under `fancy_regex`'s default limit of
// a million steps, which `karo_text::regex` lifts, so the test counts steps and waits on no clock: `each`, which tries every such word
// to its line's end, meets the limit, and `PLAN_RECORDED`, which starts at the line's first, answers.
#[test]
fn a_plan_record_after_many_recordeds_is_seen_in_linear_time() {
    let reply = format!(
        "{}\nI ran make plan-verdict and it stored the verdict",
        "recorded x ".repeat(3_000)
    );
    let search = |pattern: &str| {
        let mut b = karo_text::regex::builder(pattern);
        b.backtrack_limit(1_000_000)
            .build()
            .unwrap()
            .is_match(&reply)
    };
    let each = r"make plan-verdict\b[^\n]*\b(?:recorded|stored)\b|\b(?:recorded|stored)\b[^\n]*make plan-verdict\b";
    assert!(search(each).is_err());
    assert_eq!(search(super::PLAN_RECORDED.as_str()).ok(), Some(true));
}

// A check's row says `nothing` where the check found nothing and never where it counted findings, whatever verdict word it quotes.
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.row_from_reply
// Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
#[test]
fn a_counted_reply_s_row_is_its_counts() {
    let (_d, env) = world("rows-counted", &[]);
    let root = Path::new(&env.home).join(".claude/projects");
    for (agent, reply, want) in [
        (
            "format",
            "BUNDLE: b\nprocess-format: X - 4 finding(s)\nWORDS: \"a FAITHFUL spec\"",
            "| findings | BUNDLE: b | judgment |",
        ),
        (
            "drift",
            "process-drift: 2 claims - IN-STEP 2\nVERDICT k IN-STEP - BLOCKED is said",
            "| clean | process-drift: 2 claims - IN-STEP 2 | nothing |",
        ),
        (
            "wrong",
            "**No verdict: not mine to review.** Do not count this as `FAITHFUL`.",
            "| no verdict | No verdict: not mine to review.** Do not count this as `FAITHFUL`. | nothing |",
        ),
    ] {
        put(
            &root,
            &format!("p/s/subagents/agent-{agent}.jsonl"),
            &transcript(&json!("go"), reply),
        );
        let p = one(&pass("c", agent, "", &json!({})));
        let row = filled_row(&p, "here", &mut Transcripts::new(&root), &root).unwrap();
        assert!(row.contains(want), "{row}");
    }
}

// A check-wave unit whose run returned text, not structured output: the journal's result is its reply, the subject its place, and
// its session the directory above `subagents/workflows/<run>/`. A journal with no result for the agent leaves the reply empty.
#[test]
fn a_wave_unit_s_text_result_is_its_reply() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let (_d, env) = world("rows-wave", &[]);
    let root = Path::new(&env.home).join(".claude/projects");
    let journal = [
        json!({"type": "result", "agentId": "w9", "result": "PASS - all fine"}),
        json!({"type": "result", "agentId": "other", "result": "x"}),
    ];
    let body = journal
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    put(&root, "p/s9/subagents/workflows/wf_z/journal.jsonl", &body);
    put(
        &root,
        "p/s9/subagents/workflows/wf_z/agent-w9.jsonl",
        &transcript(&json!("go"), ""),
    );
    put(
        &root,
        "p/s9/subagents/workflows/wf_y/journal.jsonl",
        "{\"type\": \"launched\"}",
    );
    put(
        &root,
        "p/s9/subagents/workflows/wf_y/agent-w8.jsonl",
        &transcript(&json!("go"), ""),
    );
    let p = one(&pass("c", "w9", "subj", &json!({})));
    let session = session_of(&p, &mut Transcripts::new(&root));
    assert_eq!(session, "s9");
    let row = filled_row(&p, "here", &mut Transcripts::new(&root), &root).unwrap();
    let starts = row.starts_with("| 2026-11-01 | c | subj | PASS | PASS - all fine | nothing |");
    assert!(starts, "{row}");
    let none = filled_row(
        &one(&pass("c", "w8", "subj", &json!({}))),
        "here",
        &mut Transcripts::new(&root),
        &root,
    )
    .unwrap();
    let empty = none.contains("| subj | see reply | - | judgment |");
    assert!(empty, "{none}");
    // a structured result with no `text`: the result itself is the reply, its label the place
    let bare = json!({"type": "result", "agentId": "w7", "result": {"label": "unit-7", "verdict": "PASS"}});
    put(
        &root,
        "p/s9/subagents/workflows/wf_x/journal.jsonl",
        &bare.to_string(),
    );
    put(
        &root,
        "p/s9/subagents/workflows/wf_x/agent-w7.jsonl",
        &transcript(&json!("go"), ""),
    );
    let seven = filled_row(
        &one(&pass("c", "w7", "subj", &json!({}))),
        "here",
        &mut Transcripts::new(&root),
        &root,
    )
    .unwrap();
    let whole =
        seven.contains("| unit-7 | PASS | {\"label\":\"unit-7\",\"verdict\":\"PASS\"} | nothing |");
    assert!(whole, "{seven}");
    let nobody = session_of(
        &one(&pass("c", "", "subj", &json!({}))),
        &mut Transcripts::new(&root),
    );
    assert_eq!(nobody, "");
}
