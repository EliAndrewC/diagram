// A self-assessment run from start to close on a scratch repository.

use std::path::Path;

use super::{bundle, close, start, Role};
use crate::checks::process_idents::DIR;
use crate::checks::tests::{asked, commit, held, put};

const RUN: &str = "docs/process/SOME_RULE/assessments/2026-12-07";

// The checklist: two items, each with the evidence its MET needs, the open question last.
const FORM: &str = "# SOME_RULE: self-assessment
<!-- PROCESS: SOME_RULE -->

- [ ] The builder count stays under the machine's measured capacity.
  evidence: the latest capacity run's figure, with its command
  origin: CR-1
- [ ] No builder waited on a tree past ten minutes.
  evidence: make pool-waits' longest wait
  origin: CR-4

## What is wrong that no item covers?
";

// `FORM` filled: the two verdicts given, the open question's answers under it.
fn filled(first: &str, second: &str, answers: &str) -> String {
    FORM.replace(
        "  origin: CR-1\n",
        &format!("  origin: CR-1\n  verdict: {first}\n"),
    )
    .replace(
        "  origin: CR-4\n",
        &format!("  origin: CR-4\n  verdict: {second}\n"),
    ) + answers
}

// The author's copy: its evidence a string no bundle may hold.
fn author() -> String {
    filled(
        "MET\n  evidence: AUTHOR-SAW-5-OF-6",
        "MET\n  evidence: AUTHOR-SAW-9-MINUTES",
        "\n- The pool's log is not read by anyone.\n",
    )
}

// An ident with its checklist, a recorded measurement whose value no measurer's bundle may hold, and a stated value.
fn ident(root: &Path) {
    for (file, text) in [
        ("decision.md", "# The decision\n"),
        ("history.md", "- 2026-12-07: written.\n"),
        (
            "ident.json",
            r#"{"label": "MEASURED", "values": [{"name": "KARO_BUILDERS", "value": 777, "date": "2026-12-01", "measurement": 1, "at": "Makefile:KARO_BUILDERS"}], "triggers": [{"kind": "event", "case": "the first case"}], "enforcement": {"none": "none yet"}, "self_assessment": [{"kind": "checklist", "what": "self-assessment.md"}]}"#,
        ),
        (
            "measurements.jsonl",
            "{\"date\": \"2026-12-01\", \"command\": \"make capacity\", \"value\": 4242, \"result\": \"RESULT-SIXTY\"}\n",
        ),
        ("self-assessment.md", FORM),
    ] {
        put(root, &format!("{DIR}/SOME_RULE/{file}"), text);
    }
}

// Every file under `dir`, its text.
fn texts(dir: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(texts(&path));
        } else {
            out.push((
                path.display().to_string(),
                std::fs::read_to_string(&path).unwrap(),
            ));
        }
    }
    out
}

fn has(text: &str, needle: &str) {
    assert!(text.contains(needle), "{needle:?} not in {text}");
}

fn holds(dir: &Path, needle: &str) -> bool {
    texts(dir).iter().any(|(_, t)| t.contains(needle))
}

// A started run with the author's copy filled and committed.
fn authored(tag: &str) -> karo_os::tempdir::TempDir {
    let root = held(tag);
    ident(&root);
    start(&root, "SOME_RULE", "2026-12-07").unwrap();
    put(&root, &format!("{RUN}/author.md"), &author());
    commit(&root);
    root
}

#[test]
fn start_makes_the_run_s_directory_and_copies_the_checklist_into_author_md() {
    let root = held("psa-start");
    ident(&root);
    let said = start(&root, "SOME_RULE", "2026-12-07").unwrap();
    let copied = std::fs::read_to_string(root.join(RUN).join("author.md")).unwrap();
    assert_eq!(copied, FORM);
    has(&said, &format!("{RUN}/author.md"));
    has(&said, "make self-assessment-check FILE=");
    let again = start(&root, "SOME_RULE", "2026-12-07").unwrap_err();
    has(&again, "already stands");
    let no_ident = start(&root, "OTHER_RULE", "2026-12-07").unwrap_err();
    has(
        &no_ident,
        "docs/process/OTHER_RULE/ is no ident's directory",
    );
    let bad = start(&root, "lower", "2026-12-07").unwrap_err();
    has(&bad, "is not an ident");
    std::fs::remove_file(root.join(DIR).join("SOME_RULE/self-assessment.md")).unwrap();
    let none = start(&root, "SOME_RULE", "2026-12-08").unwrap_err();
    has(&none, "holds no self-assessment.md");
}

