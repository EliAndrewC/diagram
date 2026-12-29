// A process ident's history in parts: history.md rolled over at the size bar for a document, its oldest entries whole in
// `history/<nn>.md`, and every reader of the history reading the parts and history.md as one text.

use super::super::DIR;
use super::layouts::{new_ident, NEW_SUMMARY};
use super::{cite, refused, run};
use crate::checks::tests::{commit, held as repo, put};
use karo_gate_core::ci::fixtures::task_files;

// `NEW_RULE` with `new_ident`'s entry (483 T06, its run under Measurements) rolled into `history/01.md` and a newer entry
// (483 T11) left in history.md.
fn rolled(tag: &str) -> karo_os::tempdir::TempDir {
    let root = repo(tag);
    new_ident(&root, "NEW_RULE");
    put(
        &root,
        &format!("{DIR}/NEW_RULE/CLAUDE.md"),
        &format!("{NEW_SUMMARY}\n\n- `the_rule`: one.\n"),
    );
    put(
        &root,
        &format!("{DIR}/NEW_RULE/history/01.md"),
        "## A choice (2026-12-08, 483 T06)\n\n- **Taken**: the choice, `the_value` measured.\n- **Measurements**:\n  - `2026-12-09T08-13-54Z` - its counts.\n",
    );
    put(
        &root,
        &format!("{DIR}/NEW_RULE/history.md"),
        "## Another (2026-12-10, 483 T11)\n\n- **Taken**: two.\n",
    );
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    root
}

#[test]
fn an_ident_s_history_rolled_into_parts_is_read_as_one() {
    let root = rolled("pi-history-parts");
    // `history_on_change`: a task named in a part alone is named
    task_files(
        &root.join("specs/open/features/483-some-feature"),
        "- [x] T06 the first, changes `NEW_RULE.the_rule`\n",
    );
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    // `--history-gaps`: an id a part names is no gap
    put(
        &root,
        "rust/guard/src/guards/some_hooks.rs",
        &format!(
            "{}// Built by 483 T06 and 483 T11.\n",
            cite("//", "NEW_RULE")
        ),
    );
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    commit(&root);
    let gaps = run(&root, &["--history-gaps", "NEW_RULE"]);
    assert!(gaps.stdout.contains("0 task id(s)"), "{}", gaps.stdout);
}

#[test]
fn each_part_is_held_to_the_history_s_form_by_its_own_path() {
    let root = rolled("pi-history-part-form");
    put(
        &root,
        &format!("{DIR}/NEW_RULE/history/02.md"),
        "a line before any entry\n",
    );
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    refused(
        &run(&root, &[]),
        "docs/process/NEW_RULE/history/02.md:1: a line before the first entry",
    );
}
