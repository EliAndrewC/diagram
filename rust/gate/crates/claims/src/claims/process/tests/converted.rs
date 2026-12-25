// A conversion's judging bundle: `claims bundle --kind process --old <IDENT>` puts the ident's `decision.md` and `history.md` as they
// stood before the conversion beside its new text, and the reply's `fix: code` then names what decided it.

use std::path::Path;

use super::{has, put, run, world, DECISION, P, WAIT, WAITS};
use crate::record::testkit::git;

const OLD: &str = "docs/process/SLOW_RULE/decision.md";
const HISTORY: &str = "docs/process/SLOW_RULE/history.md";

fn bundled(root: &Path, more: &[&str]) -> (i32, String) {
    let out = root.join("b-old").to_string_lossy().into_owned();
    let mut args = vec!["bundle", "--ident", "SLOW_RULE", "--out", &out];
    args.extend(more);
    run(root, &args)
}

fn recorded(root: &Path, reply: &str) -> (i32, String) {
    put(root, "reply.txt", reply);
    let bundle = root.join("b-old").to_string_lossy().into_owned();
    let reply = root.join("reply.txt").to_string_lossy().into_owned();
    run(root, &["record", "--bundle", &bundle, "--reply", &reply])
}

// The ident converted in the working tree: `decision.md` gone, the card, the why and a new history in its place.
fn convert(root: &Path) {
    std::fs::remove_file(root.join(OLD)).unwrap();
    let card = "Builders wait four minutes, never more.\n";
    put(root, "docs/process/SLOW_RULE/CLAUDE.md", card);
    put(root, "docs/process/SLOW_RULE/why.md", "It was measured.\n");
    put(root, HISTORY, "The conversion's own.\n");
}

fn read(root: &Path, name: &str) -> String {
    std::fs::read_to_string(root.join("b-old").join(name)).unwrap_or_default()
}

// Asserts CLOSE_OUT_RUN_BY_SCRIPT.old_decision_names_the_side.
#[test]
fn a_conversion_s_bundle_holds_the_decision_it_rewrote() {
    let root = world("process-old");
    put(&root, HISTORY, "Decided by 12 T3.\n");
    let bare = format!("pub fn more() {{}}\n\n// {P} SLOW_RULE\npub fn most() {{}}\n");
    put(&root, "rust/gate/src/bare.rs", &bare);
    let page = format!("# Waits\n\n<!-- {P} SLOW_RULE -->\nFour minutes.\n");
    put(&root, "docs/process/waits.md", &page);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "ruled"]);
    let before = git(&root, &["rev-parse", "HEAD"]);
    convert(&root);
    let holds = |base: &str| {
        let (code, said) = bundled(&root, &["--old", "SLOW_RULE"]);
        assert_eq!(code, 0, "{said}");
        assert_eq!(read(&root, "idents/SLOW_RULE/old/decision.md"), DECISION);
        let history = read(&root, "idents/SLOW_RULE/old/history.md");
        assert_eq!(history, "Decided by 12 T3.\n");
        has(&read(&root, "idents/SLOW_RULE/CLAUDE.md"), "never more");
        let line =
            format!("`decision.md` and `history.md` as they stood before it (commit {base})");
        let manifest = read(&root, "MANIFEST.md");
        has(&manifest, &line);
        // the reason a file's header states, once a file; a file that opens with none, and a document, show none
        let opens = "## What rust/gate/src/rule.rs opens with\n\n```\n// The rule.\n```\n";
        assert_eq!(manifest.matches(opens).count(), 1, "{manifest}");
        assert_eq!(manifest.matches("opens with").count(), 1, "{manifest}");
    };
    // uncommitted, then committed with work landed on it since
    holds("HEAD");
    git(&root, &["add", "docs"]);
    git(&root, &["commit", "-qm", "converted"]);
    put(&root, HISTORY, "A later entry.\n");
    git(&root, &["commit", "-qam", "later"]);
    holds(before.trim());

    // without OLD=, as every other bundle, the new text alone
    let (code, said) = bundled(&root, &[]);
    assert_eq!(code, 0, "{said}");
    assert_eq!(read(&root, "idents/SLOW_RULE/old/decision.md"), "");
    let manifest = read(&root, "MANIFEST.md");
    assert!(!manifest.contains("WAS CONVERTED") && !manifest.contains("opens with"));
}

// Asserts CLOSE_OUT_RUN_BY_SCRIPT.old_decision_names_the_side.
#[test]
fn a_conversion_s_code_fault_names_what_decided_it() {
    let root = world("process-old-reply");
    let code = "DRIFTED - it waits five; fix: code; effect: slower";
    let plain = format!("VERDICT {WAIT} {code}\nVERDICT {WAITS} IN-STEP - ok\n");
    // no conversion: its text is the decision
    assert_eq!(bundled(&root, &[]).0, 0);
    let (exit, said) = recorded(&root, &plain);
    assert_eq!(exit, 0, "{said}");

    // the ident.json moved, so both are owed again
    put(&root, "docs/process/SLOW_RULE/ident.json", "{}\n");
    convert(&root);
    let (exit, said) = bundled(&root, &["--old", "SLOW_RULE"]);
    assert_eq!(exit, 0, "{said}");
    let (exit, said) = recorded(&root, &plain);
    assert_eq!(exit, 1, "{said}");
    has(&said, "names no `decided: <the old decision's");
    has(&said, &format!("no verdict for {WAIT} - still owed"));
    for note in [
        "it waits five; decided: \"wait four minutes\"; fix: code; effect: slower",
        "known (500 T7): it waits five; fix: code; effect: slower",
        "the card's never is new; fix: claim, not fix: code; effect: none",
    ] {
        let reply = format!("VERDICT {WAIT} DRIFTED - {note}\nVERDICT {WAITS} IN-STEP - ok\n");
        let (exit, said) = recorded(&root, &reply);
        assert_eq!(exit, 0, "{note}: {said}");
    }
}

#[test]
fn an_ident_no_commit_held_a_decision_of_is_refused() {
    let root = world("process-old-none");
    let (code, said) = bundled(&root, &["--old", "NEW_RULE"]);
    assert_eq!(code, 1, "{said}");
    has(
        &said,
        "no commit here ever held docs/process/NEW_RULE/decision.md",
    );
    let got = crate::claims::tests::claims(&root, &["bundle", "--old", "SLOW_RULE"]);
    assert_eq!(got.code, 2, "{}", got.stderr);
    has(&got.stderr, "argument --old: the process claims' alone");
}
