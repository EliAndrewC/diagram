//! `check process-idents --cite <IDENT>`, `make process-cite` (feature 483 T02; spec US2 scenarios 3 and 4, FR-008, SC-005; plan
//! D6): every citation of the ident rewritten from its ident.json to carry its summary - a one-ident line's words replaced, a
//! several-ident line split, the ident on a new line above carrying the summary and the rest left bare - and a second run changing
//! nothing; an ident with no summary, or none at all, refused.

use super::super::DIR;
use super::{cite, ident, run, with, GOOD};
use crate::checks::tests::{put, repo};

const SAYS: &str = "builders wait four minutes";
const P: &str = "PROCESS";

fn read(root: &std::path::Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap()
}

#[test]
fn every_citation_is_rewritten_and_a_second_run_changes_nothing() {
    let root = repo("pi-cite");
    ident(&root, "SOME_RULE", &with("summary", &format!("\"{SAYS}\"")));
    ident(&root, "OTHER_RULE", GOOD);
    put(
        &root,
        "rust/gate/src/a.rs",
        &format!(
            "fn a() {{}}\r\n{}    {}{}{}",
            cite("//!", "`SOME_RULE`"),
            cite("//", "OTHER_RULE, SOME_RULE - why"),
            cite("///", &format!("SOME_RULE - {SAYS}")),
            cite("//", "OTHER_RULE"),
        ),
    );
    put(
        &root,
        "scripts/a.sh",
        &format!("echo\n{}", cite("#", "SOME_RULE (old words)").trim_end()),
    );
    put(
        &root,
        "docs/a.md",
        &format!("Text <!-- {P}: SOME_RULE --> and <!-- {P}: `SOME_RULE`, OTHER_RULE -->.\n"),
    );
    let first = run(&root, &["--cite", "SOME_RULE"]);
    assert_eq!(first.code, 0, "{}", first.stderr);
    assert_eq!(
        first.stdout,
        "check-process-idents: --cite SOME_RULE: 5 citation(s) rewritten in 3 file(s), 2 of them split onto a line of their own; 1 already carried the summary\n"
    );
    assert_eq!(
        read(&root, "rust/gate/src/a.rs"),
        format!("fn a() {{}}\r\n//! {P}: `SOME_RULE` - {SAYS}\n    // {P}: SOME_RULE - {SAYS}\n    // {P}: OTHER_RULE - why\n/// {P}: SOME_RULE - {SAYS}\n// {P}: OTHER_RULE\n")
    );
    assert_eq!(
        read(&root, "scripts/a.sh"),
        format!("echo\n# {P}: SOME_RULE - {SAYS}")
    );
    assert_eq!(
        read(&root, "docs/a.md"),
        format!("<!-- {P}: `SOME_RULE` - {SAYS} -->\nText <!-- {P}: SOME_RULE - {SAYS} --> and <!-- {P}: OTHER_RULE -->.\n")
    );
    assert_eq!(run(&root, &[]).code, 0);
    let again = run(&root, &["--cite", "SOME_RULE"]);
    assert_eq!(
        again.stdout,
        "check-process-idents: --cite SOME_RULE: 0 citation(s) rewritten in 0 file(s), 0 of them split onto a line of their own; 6 already carried the summary\n"
    );
    assert_eq!(read(&root, "docs/a.md").lines().count(), 2);
}

#[test]
fn an_ident_with_no_summary_or_no_directory_is_refused() {
    let root = repo("pi-cite-none");
    ident(&root, "SOME_RULE", GOOD);
    put(&root, "rust/gate/src/a.rs", &cite("//", "SOME_RULE"));
    let out = run(&root, &["--cite", "SOME_RULE"]);
    assert_eq!(out.code, 2);
    assert_eq!(out.stderr, format!("check-process-idents: --cite SOME_RULE: {DIR}/SOME_RULE/ident.json has no summary - write \"summary\": the rule in one line of about 80 characters, then run it again (483 plan D5)\n"));
    assert_eq!(read(&root, "rust/gate/src/a.rs"), cite("//", "SOME_RULE"));
    ident(&root, "BAD_RULE", &with("summary", "\"a --> b\""));
    let bad = run(&root, &["--cite", "BAD_RULE"]);
    assert_eq!(bad.code, 2);
    assert!(
        bad.stderr.contains("BAD_RULE's summary holds -->"),
        "{}",
        bad.stderr
    );
    let gone = run(&root, &["--cite", "NO_RULE"]);
    assert_eq!(gone.code, 2);
    assert_eq!(gone.stderr, format!("check-process-idents: --cite NO_RULE: {DIR}/NO_RULE/ident.json cannot be read - name an ident with a directory\n"));
    ident(&root, "JUNK_RULE", "{not json");
    assert!(run(&root, &["--cite", "JUNK_RULE"])
        .stderr
        .contains("JUNK_RULE/ident.json cannot be read"));
}

#[test]
fn cite_wants_its_ident() {
    let out = super::super::cli(&["--cite".to_owned()]);
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("--cite IDENT"), "{}", out.stderr);
    assert_eq!(
        super::super::cli(&["--cite".to_owned(), "--view".to_owned()]).code,
        2
    );
}
