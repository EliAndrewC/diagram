// `plan split` over scratch features: a closed feature's finished sections moved, its review left whole, its report cut; an open feature's open section left; a rerun moves nothing.

use karo_gate_core::ci::fixtures::{plan_files, task_files, whole_plan};
use std::fmt::Write as _;

use serde_json::{json, Value};

use super::super::tests::{current, feature_at, git, repo, run, write_json};
use karo_records::features::archive;

// A plan with a general block, a section whose heading names example ids and a task's section with an unreviewed part B.
const PLAN: &str = "# Plan\n\n## Summary\n\nsum\n\n### T05 (`T=\"T1,T2\"` read as one task)\n\nfive\n\n### T06 (the sixth)\n\nsix\n\n### T06 part B (2026-11-27T07:20Z)\n\nowed\n";

fn record() -> Value {
    json!({
        "feature": "451-x",
        "blocks": {
            "## Summary": {"sha256": "s", "verdict": "CLEAR"},
            "### T04 (gone)": {"sha256": "g", "verdict": "CLEAR"},
            "### T05 (`T=\"T1,T2\"` read as one task)": {"sha256": "f", "verdict": "CLEAR"},
            "## Old heading": {"sha256": "o", "verdict": "CLEAR"}
        },
        "tasks": {
            "T04": {"verdict": "CLEAR", "reviewed": "2026-11-20"},
            "T05": {"verdict": "CLEAR", "reviewed": "2026-11-21"},
            "T07": {"verdict": "CLEAR", "reviewed": "2026-11-22"}
        },
        "block_reviews": [
            {"blocks": ["## Summary", "### T04 (gone)"], "verdict": "CLEAR"},
            {"blocks": ["### T04 (gone)"], "tasks": ["T04", "T05"], "verdict": "BLOCKED"},
            {"blocks": ["## Old heading"], "verdict": "CLEAR"},
            {"verdict": "CLEAR"}
        ]
    })
}

fn read(dir: &std::path::Path, name: &str) -> String {
    std::fs::read_to_string(dir.join(name)).unwrap_or_default()
}

// Asserts PLAN_READ_BY_SECTION.cut_when.
#[test]
fn a_closed_feature_s_split_moves_its_sections_cuts_its_report_and_leaves_its_review() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN), Some(&record()), "451-x");
    task_files(
        &dir,
        "# tasks\n\n- [x] T04 four\n- [x] T05 five\n- [x] T06 six\n- [x] T07 seven\n",
    );
    let mut report = String::from(
        "# Feature report - 451-x\n\n## Small\n\n- one\n\n## Rows\n\n| task | n |\n|---|---|\n",
    );
    for n in 0..3000 {
        let _ = writeln!(report, "| T{n} | {n} {} |", "y".repeat(20));
    }
    std::fs::write(dir.join("report.md"), &report).unwrap();
    let split = run(&root, &["split", "451"]);
    assert_eq!(split.code, 0, "{}", split.stderr);
    assert!(
        split.stdout.contains(
            "split: 2 finished section(s) (every task ticked) moved from plan.md first: T05, T06"
        ),
        "{}",
        split.stdout
    );
    let plan = read(&dir, "plan.md");
    assert!(plan.contains("## Summary") && !plan.contains("### T05") && !plan.contains("### T06"));
    // the review's record is no part of the split: nothing of it is written under `archive/`
    let left: Value = karo_records::features::review_record::value(&dir).unwrap();
    assert_eq!(left, record());
    assert!(!dir.join("archive/plan-review").exists());
    // the report: an index naming its parts
    let index_md = read(&dir, "report.md");
    assert!(index_md.contains(archive::report::MARK) && index_md.contains("`report/02-rows-1.md`"));
    // a rerun moves nothing more and keeps the report's parts
    let again = run(&root, &["split", "451"]);
    assert!(
        again.stdout.starts_with("split: 0 part(s) written"),
        "{}",
        again.stdout
    );
    assert!(dir.join("report/02-rows-1.md").is_file());
}

