// The calibration's figures from fixture records: a capped round by its ruling and an overturn only where the ruling's `reviewer` says
// so; a wording-only fix and a regression mark each counted to their reviewer; a pass read from its rows' classes; what the records
// cannot say printed as such; and the command line.

use super::super::tests::{dir, put};
use super::{cli, figures, read, report, wording, Figures, Reading};
use karo_gate_core::ci::fixtures::task_files;

const HEAD: &str = "## Review checks, measured (feature 294 on)\n\n| date | check | subject | verdict | finding | class | author missed? | acted on | wall | tokens |\n|---|---|---|---|---|---|---|---|---|---|\n";
// A table above the measured one: its header and rule are no rows, and its two data rows are counted but never read.
const OLD: &str = "## Before feature 294\n\n| date | check | verdict |\n|---|---|---|\n| 2026-09-01 | quote-check | PASS |\n| 2026-09-02 | glyph-check | PASS |\n";
const COST: &str = "10 s | 1k in (0k cached) / 1k out |";

fn row(date: &str, check: &str, subject: &str, finding: &str, class: &str, acted: &str) -> String {
    format!("| {date} | {check} | {subject} | X | {finding} | {class} | - | {acted} | {COST}\n")
}

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

// The fixture ledger's rows: spec-fidelity's two capped rounds and its pass, quote-check's four findings and glyph-check's three
// passes.
fn ledger() -> String {
    [
        row(
            "2026-12-01",
            "spec-fidelity",
            "470 plan",
            "D3 unsound",
            "judgment",
            "applied or filed as x",
        ),
        row(
            "2026-12-01",
            "spec-fidelity",
            "470 plan",
            "D4 unsound",
            "judgment",
            "applied or filed as x",
        ),
        row(
            "2026-12-02",
            "spec-fidelity",
            "470 plan again",
            "-",
            "nothing",
            "-",
        ),
        row(
            "2026-12-01",
            "quote-check",
            "q:0104",
            "a comma",
            "paperwork",
            "reworded",
        ),
        row(
            "2026-12-01",
            "quote-check",
            "q:0105",
            "a title",
            "paperwork",
            "applied or filed as y",
        ),
        row(
            "2026-12-01",
            "quote-check",
            "q:0106",
            "a gloss",
            "paperwork",
            "declined: the source's own",
        ),
        row(
            "2026-12-01",
            "quote-check",
            "q:0107",
            "a figure",
            "judgment",
            "fixed",
        ),
        row(
            "2026-12-03",
            "glyph-check",
            "470 T5's well",
            "-",
            "nothing",
            "-",
        ),
        row(
            "2026-12-03",
            "glyph-check",
            "470 T6's kiln",
            "-",
            "nothing",
            "-",
        ),
        row(
            "2026-12-04",
            "glyph-check",
            "commit 3f2a9c1d's privy",
            "-",
            "nothing",
            "-",
        ),
    ]
    .concat()
}

// A clone holding the three fixtures: spec-fidelity's capped rounds the arbiter ruled, quote-check's wording-only fix, and
// glyph-check's pass of 470 T5 that a later task line marks a regression.
fn clone(name: &str) -> karo_os::tempdir::Held<std::path::PathBuf> {
    let d = dir(name);
    let ledger = ledger();
    // a repeat of one finding, as two trees' writers left it, is read once
    let repeat = row(
        "2026-12-01",
        "quote-check",
        "q:0104",
        "a comma",
        "paperwork",
        "reworded again",
    );
    put(
        &d,
        ".tooling/logs/review-ledger/2026-11.md",
        &format!("# ledger\n\n{OLD}\n{HEAD}{ledger}{repeat}\n## after\n"),
    );
    put(
        &d,
        "specs/open/features/470-x/arbiter.jsonl",
        "{\"trigger\": \"round:spec-fidelity|plan@3\", \"kind\": \"round\", \"unit\": \"spec-fidelity|plan\", \"ruling\": \"accept\"}\n\
         {\"trigger\": \"round:spec-fidelity|plan@4\", \"kind\": \"round\", \"unit\": \"\", \"ruling\": \"continue\"}\n\
         {\"trigger\": \"ask:470-close\", \"kind\": \"ask\", \"unit\": \"\", \"ruling\": \"accept\"}\n\
         {\"fix_of\": \"round:quote-check|q:0104@3\", \"status\": \"done\"}\n\
         not json\n\n",
    );
    put(
        &d,
        "specs/open/features/471-y/arbiter.jsonl",
        "{\"trigger\": \"round:quote-check|q:0104@3\", \"kind\": \"round\", \"ruling\": \"accept\"}\n",
    );
    task_files(
        &d.join("specs/open/features/471-y"),
        "# tasks\n- [ ] T1 [bugfix] [regresses: 470 T5] the well moved\n\
         - [ ] T2 [regresses: 3f2a9c1d4e] the privy\n\
         - [ ] T3 [regresses: T9] nobody reviewed it\n\
         - [ ] T4 [regresses: soon] unreadable\n\
         - [ ] T5 an ordinary line\n",
    );
    put(
        &d,
        "specs/open/features/470-x/tasks-done.md",
        "- [X] T7 [regresses: 470 T50] not T5\n",
    );
    d
}

