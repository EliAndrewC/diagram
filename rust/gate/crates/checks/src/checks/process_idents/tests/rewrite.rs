//! `check process-idents --cite <IDENT>` and `--cite-all`, `make process-cite [IDENT=]` (feature 483 T02, plan D6; turned round
//! by 485 T54): every citation of the ident, or of every ident with a summary, rewritten to the bare `PROCESS: <IDENT>[.<rule>]`,
//! the summary copied after it stripped - backticks, a rule, an HTML close and what follows the comment kept, other words (a
//! reason) left - and a second run changing nothing; an ident with no summary, or none at all, refused.

use super::super::DIR;
use super::{cite, ident, run, with, GOOD};
use crate::checks::tests::{put, repo};

const SAYS: &str = "builders wait four minutes";
const P: &str = "PROCESS";

fn read(root: &std::path::Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap()
}

#[test]
fn every_copied_summary_is_stripped_and_a_second_run_changes_nothing() {
    let root = repo("pi-cite");
    ident(&root, "SOME_RULE", &with("summary", &format!("\"{SAYS}\"")));
    ident(&root, "OTHER_RULE", &with("summary", "\"other words\""));
    put(
        &root,
        "rust/gate/src/a.rs",
        &format!(
            "fn a() {{}}\r\n{}    {}{}{}{}",
            cite("//!", &format!("`SOME_RULE` - {SAYS}")).replace('\n', "\r\n"),
            cite("//", &format!("SOME_RULE.a_rule - {SAYS}")),
            cite("///", "SOME_RULE - why it is so"),
            cite("//", "OTHER_RULE, SOME_RULE"),
            cite("//", "OTHER_RULE - other words"),
        ),
    );
    put(
        &root,
        "scripts/a.sh",
        cite("#", &format!("SOME_RULE - {SAYS}")).trim_end(),
    );
    put(
        &root,
        "docs/a.md",
        &format!("Text <!-- {P}: SOME_RULE - {SAYS} --> and <!-- {P}: `SOME_RULE` -->.\n"),
    );
    let first = run(&root, &["--cite", "SOME_RULE"]);
    assert_eq!(first.code, 0, "{}", first.stderr);
    assert_eq!(
        first.stdout,
        "check-process-idents: --cite SOME_RULE: 4 citation(s) stripped to the bare ident in 3 file(s); 3 already bare or carrying other words\n"
    );
    assert_eq!(
        read(&root, "rust/gate/src/a.rs"),
        format!("fn a() {{}}\r\n//! {P}: `SOME_RULE`\r\n    // {P}: SOME_RULE.a_rule\n/// {P}: SOME_RULE - why it is so\n// {P}: OTHER_RULE, SOME_RULE\n// {P}: OTHER_RULE - other words\n")
    );
    assert_eq!(read(&root, "scripts/a.sh"), format!("# {P}: SOME_RULE"));
    assert_eq!(
        read(&root, "docs/a.md"),
        format!("Text <!-- {P}: SOME_RULE --> and <!-- {P}: `SOME_RULE` -->.\n")
    );
    let again = run(&root, &["--cite", "SOME_RULE"]);
    assert_eq!(
        again.stdout,
        "check-process-idents: --cite SOME_RULE: 0 citation(s) stripped to the bare ident in 0 file(s); 7 already bare or carrying other words\n"
    );
    // the sweep takes every ident with a summary, OTHER_RULE's copy too, and skips one with none
    ident(&root, "NONE_RULE", GOOD);
    put(&root, "scripts/b.sh", &cite("#", "NONE_RULE - other words"));
    let all = run(&root, &["--cite-all"]);
    assert_eq!(all.code, 0, "{}", all.stderr);
    assert_eq!(
        all.stdout,
        "check-process-idents: --cite-all: 1 citation(s) stripped to the bare ident in 1 file(s); 8 already bare or carrying other words\n"
    );
    assert!(read(&root, "rust/gate/src/a.rs").ends_with(&format!("// {P}: OTHER_RULE\n")));
    assert_eq!(
        read(&root, "scripts/b.sh"),
        cite("#", "NONE_RULE - other words")
    );
    assert_eq!(run(&root, &[]).code, 0);
}

#[test]
fn an_ident_with_no_summary_or_no_directory_is_refused() {
    let root = repo("pi-cite-none");
    ident(&root, "SOME_RULE", GOOD);
    put(&root, "rust/gate/src/a.rs", &cite("//", "SOME_RULE"));
    let out = run(&root, &["--cite", "SOME_RULE"]);
    assert_eq!(out.code, 2);
    assert_eq!(out.stderr, format!("check-process-idents: --cite SOME_RULE: {DIR}/SOME_RULE/ident.json has no summary, so no citation copies one - nothing to strip\n"));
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
    // the sweep refuses a malformed summary before it writes anything
    let all = run(&root, &["--cite-all"]);
    assert_eq!(all.code, 2);
    assert!(
        all.stderr
            .starts_with("check-process-idents: --cite-all: BAD_RULE's summary holds -->"),
        "{}",
        all.stderr
    );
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
