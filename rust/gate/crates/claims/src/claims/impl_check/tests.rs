// The implementation check on a scratch repository, where claims of a Rust unit and of a procedure section cite question 0001's findings
// page.

use std::path::Path;

use serde_json::{json, Value};

use super::{cli, missing_each, py_int, shown};
use crate::claims::tests::{fixture, record_all};
use karo_gate_core::ci::fixtures::{commit_all, put};

const SPEC: &str = "# x\n\n**Affects**: hamlet, Research Record\n";

fn ask(root: &Path, args: &[&str]) -> crate::Reply {
    cli(
        &args.iter().map(|a| (*a).to_owned()).collect::<Vec<_>>(),
        root,
    )
}

// A feature `NNN-x` tagged `research record`, with a commit under `subject` that changes question 0001's findings page.
fn feature(root: &Path, n: &str, subject: &str) -> std::path::PathBuf {
    put(root, &format!("specs/open/features/{n}-x/spec.md"), SPEC);
    commit_all(root, "the spec");
    let page = format!("research/{}/0001-gap.html", "questions");
    let body = std::fs::read_to_string(root.join(&page)).unwrap();
    put(root, &page, &format!("{body}<p>More.</p>\n"));
    commit_all(root, subject);
    root.join(format!("specs/open/features/{n}-x"))
}

#[test]
fn a_research_feature_owes_each_question_its_claims_or_its_line() {
    // Asserts RESEARCH_CLAIMS_CHECKED.closes_checked.
    let root = fixture("impl-check");
    let d = feature(&root, "500", "Feature 500: the gap");
    // every claim citing 0001 is new to the index, so owed its check
    let got = ask(&root, &["500"]);
    assert_eq!(got.code, 1, "{}{}", got.stdout, got.stderr);
    assert!(got.stdout.starts_with(
        "impl-check: 500-x changed 1 question(s): 0001\n  0001: 3 claim(s) cite it, 3 owed the check\n      -              "
    ));
    assert!(got.stdout.ends_with("  (owed)\nimpl-check: 1 missing\n"));
    // the closing check's question, in process and in command form, prefixed with the feature
    let each = missing_each(&[&d, &root.join("specs/open/features/500-x")]).unwrap();
    assert_eq!(each.len(), 2);
    assert!(each[0][0]
        .starts_with("500-x owes its implementation check (feature 378): 0001: 3 claim(s)"));
    let json_form = ask(&root, &["--missing-json", &d.to_string_lossy()]);
    assert_eq!(
        serde_json::from_str::<Value>(&json_form.stdout).unwrap(),
        json!(each[..1])
    );
    assert_eq!(ask(&root, &["--missing-json"]).stdout, "[]\n");
    // and it is the same of a feature moved to the folder of its state, whose claims stand in the same repository
    let to = root.join("specs/closed/features/500-x");
    std::fs::create_dir_all(to.parent().unwrap()).unwrap();
    std::fs::rename(&d, &to).unwrap();
    assert_eq!(missing_each(&[&to]).unwrap(), each[..1]);
}

// The cases below each have a tree of their own, so that each reads only the index it writes and stays quick.

#[test]
fn a_research_feature_whose_claims_are_recorded_owes_nothing() {
    // Asserts RESEARCH_CLAIMS_CHECKED.closes_checked.
    let root = fixture("impl-check-done");
    let d = feature(&root, "500", "Feature 500: the gap");
    // each claim recorded IN-STEP: nothing owed, its verdict shown
    record_all(&root);
    let done = ask(&root, &[&d.to_string_lossy()]);
    assert_eq!(done.code, 0, "{}{}", done.stdout, done.stderr);
    assert!(done.stdout.contains("\n      IN-STEP        "));
    assert!(done.stdout.ends_with("impl-check: nothing missing\n"));
}

#[test]
fn an_index_row_with_no_verdict_or_of_the_wrong_kind_and_a_broken_index() {
    let root = fixture("impl-check-index");
    let d = feature(&root, "500", "Feature 500: the gap");
    let r = root.to_string_lossy().into_owned();
    // an index row with no verdict is shown as none
    put(&root, "docs/generated/claims-index.json", "{\"x\": {}}\n");
    assert_eq!(ask(&root, &["500"]).code, 1);
    // an index row that is no object is an error
    put(&root, "docs/generated/claims-index.json", "{\"a\": 3}\n");
    let bad = ask(&root, &["500"]);
    assert_eq!((bad.code, bad.stdout.as_str()), (1, ""));
    assert!(bad.stderr.contains("AttributeError: 'int' object"));
    // so is a broken index, for the closing check's question too
    put(&root, "docs/generated/claims-index.json", "{");
    assert!(ask(&root, &["500"]).stderr.contains("JSONDecodeError"));
    assert!(missing_each(&[&d]).is_err());
    let raised = ask(&root, &["--missing-json", &d.to_string_lossy()]);
    assert_eq!((raised.code, raised.stdout.as_str()), (1, ""));
    // a directory with no feature in it owes nothing
    assert_eq!(ask(&root, &["--missing-json", &r]).stdout, "[[]]\n");
}