// Asserts MEASURING_DESCRIBED_ONCE.bundles_name_it.
// Asserts DECISION_SELF_ASSESSED.measurer_apart_from_assessor.
#[test]
fn the_measurer_s_bundle_holds_the_commands_and_each_requirement_never_a_value_or_a_verdict() {
    let root = authored("psa-measurer");
    let out = root.join("out-m");
    let said = bundle(&root, "SOME_RULE", Role::Measurer, None, Some(&out)).unwrap();
    has(&said, "bundle.md");
    let text = std::fs::read_to_string(out.join("bundle.md")).unwrap();
    has(&text, "make capacity");
    has(&text, "make pool-waits' longest wait");
    has(&text, "No builder waited on a tree past ten minutes.");
    has(&text, &format!("{RUN}/figures.md"));
    has(&text, "docs/process/measurement.md");
    // the document is a head and its parts, both named
    has(&text, "docs/process/measurement/part-N.md");
    for never in [
        "4242",
        "RESULT-SIXTY",
        "777",
        "AUTHOR-SAW",
        "verdict",
        "MET",
    ] {
        assert!(!holds(&out, never), "the measurer's bundle holds {never}");
    }
}

// Asserts DECISION_SELF_ASSESSED.author_first_assessor_blind.
#[test]
fn the_assessor_s_bundle_is_refused_before_author_md_is_committed_and_complete() {
    let root = held("psa-uncommitted");
    ident(&root);
    start(&root, "SOME_RULE", "2026-12-07").unwrap();
    put(
        &root,
        &format!("{RUN}/figures.md"),
        "- 5 of 6 (make capacity)\n",
    );
    let out = root.join("out-a");
    let blank = bundle(&root, "SOME_RULE", Role::Assessor, None, Some(&out)).unwrap_err();
    has(&blank, "author.md is not committed");
    commit(&root);
    let incomplete = bundle(&root, "SOME_RULE", Role::Assessor, None, Some(&out)).unwrap_err();
    has(&incomplete, "fails make self-assessment-check");
    has(&incomplete, "has no verdict");
    put(&root, &format!("{RUN}/author.md"), &author());
    let changed = bundle(&root, "SOME_RULE", Role::Assessor, None, Some(&out)).unwrap_err();
    has(&changed, "author.md is not committed");
    assert!(!out.exists());
}

// Asserts MEASURING_DESCRIBED_ONCE.bundles_name_it.
// Asserts DECISION_SELF_ASSESSED.measurer_apart_from_assessor.
// Asserts DECISION_SELF_ASSESSED.author_first_assessor_blind.
#[test]
fn the_assessor_s_bundle_holds_the_checklist_the_directory_and_the_figures_never_author_md() {
    let root = authored("psa-assessor");
    let out = root.join("out-a");
    let early = bundle(&root, "SOME_RULE", Role::Assessor, None, Some(&out)).unwrap_err();
    has(&early, "no figures.md");
    has(&early, "ROLE=measurer");
    put(
        &root,
        &format!("{RUN}/figures.md"),
        "- FIGURE-5-OF-6, by make capacity\n",
    );
    bundle(&root, "SOME_RULE", Role::Assessor, None, Some(&out)).unwrap();
    assert_eq!(
        std::fs::read_to_string(out.join("checklist.md")).unwrap(),
        FORM
    );
    assert!(out.join("figures.md").exists());
    assert!(holds(&out, "FIGURE-5-OF-6"));
    for file in [
        "decision.md",
        "ident.json",
        "history.md",
        "measurements.jsonl",
    ] {
        assert!(out.join("ident").join(file).exists(), "{file}");
    }
    assert!(!holds(&out, "AUTHOR-SAW"));
    assert!(!holds(&out, "The pool's log is not read"));
    let text = std::fs::read_to_string(out.join("bundle.md")).unwrap();
    has(&text, &format!("{RUN}/assessor.md"));
    has(&text, "docs/process/measurement.md");
    has(&text, "docs/process/measurement/part-N.md");
}

