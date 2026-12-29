// The closing check's reasons on scratch trees: every branch and every error. The implementation check is a function handed in, so these
// hand in stand-ins; its own answers are tested in the `claims` crate.

use karo_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};

use serde_json::json;

use super::super::tests::{dir, put, sh};
use super::{carries, fix_hold, open_fixes, reasons};

// Each directory owes one item, named after it.
#[expect(clippy::unnecessary_wraps, reason = "an `ImplCheck`")]
fn owes(dirs: &[&Path]) -> Result<Vec<Vec<String>>, String> {
    Ok(dirs
        .iter()
        .map(|d| vec![format!("{} owes", super::name(d))])
        .collect())
}

// Nothing owed, and the directories asked written to `asked` at their repository.
#[expect(clippy::unnecessary_wraps, reason = "an `ImplCheck`")]
fn none(dirs: &[&Path]) -> Result<Vec<Vec<String>>, String> {
    let names: Vec<String> = dirs.iter().map(|d| d.display().to_string()).collect();
    if let Some(root) = dirs.first().and_then(|d| d.ancestors().nth(4)) {
        std::fs::write(root.join("asked"), names.join(" ")).unwrap();
    }
    Ok(vec![Vec::new(); dirs.len()])
}

fn raises(_: &[&Path]) -> Result<Vec<Vec<String>>, String> {
    Err("ValueError: the claims are unreadable".to_owned())
}

// The directories asked, each named under `specs/`, or by its name alone where it stands in the open folder.
fn ask(
    root: &Path,
    impl_check: super::ImplCheck,
    dirs: &[&str],
) -> Result<Vec<Vec<String>>, String> {
    let at = |d: &&str| match d.contains('/') {
        true => root.join("specs").join(d),
        false => root.join("specs/open/features").join(d),
    };
    let dirs: Vec<PathBuf> = dirs.iter().map(at).collect();
    reasons(impl_check, &root.join("specs"), &dirs).map(|found| found.each)
}

// Asserts FEATURE_CLOSES_WITH_REPORT.carried_key_held.
#[test]
fn the_carries_are_read_from_every_spec_in_order() {
    let d = dir("closing-carries");
    put(
        &d,
        "specs/open/features/.hid/spec.md",
        "`Carried: SC-001 -> 7 hidden.key`\n",
    );
    put(
        &d,
        "specs/open/features/200-a/spec.md",
        "Carried: SC-002 -> 0300 k-1 and Carried:SC-3 ->9 x\n",
    );
    put(
        &d,
        "specs/open/features/201-b/notes.md",
        "Carried: SC-004 -> 1 never\n",
    );
    put(&d, "specs/file", "");
    let got = carries(&d.join("specs")).unwrap();
    assert_eq!(
        got,
        [
            (".hid", "SC-001", "7", "hidden.key"),
            ("200-a", "SC-002", "0300", "k-1"),
            ("200-a", "SC-3", "9", "x"),
        ]
        .map(|(a, b, c, e)| (a.to_owned(), b.to_owned(), c.to_owned(), e.to_owned()))
    );
    assert_eq!(carries(&d.join("none")).unwrap(), []);
    // a spec.md that cannot be read is an error
    std::fs::create_dir_all(d.join("specs/open/features/202-c/spec.md")).unwrap();
    assert!(carries(&d.join("specs"))
        .unwrap_err()
        .starts_with("OSError"));
}

