// The GM-review queue's commands on scratch features: every verb, refusal and fault, and the writing of the queue.

use karo_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::super::tests::{dir, put};
use super::py::Raised;
use super::{cli, cli_in, feature, name, num, rows, Ctx, USAGE};
use crate::reviews::closing::ImplCheck;
use crate::Reply;

pub(super) fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

// An implementation check that owes nothing.
#[expect(clippy::unnecessary_wraps, reason = "an `ImplCheck`")]
pub(super) fn nothing(dirs: &[&Path]) -> Result<Vec<Vec<String>>, String> {
    Ok(vec![Vec::new(); dirs.len()])
}

// `make gm-review ...` in `root` with the GM's `words`, at `cols` columns, the closing check's implementation check `impl_check`.
pub(super) fn run_with(
    root: &Path,
    words: &[&str],
    gm_words: &str,
    cols: usize,
    impl_check: ImplCheck,
) -> Reply {
    let width = move |_: usize| cols;
    let ctx = Ctx {
        root,
        impl_check,
        words: gm_words,
        columns: &width,
    };
    cli_in(&args(words), &ctx)
}

pub(super) fn run(root: &Path, words: &[&str]) -> Reply {
    run_with(root, words, "", 100, nothing)
}

pub(super) fn jl(rows: &[Value]) -> String {
    rows.iter().map(|r| r.to_string() + "\n").collect()
}

fn read(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap()
}