// Asserts DECISION_SELF_ASSESSED.checklist_is_answer_form.
// Asserts DECISION_SELF_ASSESSED.author_first_assessor_blind.
#[test]
fn close_writes_each_differing_item_and_each_open_answer_as_a_finding() {
    let root = assessed("psa-close");
    let early = close(&root, "SOME_RULE", None).unwrap_err();
    has(&early, "no assessor.md");
    put(
        &root,
        &format!("{RUN}/assessor.md"),
        &filled(
            "MET\n  evidence: 5 of 6, figures.md",
            "NOT MET\n  short: 14 minutes, figures.md",
            "\n- No figure covers the overnight pool.\n\nNone.\n",
        ),
    );
    let said = close(&root, "SOME_RULE", None).unwrap();
    has(&said, "2 item(s), 1 differ, 2 proposed");
    let lines: Vec<serde_json::Value> =
        std::fs::read_to_string(root.join(RUN).join("findings.jsonl"))
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert_eq!(lines[0]["kind"], "differs");
    assert_eq!(
        lines[0]["item"],
        "No builder waited on a tree past ten minutes."
    );
    assert_eq!(lines[0]["author"], "MET");
    assert_eq!(lines[0]["assessor"], "NOT MET");
    assert_eq!(lines[1]["kind"], "proposed");
    assert_eq!(lines[1]["by"], "author");
    assert_eq!(lines[1]["item"], "The pool's log is not read by anyone.");
    assert_eq!(lines[2]["by"], "assessor");
    assert_eq!(lines[2]["item"], "No figure covers the overnight pool.");
}

// Asserts DECISION_SELF_ASSESSED.measurer_apart_from_assessor.
#[test]
fn a_needs_measurement_holds_the_close_and_the_measurer_s_next_bundle_holds_that_item_alone() {
    let root = assessed("psa-needs");
    put(
        &root,
        &format!("{RUN}/assessor.md"),
        &filled(
            "MET\n  evidence: 5 of 6, figures.md",
            "NEEDS-MEASUREMENT",
            "",
        ),
    );
    let held = close(&root, "SOME_RULE", None).unwrap_err();
    has(&held, "No builder waited on a tree past ten minutes.");
    has(
        &held,
        "make self-assessment-bundle IDENT=SOME_RULE ROLE=measurer DATE=2026-12-07",
    );
    assert!(!root.join(RUN).join("findings.jsonl").exists());
    let out = root.join("out-m");
    bundle(&root, "SOME_RULE", Role::Measurer, None, Some(&out)).unwrap();
    let text = std::fs::read_to_string(out.join("bundle.md")).unwrap();
    has(&text, "No builder waited on a tree past ten minutes.");
    assert!(!text.contains("measured capacity"), "{text}");
    assert!(!holds(&out, "NEEDS-MEASUREMENT"));
}

// Asserts DECISION_SELF_ASSESSED.checklist_is_answer_form.
#[test]
fn close_wants_both_copies_complete_and_the_run_found() {
    let root = assessed("psa-incomplete");
    put(&root, &format!("{RUN}/assessor.md"), FORM);
    let blank = close(&root, "SOME_RULE", None).unwrap_err();
    has(&blank, "assessor.md fails make self-assessment-check");
    let none = close(&root, "SOME_RULE", Some("2026-12-01")).unwrap_err();
    has(&none, "no run of 2026-12-01");
    let fresh = held("psa-norun");
    ident(&fresh);
    let never = close(&fresh, "SOME_RULE", None).unwrap_err();
    has(
        &never,
        "no run - make self-assessment-start IDENT=SOME_RULE",
    );
}