// Each fixture counted to its reviewer: wording-only fixes, capped rounds by their ruling, regression marks tied to a passing run.
// Asserts REVIEWER_CALIBRATION.too_harsh and REVIEWER_CALIBRATION.too_lenient.
#[test]
fn each_fixture_is_counted_to_its_reviewer() {
    let d = clone("calibration-fixtures");
    let c = read(&d).unwrap();
    let spec = &c.by["spec-fidelity"];
    assert_eq!(
        (
            spec.runs,
            spec.passes,
            spec.findings,
            spec.rounds,
            spec.accepts,
            spec.continues
        ),
        (2, 1, 2, 2, 1, 1)
    );
    let quote = &c.by["quote-check"];
    assert_eq!(
        (
            quote.runs,
            quote.findings,
            quote.wording,
            quote.wording_unsure,
            quote.accepts
        ),
        (4, 4, 1, 1, 1)
    );
    let glyph = &c.by["glyph-check"];
    assert_eq!((glyph.runs, glyph.passes), (3, 3));
    assert_eq!(
        glyph.regressions,
        ["471 T1 (470 T5)", "471 T2 (3f2a9c1d4e)"]
    );
    assert_eq!((c.marks, c.asks), (5, 1));
    assert_eq!(c.untied, ["470 T7 (470 T50)", "471 T3 (471 T9)"]);
    assert_eq!(c.unread, ["471 T4"]);
}

// Catches a ruling filed with the standalone tasks left out of its reviewer's count.
// Asserts REVIEWER_CALIBRATION.too_harsh.
#[test]
fn a_ruling_filed_with_the_standalone_tasks_is_counted() {
    let d = clone("calibration-alone");
    put(
        &d,
        "specs/open/standalone-tasks/arbiter.jsonl",
        "{\"trigger\": \"round:quote-check|q:0105@3\", \"kind\": \"round\", \"ruling\": \"accept\"}\n",
    );
    assert_eq!(read(&d).unwrap().by["quote-check"].accepts, 2);
}

// Catches a mark missed because its task's line left `tasks.md` and `tasks-done.md` (rolled over into the archive's parts, or filed as a
// task of no feature), as 483 T26's was, and a tag that a title only quotes counted as a mark, as 490 T52's placeholder was.
// Asserts REVIEWER_CALIBRATION.too_lenient.
#[test]
fn a_mark_is_read_wherever_its_task_stands_and_a_quoted_tag_is_none() {
    let d = clone("calibration-archived");
    let archive = "specs/closed/features/472-z/archive";
    put(
        &d,
        &format!("{archive}/index.json"),
        "{\"parts\": {\"tasks-done.md\": [\"tasks-done/1-T26-T27.md\"]}}",
    );
    put(
        &d,
        &format!("{archive}/tasks-done/1-T26-T27.md"),
        "- [x] T26 [blocking] [regresses: 470 T5] rolled over\n\
         - [x] T27 [kind: docs/tooling] The [regresses: <ref>] tag has no ident\n\
         - [x] T28 [regresses: S9] a feature's task that names a standalone one\n",
    );
    let task = |title: &str, id: &str| {
        format!("---\nid: {id}\ntitle: {title}\ntouches: none\nregresses: 470 T5\nkind: local/tooling\nresearch: rendering\ntype: Review\n---\n")
    };
    put(
        &d,
        "specs/open/standalone-tasks/S3.md",
        &task("an open one", "S3"),
    );
    put(
        &d,
        "specs/closed/standalone-tasks/S4.md",
        &task("a closed one", "S4"),
    );
    let c = read(&d).unwrap();
    let mut tied = c.by["glyph-check"].regressions.clone();
    tied.sort();
    assert_eq!(
        tied,
        [
            "471 T1 (470 T5)",
            "471 T2 (3f2a9c1d4e)",
            "472 T26 (470 T5)",
            "standalone S3 (470 T5)",
            "standalone S4 (470 T5)"
        ]
    );
    assert_eq!(
        c.untied,
        [
            "470 T7 (470 T50)",
            "471 T3 (471 T9)",
            "472 T28 (standalone S9)"
        ]
    );
    assert_eq!((c.marks, c.unread), (9, vec!["471 T4".to_owned()]));
}