// The rows of a feature as written, parsed.
fn written(root: &Path, rel: &str) -> Vec<Value> {
    read(root, rel)
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

#[test]
fn the_usage_and_the_process_entry() {
    let d = dir("gm-usage");
    for words in [
        &[][..],
        &["bogus"],
        &["list", "1", "2"],
        &["explain", "1", "2", "3"],
        &["owed-check", "x"],
    ] {
        let got = run(&d, words);
        assert_eq!(
            (got.code, got.stderr.as_str(), got.stdout.as_str()),
            (2, USAGE, "")
        );
    }
    let got = cli(&args(&["bogus"]), nothing);
    assert_eq!(got.code, 2);
    let empty = run(&d, &["list"]);
    assert_eq!(empty.stdout, "gm-review: nothing waits on the GM\n");
}

#[test]
fn a_feature_by_number_or_name() {
    let d = dir("gm-feature");
    put(&d, "specs/open/features/042-b/x", "");
    put(&d, "specs/open/features/042-a/x", "");
    put(&d, "specs/open/features/043-file", "");
    put(&d, "specs/abc/x", "");
    put(&d, "specs/open/features/x", "");
    assert!(feature(&d, "42").unwrap().ends_with("042-a"));
    assert!(feature(&d, "0042").unwrap().ends_with("042-a"));
    assert!(feature(&d, "open/features/042-b/")
        .unwrap()
        .ends_with("042-b"));
    assert!(feature(&d, "./042-b").unwrap().ends_with("042-b"));
    assert_eq!(name(Path::new("/")), "");
    assert_eq!(name(&d.join("specs/..")), "..");
    // a directory that is no feature's is none either, `specs/` itself (an empty name) among them
    for missing in [
        "43",
        "nope",
        "999",
        "",
        "/",
        ".",
        "abc",
        "open",
        "open/features/042-a/..",
    ] {
        assert_eq!(
            feature(&d, missing).unwrap_err(),
            Raised::Exit(format!("gm-review: no feature {missing}"))
        );
    }
    assert_eq!(
        feature(&d, "\u{b2}").unwrap_err(),
        Raised::Refused("invalid literal for int() with base 10: '\u{b2}'".to_owned())
    );
    assert!(num(&d.join("specs/abc")).is_err());
    let got = run(&d, &["accept", "nope", "f", "two words"]);
    assert_eq!(
        (got.code, got.stderr.as_str()),
        (1, "gm-review: no feature nope\n")
    );
}

// An accepted finding asks the GM nothing: its row stands where a ruling does and opens no box.
// Asserts GM_REVIEW_AFTER_LANDING.rows_by_tool.
// Asserts GM_REVIEW_AFTER_LANDING.box_follows_rows.
#[test]
fn accept_adds_a_row_and_no_box() {
    let d = dir("gm-accept");
    task_files(&d.join("specs/open/features/500-x"), "- [ ] T01 open\n\n\n");
    let got = run(&d, &["accept", "500", "a finding", "one"]);
    assert_eq!(
        got.stderr,
        "gm-review: refused - REASON needs two words or more\n"
    );
    let got = run(&d, &["accept", "500", "a finding", "two words"]);
    assert_eq!(
        got.stdout,
        "accept: recorded with its task, or by its words in rulings/ (it asks the GM nothing)\n"
    );
    let _ = run(&d, &["accept", "500", "a finding", "three more words"]);
    assert!(!d.join("specs/open/features/500-x/tasks.md").exists());
    let rs = written(&d, "specs/open/features/500-x/rulings/a-finding.jsonl");
    assert_eq!(rs.len(), 2);
    assert_eq!(rs[0]["kind"], json!("accepted"));
    assert_eq!(
        rs[0].as_object().unwrap().keys().collect::<Vec<_>>(),
        ["kind", "finding", "why", "utc"]
    );
    // a file where the rulings' folder goes: the append fails
    put(&d, "specs/open/features/503-z/rulings", "");
    let got = run(&d, &["accept", "503", "f", "two words"]);
    let named =
        got.stderr.starts_with("gm-review: refused - ") && got.stderr.contains("rulings/f.jsonl");
    assert!(named, "{}", got.stderr);
}

// Catches a finished feature that waits for the GM closed by his review with its closing check unasked, and a `tasks.md` made for it: no box
// says that he is waited for, the row alone does.
// Asserts GM_REVIEW_AFTER_LANDING.pending_state.
#[test]
fn a_finished_feature_with_no_box_waits_by_its_row_and_its_review_asks_the_closing_check() {
    let d = dir("gm-no-box");
    let at = d.join("specs/open/features/506-y");
    put(&d, "specs/open/features/506-y/spec.md", "# y\n");
    task_files(&at, "- [x] T01 a\n");
    let row = [json!({"kind": "known-drift"})];
    put(&d, "specs/open/features/506-y/gm-review.jsonl", &jl(&row));
    let state = || karo_records::features::state(&at).unwrap();
    assert_eq!(state(), "done - GM review pending");
    let got = run(&d, &["reviewed", "506"]);
    let owes = got.stderr.contains("506-y has no report.md");
    assert!(owes, "{}", got.stderr);
    assert_eq!(state(), "done - GM review pending");
    put(&d, "specs/open/features/506-y/report.md", "r");
    let got = run(&d, &["reviewed", "506"]);
    assert_eq!(got.stdout, "gm-reviewed: 1 row(s) of 506-y reviewed\n");
    assert_eq!(state(), "closed");
    assert!(!at.join("tasks.md").exists());
}

// Seven rows, two reviewed.
fn seven(d: &Path) {
    let row = json!({"kind": "accepted", "finding": "f"});
    let read = json!({"kind": "accepted", "reviewed": "x"});
    let all = [&row, &row, &read, &read, &row, &row, &row].map(Clone::clone);
    put(d, "specs/open/features/520-q/gm-review.jsonl", &jl(&all));
}

// Asserts GM_REVIEW_AFTER_LANDING.review_recorded.
#[test]
fn a_rows_review_alone() {
    let d = dir("gm-reviewed-row");
    seven(&d);
    let got = run_with(&d, &["reviewed-row", "520", "0"], "one", 100, nothing);
    assert_eq!(
        got.stderr,
        "gm-review: refused - WORDS are the GM's own, two words or more\n"
    );
    let got = run(&d, &["reviewed-row", "520", "7"]);
    assert_eq!(
        got.stderr,
        "gm-review: refused - ROW=7: 520-q has rows 0-6\n"
    );
    let got = run(&d, &["reviewed-row", "520", "y"]);
    assert_eq!(
        got.stderr,
        "gm-review: refused - invalid literal for int() with base 10: 'y'\n"
    );
    let got = run_with(
        &d,
        &["reviewed-row", "520", "3"],
        "his own words",
        100,
        nothing,
    );
    assert_eq!(
        got.stdout,
        "gm-reviewed: row 3 of 520-q reviewed; 5 still wait on the GM\n"
    );
    let rs = written(&d, "specs/open/features/520-q/gm-review.jsonl");
    assert_eq!(rs[3]["gm_words"], json!("his own words"));
    assert_ne!(rs[3]["reviewed"], json!("x"));
    let got = run(&d, &["reviewed-row", "520", "0"]);
    assert_eq!(
        got.stdout,
        "gm-reviewed: row 0 of 520-q reviewed; 4 still wait on the GM\n"
    );
    put(
        &d,
        "specs/open/features/522-str/gm-review.jsonl",
        "\"x\"\n{}\n",
    );
    let got = run(&d, &["reviewed-row", "522", "1"]);
    assert_eq!(
        got.stdout,
        "gm-reviewed: row 1 of 522-str reviewed; 1 still wait on the GM\n"
    );
    put(
        &d,
        "specs/open/features/523-null/gm-review.jsonl",
        "{}\nnull\n",
    );
    let got = run(&d, &["reviewed-row", "523", "0"]);
    assert!(
        got.stderr
            .contains("TypeError: argument of type 'NoneType'"),
        "{}",
        got.stderr
    );
}

// Catches a box left open with no row behind it: marking the last row that waits closes the feature as `F=` does, every box of his ticked in
// whatever form it was written, and is refused for what the close owes with the row still waiting.
// Asserts GM_REVIEW_AFTER_LANDING.review_recorded.
// Asserts GM_REVIEW_AFTER_LANDING.box_follows_rows.
#[test]
fn the_last_waiting_row_reviewed_alone_ticks_every_box_of_his() {
    let d = dir("gm-last-row");
    let tasks = "specs/open/features/524-x/tasks.md";
    put(
        &d,
        tasks,
        "- [x] T01 a\n- [ ] GM review (make gm-reviewed F=524)\n- [ ] GM review\n",
    );
    let rows = [
        json!({"finding": "a", "reviewed": "x"}),
        json!({"finding": "b"}),
    ];
    put(&d, "specs/open/features/524-x/gm-review.jsonl", &jl(&rows));
    let got = run(&d, &["reviewed-row", "524", "1"]);
    assert!(
        got.stderr.contains("524-x has no report.md"),
        "{}",
        got.stderr
    );
    assert_eq!(
        written(&d, "specs/open/features/524-x/gm-review.jsonl"),
        rows
    );
    put(&d, "specs/open/features/524-x/report.md", "# r\n");
    let got = run(&d, &["reviewed-row", "524", "1"]);
    assert_eq!(
        got.stdout,
        "gm-reviewed: row 1 of 524-x reviewed; 0 still wait on the GM\n"
    );
    assert!(!read(&d, tasks).contains("- [ ]"));
    let rs = written(&d, "specs/open/features/524-x/gm-review.jsonl");
    assert_eq!(rs[0]["reviewed"], json!("x"));
    assert!(rs[1]["reviewed"].is_string());
}

// An implementation check that owes `another` of each directory.
#[expect(clippy::unnecessary_wraps, reason = "an `ImplCheck`")]
fn another(dirs: &[&Path]) -> Result<Vec<Vec<String>>, String> {
    Ok(vec![vec!["another".to_owned()]; dirs.len()])
}

// An implementation check owed on one question of each directory.
#[expect(clippy::unnecessary_wraps, reason = "an `ImplCheck`")]
fn a_question(dirs: &[&Path]) -> Result<Vec<Vec<String>>, String> {
    let owed = "530-x owes its implementation check (feature 378): 0123: cite it".to_owned();
    Ok(vec![vec![owed]; dirs.len()])
}

// An implementation check that fails.
fn raises(_: &[&Path]) -> Result<Vec<Vec<String>>, String> {
    Err("ValueError: the claims are unreadable".to_owned())
}

// Asserts GM_REVIEW_AFTER_LANDING.review_recorded.
// Asserts GM_REVIEW_AFTER_LANDING.overturn_moves_row.
#[test]
fn the_gm_reviews_a_feature_and_his_box_is_ticked() {
    let d = dir("gm-reviewed");
    put(
        &d,
        "specs/open/features/530-x/gm-review.jsonl",
        &jl(&[
            json!({"kind": "arbiter", "why": "a why", "note": "a note", "trigger": "ask:a"}),
            json!({"kind": "arbiter", "tooling_fix": "the fix", "finding": "f"}),
            json!({"kind": "accepted", "reviewed": null}),
            json!({"kind": "accepted", "why": 5}),
        ]),
    );
    task_files(
        &d.join("specs/open/features/530-x"),
        "- [x] T01\n- [ ] GM review (make gm-reviewed F=530)\n",
    );
    put(&d, "specs/open/features/531-to/x", "");
    let got = run_with(&d, &["reviewed", "530"], "one", 100, nothing);
    assert_eq!(
        got.stderr,
        "gm-review: refused - WORDS are the GM's own, two words or more\n"
    );
    for (o, why) in [
        ("4", "OVERTURN=<row number> needs TO=<an open feature>"),
        ("-1", "OVERTURN=<row number> needs TO=<an open feature>"),
        ("q", "invalid literal for int() with base 10: 'q'"),
    ] {
        let got = run(&d, &["reviewed", "530", o, "531"]);
        assert_eq!(got.stderr, format!("gm-review: refused - {why}\n"));
    }
    let got = run(&d, &["reviewed", "530", "3", "531"]);
    assert!(
        got.stderr.contains("TypeError: sequence item"),
        "{}",
        got.stderr
    );
    let got = run(&d, &["reviewed", "530", "0", "531"]);
    assert_eq!(
        got.stdout,
        "gm-reviewed: row 0 overturned - an open row of 531-to\n"
    );
    let got = run(&d, &["reviewed", "530", "1", "531"]);
    assert_eq!(
        got.stdout,
        "gm-reviewed: row 1 overturned - an open row of 531-to\n"
    );
    let found = written(&d, "specs/open/features/531-to/found.jsonl");
    assert_eq!(
        found[0],
        json!({"check": "gm-review", "file": "530-x", "block": "ask:a", "finding": "overturned by the GM: a why - a note", "status": "open"})
    );
    assert_eq!(found[1]["block"], json!("f"));
    assert_eq!(found[1]["finding"], json!("overturned by the GM: the fix"));
}

// Catches the GM's words left off the row he overturns, whether other rows still wait or it was the last one, and words the row
// already had lost where the overturn brings none.
// Asserts GM_REVIEW_AFTER_LANDING.review_recorded.
#[test]
fn an_overturned_row_keeps_the_gms_words() {
    let d = dir("gm-overturn-words");
    let at = "specs/open/features/530-x/gm-review.jsonl";
    put(
        &d,
        at,
        &jl(&[
            json!({"kind": "accepted", "why": "first"}),
            json!({"kind": "accepted", "why": "second", "gm_words": "said before now"}),
            json!({"kind": "accepted", "why": "third"}),
        ]),
    );
    put(&d, "specs/open/features/531-to/x", "");
    for (row, words) in [
        ("0", "build it after all"),
        ("1", ""),
        ("2", "this one too"),
    ] {
        let got = run_with(&d, &["reviewed", "530", row, "531"], words, 100, nothing);
        assert_eq!((got.code, got.stderr.as_str()), (0, ""));
    }
    let rs = written(&d, at);
    let kept: Vec<&Value> = rs.iter().map(|r| &r["gm_words"]).collect();
    assert_eq!(
        kept,
        ["build it after all", "said before now", "this one too"]
    );
    assert!(rs.iter().all(|r| r["overturned_to"] == json!("531-to")));
}

// Catches a line that does not parse dropped, or moved, when a review writes the file again: by each of the three commands that do.
// Asserts GM_REVIEW_AFTER_LANDING.review_recorded.
#[test]
fn a_line_that_does_not_parse_outlives_every_review() {
    let d = dir("gm-broken-line");
    let at = "specs/open/features/530-x/gm-review.jsonl";
    let bad = "{\"kind\": \"accepted\", \"why\": \"cut sh";
    let row = |why: &str| json!({"kind": "accepted", "why": why}).to_string();
    let text = format!("{}\n{bad}\n{}\n{}\n{bad}", row("a"), row("b"), row("c"));
    put(&d, "specs/open/features/531-to/x", "");
    for (words, marked) in [
        (&["reviewed-row", "530", "1"][..], [false, true, false]),
        (&["reviewed", "530", "1", "531"], [false, true, false]),
        (&["reviewed", "530"], [true, true, true]),
    ] {
        put(&d, at, &text);
        let got = run(&d, words);
        assert_eq!((got.code, got.stderr.as_str()), (0, ""));
        let now = read(&d, at);
        let lines: Vec<&str> = now.lines().collect();
        assert_eq!((lines.len(), lines[1], lines[4]), (5, bad, bad), "{now}");
        for ((i, why), marked) in [(0, "a"), (2, "b"), (3, "c")].into_iter().zip(marked) {
            let r: Value = serde_json::from_str(lines[i]).unwrap();
            assert_eq!(r["why"], json!(why));
            assert_eq!(r.get("reviewed").is_some(), marked, "{now}");
        }
    }
}

// Catches an overturned row written where no open feature carries it: the row's own feature, a closed one, or `specs/` itself.
// Asserts GM_REVIEW_AFTER_LANDING.overturn_moves_row.
#[test]
fn an_overturned_row_goes_only_to_another_open_feature() {
    let d = dir("gm-overturn-to");
    let queue = jl(&[json!({"kind": "accepted", "why": "a why"})]);
    put(&d, "specs/open/features/530-x/gm-review.jsonl", &queue);
    task_files(&d.join("specs/open/features/531-done"), "- [x] T01\n");
    put(
        &d,
        "specs/open/features/532-status/spec.md",
        "**Status**: Done\n",
    );
    let needs = "gm-review: refused - OVERTURN=<row number> needs TO=<an open feature>";
    for (to, said) in [
        ("", format!("{needs}\n")),
        (
            "530",
            format!("{needs}: 530-x is the row's own feature - name another, open one\n"),
        ),
        (
            "531",
            format!("{needs}: 531-done is closed - name another, open one\n"),
        ),
        (
            "532",
            format!("{needs}: 532-status is closed - name another, open one\n"),
        ),
        ("open", "gm-review: no feature open\n".to_owned()),
    ] {
        let got = run(&d, &["reviewed", "530", "0", to]);
        assert_eq!((got.code, got.stderr), (1, said));
    }
    // nothing was written: the row still waits, and no found.jsonl stands
    assert_eq!(read(&d, "specs/open/features/530-x/gm-review.jsonl"), queue);
    for at in [
        "specs",
        "specs/open/features/530-x",
        "specs/open/features/531-done",
        "specs/open/features/532-status",
    ] {
        assert!(!d.join(at).join("found.jsonl").exists(), "{at}");
    }
}

// A check that only compares our page with our code never keeps the box open: a standalone task holds it, written with the close.
// Asserts FEATURE_CLOSES_WITH_REPORT.follow_up_held.
#[test]
fn an_owed_implementation_check_goes_to_a_task_and_the_box_is_ticked() {
    let d = dir("gm-reviewed-follow-up");
    let at = "specs/open/features/530-x";
    let boxed = "- [x] T01\n- [ ] GM review (make gm-reviewed F=530)\n";
    task_files(&d.join(at), boxed);
    put(&d, "specs/open/standalone-tasks/S4.md", "no task\n");
    // another reason refuses still, and files nothing
    let got = run_with(&d, &["reviewed", "530"], "", 100, a_question);
    assert!(
        got.stderr.contains("530-x has no report.md"),
        "{}",
        got.stderr
    );
    assert!(!got.stderr.contains("0123"), "{}", got.stderr);
    assert!(!d.join("specs/open/standalone-tasks/S5.md").exists());
    put(&d, &format!("{at}/report.md"), "r");
    let got = run_with(&d, &["reviewed", "530"], "", 100, a_question);
    assert_eq!(got.stderr, "");
    assert_eq!(got.stdout, "gm-reviewed: S5 filed: it holds the implementation check of 1 question(s) that 530-x closes without\ngm-reviewed: 0 row(s) of 530-x reviewed\n");
    let task = read(&d, "specs/open/standalone-tasks/S5.md");
    let line = "- Holds: `F530 question 0123` - cite it\n";
    assert!(task.contains(line), "{task}");
    assert!(read(&d, &format!("{at}/tasks.md")).contains("- [x] GM review"));
    // held already, it is not filed again
    task_files(&d.join(at), boxed);
    let got = run_with(&d, &["reviewed", "530"], "", 100, a_question);
    assert_eq!(got.stdout, "gm-reviewed: 0 row(s) of 530-x reviewed\n");
}

// Asserts FEATURE_CLOSES_WITH_REPORT.every_route_asks.
#[test]
fn the_closing_check_stands_before_the_gms_last_box() {
    let d = dir("gm-reviewed-close");
    task_files(
        &d.join("specs/open/features/530-x"),
        "- [x] T01\n- [ ] GM review (make gm-reviewed F=530)\n",
    );
    put(&d, "specs/open/features/531-to/x", "");
    // the GM's box the feature's last open one: the closing check is asked, its reasons refuse
    put(
        &d,
        "specs/open/features/530-x/gm-review.jsonl",
        &jl(&[
            json!({"kind": "accepted"}),
            json!({"kind": "accepted", "reviewed": "2026-01-01"}),
        ]),
    );
    let got = run_with(&d, &["reviewed", "530"], "", 100, another);
    assert_eq!(got.stderr, "gm-review: refused - the GM's box closes the feature, and: 530-x has no report.md - `make feature-report F=530 WRITE=1` writes it (FR-009); another\n");
    put(&d, "specs/open/features/530-x/report.md", "r");
    // the implementation check's failure is shown inside gm-review's message
    let got = run_with(&d, &["reviewed", "530"], "", 100, raises).stderr;
    assert!(got.contains("close_check.reasons raised:\nValueError: the claims are unreadable\nimpl_check.missing raised"));
    let got = run_with(&d, &["reviewed", "530"], "his own words", 100, nothing);
    assert_eq!(got.stderr, "");
    assert_eq!(got.stdout, "gm-reviewed: 2 row(s) of 530-x reviewed\n");
    assert_eq!(
        read(&d, "specs/open/features/530-x/tasks.md"),
        "- [x] GM review (make gm-reviewed F=530)\n"
    );
    let rs = written(&d, "specs/open/features/530-x/gm-review.jsonl");
    assert_eq!(rs[0]["gm_words"], json!("his own words"));
    assert_eq!(rs[1], json!({"kind": "accepted", "reviewed": "2026-01-01"}));
    // no tasks.md: the rows are reviewed and nothing is ticked
    let got = run(&d, &["reviewed", "531"]);
    assert_eq!(got.stdout, "gm-reviewed: 0 row(s) of 531-to reviewed\n");
    assert_eq!(read(&d, "specs/open/features/531-to/gm-review.jsonl"), "");
    put(&d, "specs/open/features/532-int/gm-review.jsonl", "7\n");
    assert!(run(&d, &["reviewed", "532"]).stderr.contains("TypeError"));
    put(&d, "specs/open/features/533-l/gm-review.jsonl", "[1]\n");
    assert!(run(&d, &["reviewed", "533"])
        .stderr
        .contains("TypeError: 'dict' object expected"));
    put(
        &d,
        "specs/open/features/534-one/gm-review.jsonl",
        &jl(&[json!({"kind": "accepted"}), json!({"kind": "accepted"})]),
    );
    let got = run(&d, &["reviewed", "534", "0", "531"]);
    assert_eq!(
        got.stdout,
        "gm-reviewed: row 0 overturned - an open row of 531-to\n"
    );
    let got = run(&d, &["reviewed", "534", "1", "531"]);
    assert_eq!(got.stdout, "gm-reviewed: row 1 overturned - an open row of 531-to\ngm-reviewed: 2 row(s) of 534-one reviewed\n");
}

#[test]
fn a_broken_queue_or_ranking_fails_where_the_python_raised() {
    let d = dir("gm-broken");
    let ranking = "specs/open/features/328-match-the-research/audit";
    put(&d, &format!("{ranking}/overrides.json"), "{bad");
    assert!(run(&d, &["list"])
        .stderr
        .starts_with("gm-review: refused - key must be a string"));
    put(&d, &format!("{ranking}/overrides.json"), "[1]");
    assert!(run(&d, &["explain"]).stderr.contains("AttributeError"));
    put(&d, &format!("{ranking}/overrides.json"), "{\"a\": 1}");
    assert!(run(&d, &["list"])
        .stderr
        .contains("AttributeError: 'int' object"));
    put(
        &d,
        &format!("{ranking}/overrides.json"),
        "{\"a\": {\"flag\": \"Held behind x\"}, \"b\": {\"flag\": \"Held behind y\"}}",
    );
    put(&d, &format!("{ranking}/waves.json"), "3");
    assert!(run(&d, &["list"])
        .stderr
        .contains("TypeError: argument of type 'int'"));
    put(&d, &format!("{ranking}/waves.json"), "[\"a\"]");
    let got = run(&d, &["list"]);
    assert!(
        got.stdout.contains("* b\n") && !got.stdout.contains("* a\n"),
        "{}",
        got.stdout
    );
    // a feature with no dash in its name, a time that is no string, an agent file that is no UTF-8
    put(
        &d,
        "specs/open/features/600/gm-review.jsonl",
        &jl(&[json!({"kind": "accepted"})]),
    );
    assert!(run(&d, &["list"]).stderr.contains("IndexError"));
    put(
        &d,
        "specs/open/features/601-t/gm-review.jsonl",
        &jl(&[json!({"kind": "arbiter", "trigger": "round:bad|q:0001", "utc": 3})]),
    );
    assert!(run(&d, &["explain", "601"])
        .stderr
        .contains("TypeError: cannot slice 3"));
    put(
        &d,
        "specs/open/features/601-t/gm-review.jsonl",
        &jl(&[json!({"kind": "arbiter", "trigger": "round:bad|q:0001"})]),
    );
    std::fs::create_dir_all(d.join(".claude/agents")).unwrap();
    std::fs::write(d.join(".claude/agents/bad.md"), b"\xff").unwrap();
    assert!(run(&d, &["explain", "601"])
        .stderr
        .contains("invalid start byte"));
    put(&d, "specs/open/features/601-t/arbiter.jsonl", "[1]\n");
    assert!(run(&d, &["explain", "601"])
        .stderr
        .contains("AttributeError: 'list'"));
    put(&d, "specs/open/features/601-t/arbiter.jsonl", "{}\n{}\n");
    put(&d, "specs/open/features/602-l/gm-review.jsonl", "[2]\n");
    assert!(run(&d, &["explain", "602"])
        .stderr
        .contains("AttributeError: 'list'"));
    assert!(run(&d, &["list", "602"])
        .stderr
        .contains("AttributeError: 'list'"));
    put(
        &d,
        "specs/open/features/603-r/gm-review.jsonl",
        &jl(&[json!({"kind": "accepted"})]),
    );
    assert!(run(&d, &["explain", "603", "9"])
        .stdout
        .starts_with("gm-review: no open row 9 in 603-r"));
}

#[test]
fn a_queue_with_no_ranking_and_nothing_for_the_gm() {
    let d = dir("gm-no-ranking");
    put(
        &d,
        "specs/open/features/610-a/gm-review.jsonl",
        &jl(&[json!({"kind": "accepted", "finding": "f", "why": "w"})]),
    );
    let got = run(&d, &["list"]);
    assert!(got.stdout.starts_with("GM REVIEW - 0 decision(s) for the GM, 0 question(s) owed escalation-check, 0 waiting on other work, 1 landed row(s) to review in 1 feature(s)\n\nTO REVIEW"), "{}", got.stdout);
    let got = run(&d, &["explain"]);
    assert_eq!(got.stdout, "WHAT NEEDS YOUR DECISION: nothing - no question kept for you and no fix declined to you\n\nThe other 1 row(s) are decisions already made that you may overturn; nothing waits on them. Each in\nfull: make gm-review F=NNN EXPLAIN=1 [ROW=n].\n");
}

// An open task that is a file of its own is a task left, so the GM's box in tasks.md is not the feature's last open one
// and no closing check is asked. The box is ticked in tasks.md, where it stays.
// Asserts FEATURE_CLOSES_WITH_REPORT.every_route_asks.
#[test]
fn an_open_task_file_keeps_the_gms_box_from_closing_the_feature() {
    let d = dir("gm-reviewed-parts");
    task_files(
        &d.join("specs/open/features/530-x"),
        "# Tasks\n\n- [x] T02\n- [ ] GM review (make gm-reviewed F=530)\n",
    );
    put(
        &d,
        "specs/open/features/530-x/tasks/F530.T01.md",
        "---\nid: F530.T01\ntitle: still open\ntype: Lane\n---\n",
    );
    put(&d, "specs/open/features/531-to/x", "");
    put(
        &d,
        "specs/open/features/530-x/gm-review.jsonl",
        &jl(&[json!({"kind": "accepted"})]),
    );
    let got = run_with(&d, &["reviewed", "530"], "", 100, another);
    assert_eq!(got.code, 0, "{}", got.stderr);
    assert!(read(&d, "specs/open/features/530-x/tasks.md")
        .contains("- [x] GM review (make gm-reviewed F=530)\n"));
}

// Catches a feature path joined unlike `pathlib`: its `.` parts dropped and an absolute path replacing the base.
#[test]
fn a_feature_path_joins_as_pathlib_joins_it() {
    let base = Path::new("/r/specs");
    assert_eq!(
        super::py_join(base, "./470-x/"),
        PathBuf::from("/r/specs/470-x")
    );
    assert_eq!(
        super::py_join(base, "/abs/470-x"),
        PathBuf::from("/abs/470-x")
    );
}

// Catches a row in the standalone tasks' home that the GM's queue does not show, or that its lack of a number makes a failure.
#[test]
fn the_standalone_tasks_rows_are_listed_and_reviewed() {
    let d = dir("gm-review-standalone");
    let rows = "specs/open/standalone-tasks/gm-review.jsonl";
    put(
        &d,
        rows,
        &jl(&[json!({"kind": "known-drift", "claim": "a#b", "task": "S2", "finding": "departs"})]),
    );
    let listed = run(&d, &["list"]);
    assert_eq!(listed.code, 0, "{}", listed.stderr);
    assert!(listed.stdout.contains("standalone"), "{}", listed.stdout);
    let got = run(&d, &["reviewed", "standalone"]);
    assert_eq!(got.code, 0, "{}", got.stderr);
    assert!(read(&d, rows).contains("reviewed"), "{}", got.stdout);
}