// Asserts FEATURE_CLOSES_WITH_REPORT.report_stands.
// Asserts FEATURE_CLOSES_WITH_REPORT.carried_key_held.
#[test]
fn a_feature_owes_its_report_its_carried_keys_and_its_implementation_check() {
    // Asserts RESEARCH_CLAIMS_CHECKED.closes_checked.
    let d = dir("closing-reasons");
    put(
        &d,
        "specs/open/features/100-x/spec.md",
        "Carried: SC-001 -> 101 a\nCarried: SC-002 -> 0101 b\nCarried: SC-003 -> 103 c\n",
    );
    put(
        &d,
        "specs/open/features/101-y/measurements.json",
        r#"{"a": 1}"#,
    );
    put(&d, "specs/open/features/102-z/report.md", "r");
    let got = ask(&d, owes, &["101-y", "102-z"]).unwrap();
    assert_eq!(
        got,
        [
            vec![
                "101-y has no report.md - `make feature-report F=101 WRITE=1` writes it (FR-009)"
                    .to_owned(),
                "100-x's SC-002 is carried here and `b` is not in 101-y/measurements.json (FR-014)"
                    .to_owned(),
                "101-y owes".to_owned(),
            ],
            vec!["102-z owes".to_owned()],
        ]
    );
    // the keys of measurements.json: a list's strings, a string's characters; broken, unreadable or not UTF-8 is none
    for (text, owed) in [
        (r#"["a", "b", 1, null]"#, 0),
        (r#""ab""#, 0),
        ("{broken", 2),
        ("[NaN", 2),
        // Python's own `json.dump` writes a float that is no number bare; a string holding the words is a string
        (
            r#"{"a": NaN, "b": [-Infinity, Infinity], "c\\": 1, "d\"NaN": "Infinity \" NaN"}"#,
            0,
        ),
    ] {
        put(&d, "specs/open/features/101-y/measurements.json", text);
        put(&d, "specs/open/features/101-y/report.md", "");
        let n = ask(&d, owes, &["101-y"]).unwrap()[0].len();
        assert_eq!((text, n), (text, owed + 1));
    }
    std::fs::write(
        d.join("specs/open/features/101-y/measurements.json"),
        b"\xff",
    )
    .unwrap();
    assert_eq!(ask(&d, owes, &["101-y"]).unwrap()[0].len(), 3);
    // a value that cannot be read as keys is an error
    for text in ["[[1]]", "[{}]", "null", "true", "5"] {
        put(&d, "specs/open/features/101-y/measurements.json", text);
        let raised = ask(&d, owes, &["101-y"]).unwrap_err();
        assert_eq!((text, &raised[..9]), (text, "TypeError"));
    }
}

#[test]
fn a_feature_s_number_is_read_as_python_s_int_reads_it() {
    let d = dir("closing-numbers");
    for (name, f) in [
        ("0200-a", "200"),
        ("000-z", "0"),
        ("+5-x", "5"),
        ("1_0-x", "10"),
        (
            "99999999999999999999999999999999999999999-x",
            "99999999999999999999999999999999999999999",
        ),
    ] {
        put(&d, &format!("specs/open/features/{name}/x"), "");
        let got = ask(&d, none, &[name]).unwrap();
        assert_eq!(
            got[0][0],
            format!(
                "{name} has no report.md - `make feature-report F={f} WRITE=1` writes it (FR-009)"
            )
        );
    }
    // `-5-x` splits to an empty number, `-0` is no sign
    for (name, ok) in [
        ("-5-x", false),
        ("1__0-x", false),
        ("_1-x", false),
        ("1_-x", false),
        ("٣-x", false),
    ] {
        put(&d, &format!("specs/open/features/{name}/x"), "");
        assert_eq!(ask(&d, none, &[name]).is_ok(), ok, "{name}");
    }
    assert_eq!(super::py_int_text(" -007 ").unwrap(), "-7");
    assert_eq!(super::py_int_text("-0").unwrap(), "0");
}

// Asserts FEATURE_CLOSES_WITH_REPORT.earlier_closed_exempt.
#[test]
fn a_feature_closed_before_the_report_existed_is_not_asked() {
    let d = dir("closing-old");
    let (old, brought) = ("closed/features/050-old", "closed/features/375-new");
    for at in [
        old,
        brought,
        "closed/features/051-with",
        "open/features/052-open",
    ] {
        task_files(&d.join(format!("specs/{at}")), "- [x] T1\n");
    }
    put(&d, "specs/closed/features/051-with/report.md", "r");
    // let off, the implementation check not asked
    assert_eq!(ask(&d, raises, &[old]).unwrap(), [Vec::<String>::new()]);
    assert_eq!(ask(&d, raises, &[]).unwrap(), Vec::<Vec<String>>::new());
    // asked: one closed since, one with a report, one that is open; the one let off keeps its place
    let asked = [
        brought,
        "closed/features/051-with",
        old,
        "open/features/052-open",
    ];
    let got = ask(&d, owes, &asked).unwrap();
    let counts: Vec<usize> = got.iter().map(Vec::len).collect();
    assert_eq!(counts, [2, 1, 0, 2], "{got:?}");
    assert_eq!(got[1], ["051-with owes"]);
}

// 459 was held for a report of where its time went, though no work was ever done under it (S1814).
// Asserts FEATURE_CLOSES_WITH_REPORT.withdrawn_unbuilt.
#[test]
fn a_feature_withdrawn_with_no_task_owes_the_gm_s_words_alone() {
    let d = dir("closing-withdrawn");
    let withdrawn = "**Status**: Withdrawn 2026-12-25 on the GM's word\n";
    for (n, spec) in [
        ("459-words", withdrawn),
        ("460-none", withdrawn),
        ("461-parts", "**Status:** withdrawn\n"),
        ("462-tasks", withdrawn),
        ("463-done", withdrawn),
        ("464-superseded", "**Status**: Superseded by 461\n"),
    ] {
        put(&d, &format!("specs/closed/features/{n}/spec.md"), spec);
        let words = if n == "459-words" {
            "> invalid\n"
        } else {
            "# Request\n\n>\n"
        };
        put(&d, &format!("specs/closed/features/{n}/request.md"), words);
    }
    put(
        &d,
        "specs/closed/features/461-parts/request/01-a.md",
        "> his words\n",
    );
    task_files(&d.join("specs/closed/features/462-tasks"), "- [x] T1\n");
    put(
        &d,
        "specs/closed/features/463-done/tasks-done.md",
        "- [x] T1\n",
    );
    let at = |n: &str| format!("closed/features/{n}");
    let free = [at("459-words"), at("460-none"), at("461-parts")];
    let free: Vec<&str> = free.iter().map(String::as_str).collect();
    // the implementation check is not asked of these
    let got = ask(&d, raises, &free).unwrap();
    assert!(got[0].is_empty() && got[2].is_empty(), "{got:?}");
    assert_eq!(got[1].len(), 1, "{got:?}");
    assert!(
        got[1][0].contains("460-none is withdrawn and its request.md quotes no words of the GM's")
    );
    // closed with a report already, as 369 is: nothing more
    put(&d, "specs/closed/features/460-none/report.md", "r");
    assert!(ask(&d, raises, &[&at("460-none")]).unwrap()[0].is_empty());
    // work was done under one that holds a task, and one superseded is no withdrawal: asked as ever
    for n in ["462-tasks", "463-done", "464-superseded"] {
        let got = ask(&d, owes, &[&at(n)]).unwrap();
        assert!(got[0][0].contains("has no report.md"), "{got:?}");
        assert_eq!(got[0].len(), 2, "{got:?}");
    }
}

#[test]
fn what_the_python_raised_fails_after_the_directories_before_it_are_asked() {
    let d = dir("closing-raise");
    put(&d, "specs/open/features/200-a/report.md", "");
    // a number that is no number fails on the report's line, the first directory still put to the implementation check
    let got = ask(&d, none, &["200-a", "x-b", "201-c"]).unwrap_err();
    assert!(got.starts_with("ValueError: invalid literal"), "{got}");
    let asked = std::fs::read_to_string(d.join("asked")).unwrap_or_default();
    assert!(asked.ends_with("specs/open/features/200-a"), "{asked}");
    // a carry read that fails after the report's line
    std::fs::create_dir_all(d.join("specs/open/features/300-s/spec.md")).unwrap();
    assert!(ask(&d, none, &["200-a"])
        .unwrap_err()
        .starts_with("OSError"));
}

#[test]
fn the_implementation_check_failing_fails_the_closing_check() {
    let d = dir("closing-impl");
    put(&d, "specs/open/features/200-a/report.md", "");
    // the check's own words, then the closing check's line that names it
    assert_eq!(
        ask(&d, raises, &["200-a"]).unwrap_err(),
        "ValueError: the claims are unreadable\nimpl_check.missing raised"
    );
    // a later directory's error comes after the implementation check of the earlier ones, whose own error wins
    put(&d, "specs/x-b/x", "");
    assert!(ask(&d, raises, &["200-a", "x-b"])
        .unwrap_err()
        .starts_with("ValueError: the claims are unreadable"));
}

#[test]
fn an_open_tooling_fix_holds_the_feature_until_settled() {
    let d = dir("closing-fixes");
    put(&d, "specs/open/features/200-a/report.md", "");
    assert_eq!(fix_hold(&d.join("specs/open/features/200-a")), "");
    put(
        &d,
        "specs/open/features/200-a/arbiter.jsonl",
        &format!(
            "x\n{}\n{}\n{}\n{}\n{}\n{}\n",
            json!({"trigger": "t1", "fix": "open", "tooling_fix": "one"}),
            json!({"trigger": "t1", "fix": "open", "tooling_fix": "newer"}),
            json!({"trigger": "t2", "fix": "open", "tooling_fix": "two"}),
            json!({"trigger": 3, "fix": "open", "tooling_fix": ["a"]}),
            json!({"fix_of": "t2", "status": "done"}),
            json!({"fix_of": null, "status": "declined"})
        ),
    );
    assert_eq!(
        open_fixes(&d.join("specs/open/features/200-a")),
        [("t1", "newer"), ("3", "[\"a\"]")].map(|(a, b)| (a.to_owned(), b.to_owned()))
    );
    let got = ask(&d, none, &["200-a"]).unwrap();
    assert_eq!(got[0].len(), 1);
    assert!(
        got[0][0].starts_with("the round arbiter's tooling fix is open")
            && got[0][0].contains("    t1: newer\n    3: [\"a\"]\n")
            && got[0][0].contains("make arbiter-fix-declined")
    );
}

// Two questions owed of each directory.
#[expect(clippy::unnecessary_wraps, reason = "an `ImplCheck`")]
fn two_questions(dirs: &[&Path]) -> Result<Vec<Vec<String>>, String> {
    let owed = |q: &str| format!("400-a owes its implementation check (feature 378): {q}: cite it");
    Ok(vec![vec![owed("0001"), owed("0002")]; dirs.len()])
}

// A route that only reads refuses the question no task holds, and names the command that has one hold it.
// Asserts FEATURE_CLOSES_WITH_REPORT.follow_up_held.
#[test]
fn a_question_that_an_open_task_holds_is_no_reason() {
    let d = dir("closing-held");
    put(&d, "specs/open/features/400-a/report.md", "r");
    let task = "---\nid: S1\ntitle: t\ntype: Rule text\n---\n\n- Holds: `F400 question 0001` - x\n";
    put(&d, "specs/open/standalone-tasks/S1.md", task);
    let of = || ask(&d, two_questions, &["400-a"]).unwrap();
    assert_eq!(of(), [["400-a owes its implementation check (feature 378): 0002: cite it; or leave it to a standalone task: make impl-check F=400 FILE=1"]]);
    std::fs::remove_file(d.join("specs/open/standalone-tasks/S1.md")).unwrap();
    assert_eq!(of()[0].len(), 2);
}