// Two real rulings (guest-quarters' capped rounds), each an `accept` that upheld its reviewer: one's last round came back
// clean, the other's edits were applied and the rest filed. Closing a unit is not overturning its reviewer, and these carry no
// `reviewer` field, so each is counted silent and never as an overturn.
const UPHELD: &str = include_str!("upheld.jsonl");

// Asserts REVIEWER_CALIBRATION.too_harsh.
#[test]
fn an_accept_that_upheld_its_reviewer_is_not_an_overturn() {
    let d = ledger_of("calibration-upheld");
    put(&d, "specs/open/features/343-x/arbiter.jsonl", UPHELD);
    let c = read(&d).unwrap();
    let v = figures(&c);
    for check in ["modal-depiction", "modal-form"] {
        let f = &c.by[check];
        let got = (
            check,
            f.runs,
            f.rounds,
            f.reading(),
            &v["reviewers"][check]["overturned"],
        );
        assert_eq!(got, (check, 20, 1, Reading::Within, &serde_json::json!(0)));
    }
    assert_eq!(v["silent_accepts"], 2);
    assert_eq!(v["above_table"], 0);
}

// The overturn share is read from the rulings' `reviewer` field alone, over the rulings that carry it, and past `HARSH_OVERTURNED` it
// reads as too harsh.
// Asserts REVIEWER_CALIBRATION.too_harsh and REVIEWER_CALIBRATION.unread_said.
#[test]
fn a_ruling_that_says_its_reviewer_was_overturned_is_counted() {
    let d = ledger_of("calibration-overturned");
    put(
        &d,
        "specs/open/features/480-x/arbiter.jsonl",
        "{\"trigger\": \"round:modal-form|modal:sheet/pond@3\", \"kind\": \"round\", \"unit\": \"modal-form|modal:sheet/pond\", \"ruling\": \"accept\", \"reviewer\": \"overturned\"}\n\
         {\"trigger\": \"round:modal-form|modal:sheet/well@3\", \"kind\": \"round\", \"unit\": \"modal-form|modal:sheet/well\", \"ruling\": \"accept\", \"reviewer\": \"upheld\"}\n\
         {\"trigger\": \"round:modal-form|modal:sheet/gate@3\", \"kind\": \"round\", \"unit\": \"modal-form|modal:sheet/gate\", \"ruling\": \"accept\"}\n\
         {\"trigger\": \"round:modal-depiction|modal:sheet/pond@3\", \"kind\": \"round\", \"unit\": \"modal-depiction|modal:sheet/pond\", \"ruling\": \"accept\", \"reviewer\": \"upheld\"}\n",
    );
    let c = read(&d).unwrap();
    let form = &c.by["modal-form"];
    assert_eq!(
        (
            form.rounds,
            form.accepts,
            form.upheld,
            form.overturned,
            c.silent
        ),
        (3, 3, 1, 1, 1)
    );
    assert_eq!(form.reading(), Reading::Harsh);
    assert_eq!(c.by["modal-depiction"].reading(), Reading::Within);
    let v = figures(&c);
    assert_eq!(
        (
            &v["reviewers"]["modal-form"]["overturned"],
            &v["reviewers"]["modal-form"]["upheld"]
        ),
        (&serde_json::json!(1), &serde_json::json!(1))
    );
    let out = report(&c);
    let line = "\nmodal-form | 20 | 0.000 | 20 | 0 | 3: 3 / 0 / 0 | 1 of 2 | 0 | too harsh\n";
    assert!(out.contains(line));
    assert!(out.contains(
        "- an arbiter overturn of 1 capped-round accept(s) whose ruling's `reviewer` says neither"
    ));
}

// A ledger of 20 rows each for modal-depiction and modal-form, every one a finding fixed.
fn ledger_of(name: &str) -> karo_os::tempdir::Held<std::path::PathBuf> {
    let d = dir(name);
    let ledger: String = ["modal-depiction", "modal-form"]
        .iter()
        .flat_map(|check| {
            (1..=20).map(move |n| {
                row(
                    "2026-10-11",
                    check,
                    &format!("m{n}"),
                    "a gap",
                    "judgment",
                    "fixed",
                )
            })
        })
        .collect();
    put(
        &d,
        ".tooling/logs/review-ledger/2026-11.md",
        &format!("{HEAD}{ledger}"),
    );
    d
}