#[test]
fn the_latest_run_is_read_where_no_date_is_given() {
    let root = authored("psa-latest");
    start(&root, "SOME_RULE", "2026-12-09").unwrap();
    let out = root.join("out-a");
    let later = bundle(&root, "SOME_RULE", Role::Assessor, None, Some(&out)).unwrap_err();
    has(&later, "2026-12-09/author.md");
    put(&root, &format!("{RUN}/figures.md"), "- 5 of 6\n");
    bundle(
        &root,
        "SOME_RULE",
        Role::Assessor,
        Some("2026-12-07"),
        Some(&out),
    )
    .unwrap();
}

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

#[test]
fn the_command_line_runs_a_fixture_from_start_to_close() {
    let root = held("psa-cli");
    ident(&root);
    let at = root.display().to_string();
    let cli = super::super::cli;
    let started = cli(&args(&[
        "--start",
        "SOME_RULE",
        &at,
        "--date",
        "2026-12-07",
    ]));
    assert_eq!(started.code, 0, "{}", started.stderr);
    put(&root, &format!("{RUN}/author.md"), &author());
    commit(&root);
    let measurer = cli(&args(&["--bundle", "SOME_RULE", "measurer", &at]));
    assert_eq!(measurer.code, 0, "{}", measurer.stderr);
    let kept = root.join(".git/karo-self-assessment/SOME_RULE-2026-12-07-measurer/bundle.md");
    has(&measurer.stdout, &kept.display().to_string());
    assert!(std::fs::read_to_string(&kept)
        .unwrap()
        .contains("make capacity"));
    put(&root, &format!("{RUN}/figures.md"), "- 5 of 6\n");
    let out = root.join("out-a").display().to_string();
    let assessor = cli(&args(&[
        "--bundle",
        "SOME_RULE",
        "assessor",
        &at,
        "--out",
        &out,
    ]));
    assert_eq!(assessor.code, 0, "{}", assessor.stderr);
    commit(&root);
    put(
        &root,
        &format!("{RUN}/assessor.md"),
        &author().replace("AUTHOR-SAW", "SEEN"),
    );
    let closed = cli(&args(&[
        "--close",
        "SOME_RULE",
        &at,
        "--date",
        "2026-12-07",
    ]));
    assert_eq!(closed.code, 0, "{}", closed.stderr);
    has(&closed.stdout, "2 item(s), 0 differ, 2 proposed");
    let refused = cli(&args(&["--close", "OTHER_RULE", &at]));
    assert_eq!(refused.code, 1);
    assert!(refused
        .stderr
        .starts_with("check-process-self-assessment: "));
    for bad in [
        vec!["--start", "SOME_RULE"],
        vec!["--bundle", "SOME_RULE", "judge", &at],
        vec!["--close", "SOME_RULE", &at, "--loud"],
    ] {
        assert_eq!(cli(&args(&bad)).code, 2, "{bad:?}");
    }
}

#[test]
fn a_run_with_no_measurement_recorded_and_no_repository_says_so() {
    let root = crate::checks::scratch("psa-norepo");
    ident(&root);
    std::fs::remove_file(root.join(DIR).join("SOME_RULE/measurements.jsonl")).unwrap();
    start(&root, "SOME_RULE", "2026-12-07").unwrap();
    let out = root.join("out-m");
    bundle(&root, "SOME_RULE", Role::Measurer, None, Some(&out)).unwrap();
    let text = std::fs::read_to_string(out.join("bundle.md")).unwrap();
    has(&text, "none recorded");
    let lost = bundle(&root, "SOME_RULE", Role::Measurer, None, None).unwrap_err();
    has(&lost, "is in no git repository");
    let unwritable = bundle(
        &root,
        "SOME_RULE",
        Role::Measurer,
        None,
        Some(&root.join(DIR).join("SOME_RULE/decision.md")),
    )
    .unwrap_err();
    has(&unwritable, "cannot be written");
}