#[test]
fn an_open_feature_keeps_its_open_section_and_a_failed_part_is_named() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN), None, "451-x");
    task_files(&dir, "- [x] T05 five\n- [ ] T06 six\n");
    plan_files(&dir, PLAN);
    std::fs::write(dir.join("report.md"), "# small\n").unwrap();
    assert_eq!(run(&root, &["split", "451"]).code, 0);
    assert!(whole_plan(&dir).contains("### T06 part B"));
    assert_eq!(read(&dir, "report.md"), "# small\n");
    // a report part that cannot be written is the verb's failure
    let big = format!("# r\n\n## Big\n\n{}\n", "word ".repeat(20_000));
    std::fs::write(dir.join("report.md"), big).unwrap();
    std::fs::write(dir.join("report"), "in the way").unwrap();
    let failed = run(&root, &["split", "451"]);
    assert_eq!(failed.code, 1);
    assert!(failed.stderr.contains("report"), "{}", failed.stderr);
}

// A ticked, reviewed section whose heading names example ids (`T="T1,T2"`) is moved by the tick's archive: the heading's own
// leading ids are its tasks.
#[test]
fn a_heading_s_example_ids_hold_no_section_back() {
    let root = repo();
    let plan = "### T05 (`T=\"T1,T2\"` read as one task)\n\nfive\n";
    let dir = feature_at(&root, Some(plan), None, "375-x");
    task_files(&dir, "- [x] T05 five\n- [ ] T06 six\n");
    plan_files(&dir, &plan);
    let src = write_json(&root, "w.json", &current(&[], "CLEAR", &whole_plan(&dir)));
    assert_eq!(
        run(&root, &["record", "375", &src, "--as", "spec-fidelity"]).code,
        0
    );
    let said = run(&root, &["archive", "375"]).stdout;
    assert!(said.contains("1 task section(s) moved to 375-x/plan-done.md: T05"));
    assert_eq!(
        super::super::task::heading_ids("### T18 (FR-011: `T=\"T1,T2\"` read as one task)"),
        ["T18"]
    );
    assert_eq!(
        super::super::task::heading_ids("### T409, T406 Approach (checklist part A)"),
        ["T409", "T406"]
    );
    assert_eq!(
        super::super::task::heading_ids("### Wave 1 (T01, T02)"),
        ["T01", "T02"]
    );
}

// `plan request-split`: a request past the bar is cut into parts and staged; a second run finds nothing new and leaves it as it is;
// a feature without a request is refused, and a part that cannot be written is named.
#[test]
fn request_split_cuts_a_request_past_the_bar_and_names_each_part() {
    let root = repo();
    let dir = feature_at(&root, None, None, "483-x");
    let mut text = String::from("# 483 - x\n\n");
    for n in 1..=6 {
        let _ = write!(
            text,
            "## The GM's words {n} (2026-12-09)\n\n> {}\n\n",
            "word ".repeat(1_000)
        );
    }
    let _ = write!(
        text,
        "## A long one (2026-12-09)\n\n> {}\n",
        "word ".repeat(archive::MD_BOUND / 4)
    );
    std::fs::write(dir.join("request.md"), &text).unwrap();
    let cut = run(&root, &["request-split", "483"]);
    assert_eq!(cut.code, 0, "{}", cut.stderr);
    assert!(
        cut.stdout.contains("is now the index")
            && cut
                .stdout
                .contains("request/01-the-gm-s-words-1-2026-12-09.md"),
        "{}",
        cut.stdout
    );
    assert!(
        cut.stdout.contains("never cut: the GM's words"),
        "{}",
        cut.stdout
    );
    assert_eq!(archive::request::full(&dir), text);
    let staged = git(&root, &["diff", "--cached", "--name-only"]);
    assert!(staged.contains("specs/open/features/483-x/request/01-"));
    let again = run(&root, &["request-split", "483"]);
    assert!(again.stdout.contains("stands as it is"), "{}", again.stdout);
    std::fs::remove_file(dir.join("request.md")).unwrap();
    assert_eq!(run(&root, &["request-split", "483"]).code, 2);
    std::fs::remove_dir_all(dir.join("request")).unwrap();
    std::fs::write(dir.join("request.md"), &text).unwrap();
    std::fs::write(dir.join("request"), "a file in the parts' place").unwrap();
    let refused = run(&root, &["request-split", "483"]);
    assert_eq!(refused.code, 1);
    assert!(
        refused.stderr.starts_with("request-split: "),
        "{}",
        refused.stderr
    );
}
