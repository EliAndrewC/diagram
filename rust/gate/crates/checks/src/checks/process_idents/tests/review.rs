//! The judged standards' review bundles (feature 483 T14; spec US7 scenario 5, FR-027; plan D13): `--format-owed` lists each
//! new-layout ident the delta touches, `--format-bundle` writes one bundle an ident holding the standards and its files but its
//! runs, one dispatch line each, a check-wave at four or more; an old-layout ident is refused a bundle.

use super::super::format::STANDARDS;
use super::super::DIR;
use super::layouts::new_ident;
use super::{ident, run, GOOD};
use crate::checks::tests::{commit, put, repo};

#[test]
fn the_owed_are_the_new_layout_idents_the_delta_touches() {
    let root = repo("pf-owed");
    let out = run(&root, &["--format-owed"]);
    assert_eq!(out.code, 0);
    assert_eq!(
        out.stdout,
        "process-format-owed: no new-layout ident in the delta - none owed\n"
    );
    new_ident(&root, "NEW_RULE");
    new_ident(&root, "ALSO_RULE");
    ident(&root, "OLD_RULE", GOOD);
    let out = run(&root, &["--format-owed"]);
    assert_eq!(out.stdout, "process-format-owed: 2 owed - ALSO_RULE, NEW_RULE; make process-format-bundle writes their bundles\n");
    commit(&root);
    assert!(run(&root, &["--format-owed"]).stdout.contains("none owed"));
    // a change to one file of a committed ident owes it again
    put(&root, &format!("{DIR}/NEW_RULE/why.md"), "Why, changed.\n");
    assert!(run(&root, &["--format-owed"])
        .stdout
        .contains("1 owed - NEW_RULE;"));
    // the owed are bundled where none is named
    let out = run(&root, &["--format-bundle"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(out.stdout.contains("1 bundle(s)"), "{}", out.stdout);
    commit(&root);
    let out = run(&root, &["--format-bundle"]);
    assert_eq!(out.stdout, "process-format-bundle: no new-layout ident in the delta and none named (IDENTS=) - nothing to bundle\n");
}

#[test]
fn a_bundle_holds_the_standards_and_the_ident_s_files_but_its_runs() {
    let root = repo("pf-bundle");
    put(
        &root,
        STANDARDS,
        "- `no_title` (checked): no title.\n```\na fence in the standards\n```\n",
    );
    new_ident(&root, "NEW_RULE");
    put(
        &root,
        &format!("{DIR}/NEW_RULE/measurements/quiz/2026-12-11T00-00-00Z/answers.md"),
        "a quiz run\n",
    );
    put(
        &root,
        &format!("{DIR}/NEW_RULE/measurements/quiz/questions.md"),
        "the questions\n",
    );
    let out = run(&root, &["--format-bundle", "--idents", "NEW_RULE"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    let path = out
        .stdout
        .lines()
        .find_map(|l| l.split("Read the bundle ").nth(1))
        .and_then(|l| l.split(" and rule").next())
        .unwrap()
        .to_owned();
    assert!(path.contains("/.git/l7r-process-format/"), "{path}");
    assert!(
        out.stdout
            .contains("Dispatch each to a fresh agent, never the ident's author"),
        "{}",
        out.stdout
    );
    assert!(
        out.stdout.contains("make ledger-owed names them owed"),
        "{}",
        out.stdout
    );
    let md = std::fs::read_to_string(&path).unwrap();
    assert!(
        md.contains(&format!("BUNDLE: {path}\nIDENT: NEW_RULE\n")),
        "{md}"
    );
    assert!(
        md.contains("````text\n- `no_title` (checked): no title.\n```\na fence"),
        "{md}"
    );
    for file in [
        "CLAUDE.md",
        "why.md",
        "history.md",
        "ident.json",
        "refs.json",
        "measurements/quiz/questions.md",
    ] {
        assert!(
            md.contains(&format!("### {DIR}/NEW_RULE/{file}\n")),
            "{file}: {md}"
        );
    }
    assert!(md.contains("RUNS NOT BUNDLED (their data, no part of the format): measurements/quiz/2026-12-11T00-00-00Z/, measurements/results/2026-12-09T08-13-54Z/\n"), "{md}");
    assert!(!md.contains("a quiz run"), "{md}");
    // four or more go as a check-wave
    for n in ["A_RULE", "B_RULE", "C_RULE"] {
        new_ident(&root, n);
    }
    let out = run(
        &root,
        &[
            "--format-bundle",
            "--idents",
            "NEW_RULE,A_RULE B_RULE,C_RULE",
        ],
    );
    assert!(out.stdout.contains("4 bundle(s)"), "{}", out.stdout);
    assert!(
        out.stdout
            .contains("as a check-wave (agentType process-format"),
        "{}",
        out.stdout
    );
    assert_eq!(
        out.stdout
            .matches("Agent(subagent_type: \"process-format\"")
            .count(),
        4
    );
}

#[test]
fn an_old_layout_ident_or_a_bad_argument_is_a_usage_error() {
    let root = repo("pf-bundle-args");
    ident(&root, "OLD_RULE", GOOD);
    let out = run(&root, &["--format-bundle", "--idents", "OLD_RULE"]);
    assert_eq!(out.code, 2);
    assert!(
        out.stderr.contains("OLD_RULE is no new-layout ident"),
        "{}",
        out.stderr
    );
    assert_eq!(run(&root, &["--format-bundle", "--idents"]).code, 2);
    assert_eq!(run(&root, &["--format-owed", "--idents", "X_RULE"]).code, 2);
    let two = super::super::cli(&["--format-owed".to_owned(), "a".to_owned(), "b".to_owned()]);
    assert_eq!(two.code, 2);
}

#[test]
fn a_bundle_outside_a_repository_is_refused() {
    let dir = l7r_shared::tempdir::TempDir::new("pf-no-git");
    put(&dir, &format!("{DIR}/NEW_RULE/CLAUDE.md"), "the rule\n");
    put(&dir, &format!("{DIR}/NEW_RULE/why.md"), "why\n");
    let out = run(&dir, &["--format-bundle", "--idents", "NEW_RULE"]);
    assert_eq!(out.code, 1, "{}", out.stdout);
    assert!(
        out.stderr.contains("is in no git repository"),
        "{}",
        out.stderr
    );
}

/// `--idents` with no list and no root after it, and a bundle directory or a bundle that cannot be written (lane-411's r458: the
/// three were reached by no test).
#[test]
fn a_bare_idents_flag_and_an_unwritable_bundle_are_refused() {
    let bare = super::super::cli(&["--format-bundle".to_owned(), "--idents".to_owned()]);
    assert_eq!(bare.code, 2, "{}", bare.stdout);
    assert!(
        bare.stderr.contains("usage: l7r-gate check process-idents"),
        "{}",
        bare.stderr
    );
    // the bundles' directory blocked by a file
    let root = repo("pf-bundle-blocked");
    new_ident(&root, "NEW_RULE");
    put(&root, ".git/l7r-process-format", "a file\n");
    let out = run(&root, &["--format-bundle", "--idents", "NEW_RULE"]);
    assert_eq!(out.code, 1, "{}", out.stdout);
    assert!(out.stderr.contains("cannot be made"), "{}", out.stderr);
    // a name holding a directory writes into one the bundle never made
    let root = repo("pf-bundle-unwritable");
    put(&root, &format!("{DIR}/SUB/X/CLAUDE.md"), "the rule\n");
    put(&root, &format!("{DIR}/SUB/X/why.md"), "why\n");
    let out = run(&root, &["--format-bundle", "--idents", "SUB/X"]);
    assert_eq!(out.code, 1, "{}", out.stdout);
    assert!(
        out.stderr.contains("SUB/X.md cannot be written"),
        "{}",
        out.stderr
    );
}