#[test]
fn an_answer_runs_over_its_lines_and_a_copy_without_the_question_proposes_nothing() {
    let text =
        format!("{FORM}<!-- a note -->\nThe first answer\nruns on.\n\n- Nothing\n- A second.\n");
    assert_eq!(
        super::open_answers(&text),
        vec![
            "The first answer runs on.".to_owned(),
            "A second.".to_owned()
        ]
    );
    assert!(super::open_answers("- [ ] An item.\n").is_empty());
    assert!(super::open_answers(&format!("{FORM}- One.\n## After\n- Two.\n")).len() == 1);
}

// Asserts DECISION_SELF_ASSESSED.author_first_assessor_blind.
#[test]
fn close_wants_author_md_committed_and_records_an_item_only_one_copy_holds() {
    let root = assessed("psa-one-side");
    let extra = "- [x] An item the assessor's copy alone holds.\n  evidence: e\n  origin: o\n  verdict: N/A\n  why: w\n";
    let theirs = filled("MET\n  evidence: 5", "MET\n  evidence: 9", "")
        .replace("\n## What is wrong", &format!("{extra}\n## What is wrong"));
    put(&root, &format!("{RUN}/assessor.md"), &theirs);
    let said = close(&root, "SOME_RULE", None).unwrap();
    has(&said, "3 item(s), 1 differ, 1 proposed");
    let text = std::fs::read_to_string(root.join(RUN).join("findings.jsonl")).unwrap();
    has(&text, "\"author\":null");
    std::fs::remove_file(root.join(RUN).join("findings.jsonl")).unwrap();
    std::fs::create_dir(root.join(RUN).join("findings.jsonl")).unwrap();
    let blocked = close(&root, "SOME_RULE", None).unwrap_err();
    has(&blocked, "findings.jsonl cannot be written");
    put(
        &root,
        &format!("{RUN}/author.md"),
        &author().replace("AUTHOR", "CHANGED"),
    );
    let moved = close(&root, "SOME_RULE", None).unwrap_err();
    has(&moved, "author.md is not committed");
}

#[test]
fn a_bundle_or_a_run_that_cannot_be_written_is_refused() {
    let root = authored("psa-unwritable");
    put(&root, &format!("{RUN}/figures.md"), "- 5 of 6\n");
    let file = root.join(DIR).join("SOME_RULE/decision.md");
    let refused = bundle(&root, "SOME_RULE", Role::Assessor, None, Some(&file)).unwrap_err();
    has(&refused, "cannot be written");
    std::fs::create_dir(root.join(RUN).join("bundled.json")).unwrap();
    let unrecorded = bundle(
        &root,
        "SOME_RULE",
        Role::Assessor,
        None,
        Some(&root.join("out-a")),
    )
    .unwrap_err();
    has(&unrecorded, "bundled.json cannot be written");
    let other = held("psa-start-blocked");
    ident(&other);
    put(&other, &format!("{DIR}/SOME_RULE/assessments"), "a file\n");
    let blocked = start(&other, "SOME_RULE", "2026-12-07").unwrap_err();
    has(&blocked, "cannot be written");
}

// `authored`, the measurer's figures written and the assessor's bundle taken, its record committed.
fn assessed(tag: &str) -> karo_os::tempdir::TempDir {
    let root = authored(tag);
    put(&root, &format!("{RUN}/figures.md"), "- 5 of 6\n");
    bundle(
        &root,
        "SOME_RULE",
        Role::Assessor,
        None,
        Some(&root.join("out-a")),
    )
    .unwrap();
    commit(&root);
    root
}

// `author.md`'s blob at HEAD, as the assessor's bundle records it.
fn head_blob(root: &Path) -> String {
    git_out(root, &["rev-parse", &format!("HEAD:{RUN}/author.md")])
}

// The assessor's copy, one verdict off the author's.
fn assessor_copy(root: &Path) {
    put(
        root,
        &format!("{RUN}/assessor.md"),
        &filled("MET\n  evidence: 5", "NOT MET\n  short: 14", ""),
    );
}

// The author's copy amended to agree with the assessor's.
fn amend_author(root: &Path) {
    put(
        root,
        &format!("{RUN}/author.md"),
        &author().replace(
            "verdict: MET\n  evidence: AUTHOR-SAW-9-MINUTES",
            "verdict: NOT MET\n  short: 14",
        ),
    );
}

