//! An ident's references printed on demand (feature 483 T06; spec US5 scenario 8, FR-017, SC-011; plan D10): `check process-idents
//! --refs <IDENT>`, `make process-refs IDENT=` - each citation of it, each tracked file outside its directory naming it, and each
//! tracked path and feature and task id its own tracked files name - read from the files on every run and written nowhere.

use std::process::Command;

use super::super::DIR;
use super::layouts::new_ident;
use super::{cite, ident, run, GOOD};
use crate::checks::tests::{commit, put, repo};

const GUARD: &str = "rust/guard/src/guards/some_hooks.rs";

fn porcelain(root: &std::path::Path) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["status", "--porcelain"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn the_references_are_its_citers_its_namers_and_what_its_own_files_name() {
    let root = repo("pi-refs");
    new_ident(&root, "NEW_RULE");
    ident(&root, "OTHER_RULE", GOOD);
    put(
        &root,
        &format!("{DIR}/OTHER_RULE/decision.md"),
        "Writes are held by NEW_RULE.\nNot NEW_RULE_TWO.\n",
    );
    put(&root, "docs/unrelated.md", "names NEW_RULE_TWO, not it\n");
    put(
        &root,
        GUARD,
        &format!("fn a() {{}}\n{}", cite("//", "NEW_RULE")),
    );
    put(
        &root,
        &format!("{DIR}/NEW_RULE/why.md"),
        &format!("Built in 461 T129, widened by 461 T148, T255 and 464 T84.\nSee `{DIR}/OTHER_RULE/decision.md`, the guard ({GUARD}:NAME), rust/guard/ and rust/gate/gone.rs.\nIts tool, measurements/tool.py, its own {DIR}/NEW_RULE/ and {DIR}/NEW_RULE/why.md, and 461 T148 again.\n"),
    );
    put(
        &root,
        &format!("{DIR}/NEW_RULE/measurements/tool.py"),
        "# 12345 T1 is no id here: five digits\n",
    );
    commit(&root);
    // an untracked file of its own is read for nothing
    std::fs::write(
        root.join(format!("{DIR}/NEW_RULE/untracked.md")),
        "477 T9\n",
    )
    .unwrap();
    let before = porcelain(&root);
    let out = run(&root, &["--refs", "NEW_RULE"]);
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    let why = format!("{DIR}/NEW_RULE/why.md");
    let expected = format!(
        "cited by:\n  {GUARD}:2: // {p}: NEW_RULE\n\
         named by:\n  {DIR}/OTHER_RULE/decision.md\n  {GUARD}\n\
         names:\n  {DIR}/NEW_RULE/history.md: 483 T06\n  {why}: {DIR}/OTHER_RULE/decision.md\n  {why}: rust/guard\n  {why}: {GUARD}\n  {why}: 461 T129\n  {why}: 461 T148\n  {why}: 464 T84\n\
         check-process-idents: NEW_RULE - 1 citation(s), 2 file(s) naming it outside {DIR}/NEW_RULE/, 7 reference(s) in its own tracked files; read now from the files, nothing written\n",
        p = "PROCESS"
    );
    assert_eq!(out.stdout, expected);
    assert!(out.stderr.is_empty(), "{}", out.stderr);
    assert_eq!(porcelain(&root), before);
}

#[test]
fn an_ident_referenced_by_nothing_says_none_under_each() {
    let root = repo("pi-refs-none");
    ident(&root, "LONE_RULE", GOOD);
    commit(&root);
    let out = run(&root, &["--refs", "LONE_RULE"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert_eq!(
        out.stdout,
        format!("cited by:\n  none\nnamed by:\n  none\nnames:\n  none\ncheck-process-idents: LONE_RULE - 0 citation(s), 0 file(s) naming it outside {DIR}/LONE_RULE/, 0 reference(s) in its own tracked files; read now from the files, nothing written\n")
    );
}

#[test]
fn an_ident_with_no_directory_or_no_ident_exits_2() {
    let root = repo("pi-refs-args");
    let missing = run(&root, &["--refs", "MISSING_RULE"]);
    assert_eq!(missing.code, 2);
    assert_eq!(missing.stderr, format!("check-process-idents: MISSING_RULE has no directory {DIR}/MISSING_RULE/ - name an ident that stands (ls {DIR}/)\n"));
    let bad = run(&root, &["--refs", "../x"]);
    assert_eq!(bad.code, 2);
    assert!(
        bad.stderr.contains("../x has no directory"),
        "{}",
        bad.stderr
    );
    assert_eq!(run(&root, &["--refs"]).code, 2);
    assert_eq!(run(&root, &["--refs", "--view"]).code, 2);
    assert_eq!(run(&root, &["--refs", "A_RULE", "root", "extra"]).code, 2);
}