// A paperwork finding is a wording-only fix by its `acted on` words, unsure where they are the line `applied or filed as ...`, which
// does not say which of the two was done.
// Asserts REVIEWER_CALIBRATION.too_harsh.
#[test]
fn a_paperwork_finding_is_a_wording_fix_by_its_acted_on() {
    assert_eq!(wording("paperwork", "reworded"), Some(Some(true)));
    assert_eq!(
        wording("paperwork", "Fixed: two EDITs applied"),
        Some(Some(true))
    );
    assert_eq!(wording("paperwork", "applied or filed as z"), Some(None));
    assert_eq!(wording("paperwork", "declined"), Some(Some(false)));
    assert_eq!(wording("judgment", "fixed"), None);
}

// Each reading from its GUESS lines: too few runs, within, too harsh, too lenient and both.
// Asserts REVIEWER_CALIBRATION.min_runs, REVIEWER_CALIBRATION.too_harsh and REVIEWER_CALIBRATION.too_lenient.
#[test]
fn the_reading_follows_the_guessed_lines() {
    let f = |runs, passes, findings, wording, accepts, regressions: usize| Figures {
        runs,
        passes,
        findings,
        wording,
        accepts,
        regressions: vec![String::new(); regressions],
        ..Figures::default()
    };
    assert_eq!(f(19, 19, 0, 0, 5, 3).reading(), Reading::TooFew);
    assert_eq!(f(100, 50, 50, 0, 0, 0).reading(), Reading::Within);
    // accepts alone read as within, however many
    assert_eq!(f(100, 50, 50, 0, 60, 0).reading(), Reading::Within);
    assert_eq!(f(100, 50, 50, 26, 0, 0).reading(), Reading::Harsh);
    assert_eq!(f(100, 95, 5, 0, 0, 0).reading(), Reading::Within);
    assert_eq!(f(100, 95, 5, 0, 0, 1).reading(), Reading::Lenient);
    assert_eq!(f(100, 95, 5, 5, 0, 1).reading(), Reading::Both);
}

// The table, and what the records cannot give printed with its count.
// Asserts REVIEWER_CALIBRATION.unread_said.
#[test]
fn the_report_names_what_the_records_cannot_give() {
    let d = clone("calibration-report");
    let out = report(&read(&d).unwrap());
    assert!(out.starts_with("reviewer | runs | pass rate | findings | wording-only fixes | capped rounds: accept / continue / fault | overturned of those that say | regressions passed | reading\n"));
    assert!(out.contains("\nquote-check | 4 | 0.000 | 4 | 1 (+1 cannot tell) | 1: 1 / 0 / 0 | 0 of 0 | 0 | too few runs (under 20)\n"));
    assert!(out.contains(
        "\nglyph-check | 3 | 1.000 | 0 | 0 | 0: 0 / 0 / 0 | 0 of 0 | 2 | too few runs (under 20)\n"
    ));
    assert!(out.contains("1 arbiter ask ruling(s) not read"));
    // the gap is printed with its count
    assert!(out.contains(
        "- 2 ledger row(s) above its measured table (feature 294 on): no class a row, so not read\n"
    ));
    assert!(out.contains(
        "- an arbiter overturn of 2 capped-round accept(s) whose ruling's `reviewer` says neither"
    ));
    assert!(out.contains("- 471 T3 (471 T9)\n"));
    assert!(out.contains("- 471 T4\n"));
    assert!(out.contains("glyph-check: 471 T1 (470 T5); 471 T2 (3f2a9c1d4e)\n"));
}

