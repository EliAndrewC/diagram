//! The view of what is enforced (feature 481 T17; spec FR-006, SC-005; plan D20): `check process-idents --view`, `make guards`,
//! each citing file with its idents and what each `ident.json` gives, read on every run and written nowhere.

use super::super::DIR;
use super::{cite, ident, run, with, GOOD};
use crate::checks::tests::{put, repo};

const GUARD: &str = "rust/guard/src/guards/some_hooks.rs";

#[test]
fn a_guard_gaining_a_citation_shows_its_ident_on_the_next_run_with_no_other_edit() {
    let root = repo("pi-view");
    ident(
        &root,
        "SOME_RULE",
        &with(
            "values",
            r#"[{"name": "CAP", "value": 3, "date": "2026-12-07", "measurement": null, "at": "a.rs CAP"}]"#,
        ),
    );
    put(&root, GUARD, "fn a() {}\n");
    let before = run(&root, &["--view"]);
    assert_eq!(before.code, 0, "{}{}", before.stdout, before.stderr);
    assert!(!before.stdout.contains("SOME_RULE"), "{}", before.stdout);
    assert!(
        before.stdout.contains("0 file(s) cite 0 ident(s)"),
        "{}",
        before.stdout
    );
    put(
        &root,
        GUARD,
        &format!("{}fn a() {{}}\n", cite("//!", "SOME_RULE")),
    );
    let after = run(&root, &["--view"]);
    assert_eq!(after.code, 0, "{}{}", after.stdout, after.stderr);
    for line in [
        &format!("{GUARD}: SOME_RULE\n"),
        "  SOME_RULE\n",
        "    label: CONVENTION\n",
        r#"    values: [{"name":"CAP","value":3,"date":"2026-12-07","measurement":null,"at":"a.rs CAP"}]"#,
        r#"    triggers: [{"kind":"event","case":"the first case that arises"}]"#,
        r#"    enforcement: [{"kind":"tool","what":"make quick"}]"#,
        r#"    self_assessment: {"none":"no procedure yet"}"#,
        "1 file(s) cite 1 ident(s)",
    ] {
        assert!(after.stdout.contains(line), "{line}\n{}", after.stdout);
    }
    assert!(!after.stdout.contains("retired"), "{}", after.stdout);
    assert!(after.stderr.is_empty(), "{}", after.stderr);
}

#[test]
fn each_file_names_its_idents_once_and_guess_none_missing_broken_and_retired_are_said() {
    let root = repo("pi-view-all");
    ident(&root, "SOME_RULE", GOOD);
    ident(
        &root,
        "OLD_RULE",
        &with(
            "retired",
            r#"{"date": "2026-12-01", "replaced_by": "SOME_RULE", "why": "merged"}"#,
        ),
    );
    ident(&root, "BROKEN_RULE", "{not json");
    put(&root, &format!("{DIR}/LIST_RULE/ident.json"), "[1]");
    put(
        &root,
        GUARD,
        &[
            cite("//!", "SOME_RULE, OLD_RULE"),
            cite("//", "SOME_RULE, GUESS"),
            cite("//", "NONE"),
        ]
        .concat(),
    );
    put(
        &root,
        "scripts/a.sh",
        &[
            cite("#", "MISSING_RULE, BROKEN_RULE, LIST_RULE"),
            cite("#", "GUESS"),
        ]
        .concat(),
    );
    put(&root, "scripts/b.sh", &cite("#", "NONE"));
    let out = run(&root, &["--view"]);
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    for line in [
        "scripts/a.sh: MISSING_RULE, BROKEN_RULE, LIST_RULE\n",
        "  MISSING_RULE\n    no directory docs/process/MISSING_RULE/ - check process-idents refuses the citation\n",
        "  BROKEN_RULE\n    its ident.json does not parse: ",
        "  LIST_RULE\n    its ident.json is not a JSON object\n",
        &format!("{GUARD}: SOME_RULE, OLD_RULE\n"),
        r#"    retired: {"date":"2026-12-01","replaced_by":"SOME_RULE","why":"merged"}"#,
        "2 file(s) cite 5 ident(s)",
    ] {
        assert!(out.stdout.contains(line), "{line}\n{}", out.stdout);
    }
    for absent in ["GUESS", "NONE", "scripts/b.sh"] {
        assert!(!out.stdout.contains(absent), "{absent}\n{}", out.stdout);
    }
    assert!(
        out.stdout.find(GUARD).unwrap() < out.stdout.find("scripts/a.sh").unwrap(),
        "{}",
        out.stdout
    );
}

#[test]
fn the_view_takes_one_root_or_none() {
    let root = repo("pi-view-args");
    assert_eq!(run(&root, &["--view", "extra"]).code, 2);
}