// Asserts DECISION_SELF_ASSESSED.author_first_assessor_blind.
#[test]
fn a_record_rewritten_with_author_md_after_the_bundle_holds_the_close() {
    let root = assessed("psa-rewritten");
    assessor_copy(&root);
    amend_author(&root);
    commit(&root);
    put(
        &root,
        &format!("{RUN}/bundled.json"),
        &format!("{}\n", serde_json::json!({ "author_md": head_blob(&root) })),
    );
    commit(&root);
    let held = close(&root, "SOME_RULE", None).unwrap_err();
    has(&held, "changed in a commit after the one that wrote");
    has(&held, "bundled.json");
    has(&held, "start another run");
    assert!(!root.join(RUN).join("findings.jsonl").exists());
}

// Asserts DECISION_SELF_ASSESSED.author_first_assessor_blind.
#[test]
fn close_wants_the_record_committed_and_written_before_author_md_changed() {
    let root = authored("psa-uncommitted-record");
    put(&root, &format!("{RUN}/figures.md"), "- 5 of 6\n");
    let said = bundle(
        &root,
        "SOME_RULE",
        Role::Assessor,
        None,
        Some(&root.join("out-a")),
    )
    .unwrap();
    has(&said, &format!("{RUN}/bundled.json committed"));
    assessor_copy(&root);
    put(
        &root,
        &format!("{RUN}/bundled.json"),
        &format!(
            "{}\n",
            serde_json::json!({ "author_md": head_blob(&root), "by": "hand" })
        ),
    );
    let held = close(&root, "SOME_RULE", None).unwrap_err();
    has(&held, "bundled.json is not committed");
    has(&held, "git checkout --");
    // a record written by hand, not by the bundle: rewritten to an amended author.md and both committed in one commit
    let root = authored("psa-record-by-hand");
    put(&root, &format!("{RUN}/figures.md"), "- 5 of 6\n");
    assessor_copy(&root);
    amend_author(&root);
    let blob = git_out(&root, &["hash-object", "--", &format!("{RUN}/author.md")]);
    put(
        &root,
        &format!("{RUN}/bundled.json"),
        &format!("{}\n", serde_json::json!({ "author_md": blob })),
    );
    commit(&root);
    assert_eq!(head_blob(&root), blob);
    let together = close(&root, "SOME_RULE", None).unwrap_err();
    has(&together, "changed in the commit that wrote");
}

// Asserts DECISION_SELF_ASSESSED.author_first_assessor_blind.
#[test]
fn an_author_md_amended_after_the_assessor_s_bundle_holds_the_close_and_the_next_bundle() {
    let root = assessed("psa-amended");
    let record = std::fs::read_to_string(root.join(RUN).join("bundled.json")).unwrap();
    bundle(
        &root,
        "SOME_RULE",
        Role::Assessor,
        None,
        Some(&root.join("out-a")),
    )
    .unwrap();
    assert_eq!(
        std::fs::read_to_string(root.join(RUN).join("bundled.json")).unwrap(),
        record
    );
    put(
        &root,
        &format!("{RUN}/assessor.md"),
        &filled("MET\n  evidence: 5", "NOT MET\n  short: 14", ""),
    );
    put(
        &root,
        &format!("{RUN}/author.md"),
        &author().replace(
            "verdict: MET\n  evidence: AUTHOR-SAW-9-MINUTES",
            "verdict: NOT MET\n  short: 14",
        ),
    );
    commit(&root);
    let held = close(&root, "SOME_RULE", None).unwrap_err();
    has(
        &held,
        "author.md changed since the assessor's bundle was written",
    );
    has(&held, "start another run");
    let again = bundle(
        &root,
        "SOME_RULE",
        Role::Assessor,
        None,
        Some(&root.join("out-b")),
    )
    .unwrap_err();
    has(
        &again,
        "author.md changed since the assessor's bundle was written",
    );
    // put back, the amend still stands in the run's history
    put(&root, &format!("{RUN}/author.md"), &author());
    commit(&root);
    let back = close(&root, "SOME_RULE", None).unwrap_err();
    has(&back, "changed in a commit after the one that wrote");
    assert!(!root.join(RUN).join("findings.jsonl").exists());
}