#[test]
fn a_question_no_code_decides_is_closed_by_its_searched_line() {
    // Asserts RESEARCH_CLAIMS_CHECKED.closes_checked.
    let root = fixture("impl-check-none");
    // a subject in the `NNN:` form with a leading zero; the claims that cited 0001 are moved to another page, so none cites it
    let d = feature(&root, "501", "0501: the gap");
    for rel in ["rust/phases/src/lib.rs", "map-data/buildings/drawing.md"] {
        let text = std::fs::read_to_string(root.join(rel)).unwrap();
        put(&root, rel, &text.replace("0001-gap", "0002-other"));
    }
    let got = ask(&root, &["501"]);
    assert_eq!(got.code, 1);
    assert!(got
        .stdout
        .contains("  0001: no claim cites it, and implementation-check.md has no line for it\n"));
    put(
        &root,
        "specs/open/features/501-x/implementation-check.md",
        "- 0001: no code implements it - not built\r\n",
    );
    let said = ask(&root, &["501"]);
    assert!(said.stdout.contains(
        "  0001: no code implements it - not built  (says nothing of what was searched)\n"
    ));
    assert_eq!(said.code, 1);
    put(
        &root,
        "specs/open/features/501-x/implementation-check.md",
        "- 0001: no code implements it - not built\n- 0001: no code implements it - not built; searched: the grep\n",
    );
    let ok = ask(&root, &[&d.to_string_lossy()]);
    assert_eq!(ok.code, 0, "{}{}", ok.stdout, ok.stderr);
    assert!(ok
        .stdout
        .contains("  0001: no code implements it - not built; searched: the grep\n"));
}

#[test]
fn what_owes_nothing_and_what_cannot_be_read() {
    let root = fixture("impl-check-forms");
    // with no argument, the usage line
    let usage = ask(&root, &[]);
    assert_eq!((usage.code, usage.stdout.as_str()), (2, ""));
    assert!(usage.stderr.starts_with("impl_check.py <feature dir>"));
    // a number that no directory has is read as a path, and nothing there is tagged
    assert_eq!(
        ask(&root, &["777"]).stdout,
        "impl-check: 777 is not tagged `research record` - nothing is owed\n"
    );
    assert_eq!(ask(&root, &["-5"]).code, 0);
    assert_eq!(
        ask(&root, &[""]).stdout,
        "impl-check:  is not tagged `research record` - nothing is owed\n"
    );
    // a word that is neither a number nor a directory is an error
    let bad = ask(&root, &["nope"]);
    assert_eq!((bad.code, bad.stdout.as_str()), (1, ""));
    assert!(bad.stderr.contains("invalid literal for int()"));
    // a spec with no `**Affects**` line is untagged
    put(&root, "specs/open/features/503-x/spec.md", "# x\n");
    assert!(ask(&root, &["503"]).stdout.contains("503-x is not tagged"));
    // a tagged feature whose commits changed no findings page owes nothing
    put(&root, "specs/open/features/502-x/spec.md", SPEC);
    commit_all(&root, "502: a spec only");
    assert_eq!(
        ask(&root, &["502"]).stdout,
        "impl-check: 502-x's commits changed no question's findings - nothing is owed\n"
    );
    // a tagged directory whose name is no number is an error
    put(&root, "specs/abc-x/spec.md", SPEC);
    assert!(ask(&root, &[&root.join("specs/abc-x").to_string_lossy()])
        .stderr
        .contains("ValueError"));
    // a path with no grandparent
    assert_eq!(
        missing_each(&[Path::new("/")]),
        Err("IndexError: 1".to_owned())
    );
}

#[test]
fn a_verdict_is_printed_as_the_python_formatted_it() {
    let shows = |v: Value| shown(&v);
    assert_eq!(shows(json!("DRIFTED")), Ok("DRIFTED".to_owned()));
    for falsy in [
        json!(""),
        json!(null),
        json!(false),
        json!(0),
        json!([]),
        json!({}),
    ] {
        assert_eq!(shows(falsy), Ok("-".to_owned()));
    }
    assert_eq!(shows(json!(true)), Ok("1".to_owned()));
    assert_eq!(shows(json!(2.5)), Ok("2.5".to_owned()));
    assert!(shows(json!([1])).unwrap_err().contains("list"));
    assert!(shows(json!({"a": 1})).unwrap_err().contains("dict"));
    assert_eq!(py_int(" +1_2 "), Ok(12));
    assert!(py_int("1__2").is_err());
    assert!(py_int("_1").is_err());
    assert!(py_int("99999999999999999999999999999999999999999").is_err());
    assert_eq!(
        [json!(null), json!(1.5), json!("s"), json!([]), json!({})]
            .iter()
            .map(super::py_type)
            .collect::<Vec<_>>(),
        ["'NoneType'", "'float'", "'str'", "'list'", "'dict'"]
    );
    assert_eq!(super::py_type(&json!(true)), "'bool'");
}

// `FILE=1` files what no standalone task holds, once; what is held is still counted as missing, and the task named.
// The claims citing the question are written and owe their check alone, so the task is the session's, as `report` words what is owed.
// Asserts FEATURE_CLOSES_WITH_REPORT.follow_up_held.
#[test]
fn what_is_missing_is_filed_once_and_counted_still() {
    let root = fixture("impl-check-file");
    let d = feature(&root, "500", "500: the gap");
    let got = ask(&root, &["500", "--file"]);
    assert_eq!(got.code, 0, "{}", got.stderr);
    assert_eq!(got.stdout, "impl-check: S1 filed for the session, held from the builders: it holds the claims round on 1 question(s) that 500-x closes without\n");
    let held = ask(&root, &["500"]);
    assert_eq!(held.code, 1);
    assert!(
        held.stdout
            .ends_with("impl-check: 1 missing, 1 held by S1\n"),
        "{}",
        held.stdout
    );
    assert_eq!(missing_each(&[&d]).unwrap()[0].len(), 1);
    let again = ask(&root, &["500", "--file"]);
    assert_eq!(
        again.stdout,
        "impl-check: nothing to file: what is missing, if anything, a task holds\n"
    );
    let bad = ask(&root, &["no-feature", "--file"]);
    assert_eq!(bad.code, 1);
}
