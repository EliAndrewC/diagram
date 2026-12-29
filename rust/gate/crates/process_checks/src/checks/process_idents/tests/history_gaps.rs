// `history_on_change`'s mechanical half: `check process-idents --history-gaps <IDENT>`, `make process-history-gaps IDENT=`, lists
// each `<feature> T<n>` the citing files its `refs.json` lists (their tests too) name and its history.md does not, each with the
// files naming it and its task line.

use super::super::history_gaps::{cut, LINE_SHOWN};
use super::super::DIR;
use super::layouts::new_ident;
use super::{cite, ident, run, GOOD};
use crate::checks::tests::{commit, held as repo, put};
use karo_gate_core::ci::fixtures::task_files;

const GUARD: &str = "rust/guard/src/guards/some_hooks.rs";

#[test]
fn each_id_its_citing_code_and_tests_name_and_its_history_does_not_is_listed() {
    let root = repo("pi-history-gaps");
    // history.md names 483 T06 (`new_ident`'s entry)
    new_ident(&root, "NEW_RULE");
    put(
        &root,
        GUARD,
        &format!(
            "{}// Built by 483 T06, widened by 461 T148, T255 and 464 T84.\n",
            cite("//", "NEW_RULE")
        ),
    );
    put(
        &root,
        "rust/guard/src/guards/some_hooks/tests.rs",
        "// 464 T84 pinned, and 481 T9\n",
    );
    put(
        &root,
        "rust/guard/src/guards/some_hooks/tests/more.rs",
        "// 481 T10\n",
    );
    // a module beside the tests, not a test: not read
    put(
        &root,
        "rust/guard/src/guards/some_hooks/other.rs",
        "// 470 T1\n",
    );
    // the Makefile and a document cite it too, and are left out
    put(
        &root,
        "Makefile",
        &format!("{}# 477 T2\n", cite("#", "NEW_RULE")),
    );
    put(
        &root,
        "scripts/make/x.mk",
        &format!("{}# 477 T3\n", cite("#", "NEW_RULE")),
    );
    put(
        &root,
        "docs/process/loop.md",
        &format!("{}477 T1\n", cite("<!--", "NEW_RULE -->")),
    );
    task_files(
        &root.join("specs/open/features/461-some-feature"),
        "- [x] T148 the wait widened to files\n- [ ] T255 open\n",
    );
    // the uncited ident is no citer of this one
    ident(&root, "OTHER_RULE", GOOD);
    commit(&root);
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    let out = run(&root, &["--history-gaps", "NEW_RULE"]);
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    assert!(out.stderr.is_empty(), "{}", out.stderr);
    assert_eq!(
        out.stdout,
        format!(
            "check-process-idents: NEW_RULE: 5 task id(s) its citing code names that {DIR}/NEW_RULE/history.md does not, of 6 named there (1 in history.md) - weigh each that changed a rule in an entry, call the rest no change in the source notes (history_on_change); read 3 file(s), left out 3: Makefile, docs/process/loop.md, scripts/make/x.mk\n\
             - 461 T148 ({GUARD}): specs/open/features/461-some-feature/tasks/closed/F461.T148.md: - [x] T148 [touches: none] the wait widened to files verify: DONE.\n\
             - 461 T255 ({GUARD}): specs/open/features/461-some-feature/tasks/F461.T255.md: - [ ] T255 [touches: none] open\n\
             - 464 T84 ({GUARD}, rust/guard/src/guards/some_hooks/tests.rs): no task line found\n\
             - 481 T9 (rust/guard/src/guards/some_hooks/tests.rs): no task line found\n\
             - 481 T10 (rust/guard/src/guards/some_hooks/tests/more.rs): no task line found\n"
        )
    );
}

#[test]
fn an_ident_with_no_gap_says_so() {
    let root = repo("pi-history-gaps-none");
    new_ident(&root, "NEW_RULE");
    put(
        &root,
        GUARD,
        &format!("{}// 483 T06\n", cite("//", "NEW_RULE")),
    );
    // a test a level down is read; a script citing it has no tests beside it
    put(
        &root,
        "rust/guard/src/guards/some_hooks/tests/deep/case.rs",
        "// 483 T06\n",
    );
    put(
        &root,
        "scripts/some.sh",
        &format!("{}# 483 T06\n", cite("#", "NEW_RULE")),
    );
    commit(&root);
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    let out = run(&root, &["--history-gaps", "NEW_RULE"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert_eq!(
        out.stdout,
        format!("check-process-idents: NEW_RULE: 0 task id(s) its citing code names that {DIR}/NEW_RULE/history.md does not, of 1 named there (1 in history.md) - weigh each that changed a rule in an entry, call the rest no change in the source notes (history_on_change); read 3 file(s), left out 0\n")
    );
}

#[test]
fn a_long_task_line_is_cut() {
    let long = "x".repeat(LINE_SHOWN + 5);
    assert_eq!(cut(&long), format!("{}...", "x".repeat(LINE_SHOWN)));
    assert_eq!(cut("short"), "short");
}

#[test]
fn an_old_layout_ident_an_unknown_one_or_a_missing_refs_json_exits_2() {
    let root = repo("pi-history-gaps-usage");
    ident(&root, "OLD_RULE", GOOD);
    new_ident(&root, "NEW_RULE");
    std::fs::remove_file(root.join(format!("{DIR}/NEW_RULE/refs.json"))).unwrap();
    let old = run(&root, &["--history-gaps", "OLD_RULE"]);
    assert_eq!(old.code, 2);
    assert!(old.stderr.contains("of the old layout"), "{}", old.stderr);
    let unknown = run(&root, &["--history-gaps", "NO_SUCH_RULE"]);
    assert_eq!(unknown.code, 2);
    assert!(
        unknown.stderr.contains("has no directory"),
        "{}",
        unknown.stderr
    );
    let missing = run(&root, &["--history-gaps", "NEW_RULE"]);
    assert_eq!(missing.code, 2);
    assert!(
        missing.stderr.contains("make process-refs IDENT=NEW_RULE"),
        "{}",
        missing.stderr
    );
}

// Catches a standalone task that the citing code names left off the list, and an `S9` that names no filed task put on it.
#[test]
fn a_standalone_task_is_listed_where_one_is_filed() {
    let root = repo("pi-history-gaps-standalone");
    new_ident(&root, "NEW_RULE");
    let code = format!("{}// By S2, on an S9 disk.\n", cite("//", "NEW_RULE"));
    put(&root, GUARD, &code);
    let own = "specs/closed/standalone-tasks/S2.md";
    put(
        &root,
        own,
        "---\nid: S2\ntitle: two\ntype: Lane\n---\n\nWhy.\n",
    );
    commit(&root);
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    let out = run(&root, &["--history-gaps", "NEW_RULE"]);
    let line = format!("- standalone S2 ({GUARD}): {own}: - [x] S2 [touches: none] two\n");
    assert!(out.stdout.ends_with(&line), "{}", out.stdout);
    assert!(!out.stdout.contains("S9"), "{}", out.stdout);
}