// Asserts DECISION_SELF_ASSESSED.author_first_assessor_blind.
#[test]
fn close_wants_the_assessor_s_bundle_recorded() {
    let root = authored("psa-unbundled");
    put(
        &root,
        &format!("{RUN}/assessor.md"),
        &filled("MET\n  evidence: 5", "MET\n  evidence: 9", ""),
    );
    let held = close(&root, "SOME_RULE", None).unwrap_err();
    has(&held, "no assessor's bundle is recorded");
    has(&held, "ROLE=assessor");
}

// `git` in the fixture, its output.
fn git_out(root: &Path, args: &[&str]) -> String {
    let out = asked(root, args);
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

// Asserts DECISION_SELF_ASSESSED.author_first_assessor_blind.
#[test]
fn the_assessor_s_bundle_commits_its_record_alone_so_a_record_rewritten_before_any_commit_holds_the_close(
) {
    let root = authored("psa-record-committed");
    put(&root, &format!("{RUN}/figures.md"), "- 5 of 6\n");
    let record = format!("{RUN}/bundled.json");
    bundle(
        &root,
        "SOME_RULE",
        Role::Assessor,
        None,
        Some(&root.join("out-a")),
    )
    .unwrap();
    assert_eq!(
        git_out(&root, &["status", "--porcelain", "--", &record]),
        ""
    );
    assert_eq!(
        git_out(&root, &["show", "--format=", "--name-only", "HEAD"]),
        record
    );
    // figures.md stays the author's to commit
    has(&git_out(&root, &["status", "--porcelain"]), "figures.md");
    // author.md amended and committed, then the record rewritten to match it: the history still shows both
    assessor_copy(&root);
    amend_author(&root);
    commit(&root);
    put(
        &root,
        &record,
        &format!("{}\n", serde_json::json!({ "author_md": head_blob(&root) })),
    );
    commit(&root);
    let held = close(&root, "SOME_RULE", None).unwrap_err();
    has(&held, "changed in a commit after the one that wrote");
    assert!(!root.join(RUN).join("findings.jsonl").exists());
}

// Asserts DECISION_SELF_ASSESSED.author_first_assessor_blind.
#[test]
fn a_record_the_bundle_cannot_commit_is_taken_back_and_refused() {
    let root = authored("psa-record-uncommittable");
    put(&root, &format!("{RUN}/figures.md"), "- 5 of 6\n");
    let lock = root.join(".git/index.lock");
    std::fs::write(&lock, "").unwrap();
    let refused = bundle(
        &root,
        "SOME_RULE",
        Role::Assessor,
        None,
        Some(&root.join("out-a")),
    )
    .unwrap_err();
    has(&refused, "bundled.json cannot be committed");
    assert!(!root.join(RUN).join("bundled.json").exists());
    std::fs::remove_file(&lock).unwrap();
    bundle(
        &root,
        "SOME_RULE",
        Role::Assessor,
        None,
        Some(&root.join("out-a")),
    )
    .unwrap();
    assert_eq!(
        git_out(
            &root,
            &[
                "status",
                "--porcelain",
                "--",
                &format!("{RUN}/bundled.json")
            ]
        ),
        ""
    );
}

// Once an answer to a finding is recorded, a second close would write the rounds away - it is refused.
#[test]
fn close_is_refused_once_a_dispute_has_begun() {
    let root = assessed("psa-disputed");
    put(
        &root,
        &format!("{RUN}/assessor.md"),
        &filled(
            "MET\n  evidence: 5 of 6, figures.md",
            "NOT MET\n  short: 14 minutes, figures.md",
            "",
        ),
    );
    close(&root, "SOME_RULE", None).unwrap();
    super::dispute::answer(
        &root,
        "SOME_RULE",
        None,
        "ten minutes",
        "author",
        "MET",
        "9 minutes",
    )
    .unwrap();
    let again = close(&root, "SOME_RULE", None).unwrap_err();
    has(&again, "findings.jsonl holds a dispute's rounds");
}