// A reviewer known only from the arbiter's rounds has no pass rate, and an empty list says none.
// Asserts REVIEWER_CALIBRATION.unread_said.
#[test]
fn a_reviewer_with_no_runs_and_no_marks() {
    let d = dir("calibration-empty");
    put(&d, ".tooling/logs/review-ledger/2026-11.md", "# ledger\n");
    put(
        &d,
        "specs/open/features/470-x/arbiter.jsonl",
        "{\"trigger\": \"round:size-audit|hall@3\", \"kind\": \"round\", \"ruling\": \"continue\"}\n\
         {\"trigger\": \"round:size-audit|hall@4\", \"kind\": \"round\", \"ruling\": \"process-fault\"}\n\
         {\"trigger\": \"round:size-audit|hall@5\", \"kind\": \"round\", \"ruling\": \"unheard-of\"}\n\
         {\"trigger\": \"hour:470@1\", \"kind\": \"round\", \"unit\": \"\", \"ruling\": \"accept\"}\n\
         {\"trigger\": \"round:|x@3\", \"kind\": \"round\", \"unit\": \"\", \"ruling\": \"accept\"}\n",
    );
    put(&d, "specs/not-a-dir", "");
    let out = report(&read(&d).unwrap());
    assert!(out.contains(
        "\nsize-audit | 0 | - | 0 | 0 | 3: 0 / 1 / 1 | 0 of 0 | 0 | too few runs (under 20)\n"
    ));
    assert!(out.contains("Regression marks read: 0\n"));
    assert!(out.ends_with(": none\nMarks whose tag cannot be read: none\n"));
}

// Each reading prints its words.
// Asserts REVIEWER_CALIBRATION.min_runs, REVIEWER_CALIBRATION.too_harsh and REVIEWER_CALIBRATION.too_lenient.
#[test]
fn each_reading_has_its_words() {
    let words: Vec<String> = [
        Reading::TooFew,
        Reading::Within,
        Reading::Harsh,
        Reading::Lenient,
        Reading::Both,
    ]
    .iter()
    .map(|r| r.words())
    .collect();
    assert_eq!(
        words,
        [
            "too few runs (under 20)",
            "within",
            "too harsh",
            "too lenient",
            "too harsh and too lenient"
        ]
    );
}

#[test]
fn the_command_line() {
    let d = clone("calibration-cli");
    let root = d.to_string_lossy().into_owned();
    let table = cli(&args(&["--root", &root]), &d.join("nowhere"));
    assert_eq!((table.code, table.stderr.as_str()), (0, ""));
    assert!(table.stdout.starts_with("reviewer | runs"));
    let own = cli(&[], &d);
    assert_eq!(own.stdout, table.stdout);
    let json = cli(&args(&["--root", &root, "--json"]), &d);
    let v: serde_json::Value = serde_json::from_str(json.stdout.trim()).unwrap();
    assert_eq!(v["reviewers"]["spec-fidelity"]["accept"], 1);
    assert_eq!(v["reviewers"]["spec-fidelity"]["continue"], 1);
    assert_eq!(v["reviewers"]["spec-fidelity"]["overturned"], 0);
    assert_eq!(v["reviewers"]["glyph-check"]["pass_rate"], 1.0);
    assert_eq!(v["reviewers"]["glyph-check"]["regressions"], 2);
    assert_eq!(
        v["reviewers"]["quote-check"]["reading"],
        "too few runs (under 20)"
    );
    assert_eq!(
        (
            v["marks"].as_u64(),
            v["untied"].as_u64(),
            v["unread"].as_u64()
        ),
        (Some(5), Some(2), Some(1))
    );
    let bad = cli(&args(&["--nope"]), &d);
    assert_eq!(bad.code, 2);
    assert!(bad
        .stderr
        .starts_with("usage: karo-gate reviews calibration [--root ROOT] [--json]\n"));
    let gone = cli(&args(&["--root", &d.join("none").to_string_lossy()]), &d);
    assert_eq!(gone.code, 1);
    assert!(gone.stderr.contains("review-ledger"));
}

// A CLEAR row filled in from the agent's reply may say class `judgment`, as old ones do; its run passed all the same.
// Asserts REVIEWER_CALIBRATION.too_lenient.
#[test]
fn a_clear_row_written_as_judgment_is_a_run_passed() {
    let d = dir("calibration-clear");
    let line = "| 2026-12-10 | spec-fidelity | plan | CLEAR | words | judgment | - | applied or filed as x records | 9 s | 1k in (0k cached) / 1k out |\n";
    put(
        &d,
        ".tooling/logs/review-ledger/2026-12.md",
        &format!("# ledger\n\n{HEAD}{line}"),
    );
    let spec = read(&d).unwrap().by["spec-fidelity"].clone();
    assert_eq!((spec.runs, spec.passes, spec.findings), (1, 1, 0));
}

// The rows above the measured table are counted; a table's header and rule are no rows. Where the ledger has no measured heading,
// every row is above it.
// Asserts REVIEWER_CALIBRATION.unread_said.
#[test]
fn the_rows_above_the_measured_table_are_counted() {
    assert_eq!(super::above(&format!("{OLD}\n{HEAD}| a | b |\n")), 2);
    assert_eq!(super::above(OLD), 2);
    assert_eq!(super::above(HEAD), 0);
}
