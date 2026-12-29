// `make status-line [DRAFT=<file>]` prints the line a draft would give now and names its errors, changing nothing.

use karo_gate_core::ci::fixtures::{put, scratch};

use super::super::format::{FILE, KEPT};
use crate::asks::tests::repo;
use crate::lane::tests::ask;

#[test]
fn a_draft_s_line_is_printed_as_it_would_read_now_and_nothing_is_changed() {
    let dir = repo("lane-segment-draft");
    let root = dir.path();
    put(
        root,
        "draft.jinja",
        "{% if queued %}busy{% else %}{{ builders }} at work{% endif %}\n",
    );
    let said = ask(&["segment", "--draft", "draft.jinja"], root);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert_eq!(said.stdout, "0 at work\n");
    assert!(!root.join(".git/karo-lane").join(KEPT).exists());
    // the switch home's own file with no draft named
    put(root, FILE, "{{ builders }} here\n");
    assert_eq!(ask(&["segment", "--draft"], root).stdout, "0 here\n");
}

#[test]
fn a_draft_s_errors_are_named_beside_the_line_it_gives_now() {
    let dir = repo("lane-segment-draft-errors");
    let root = dir.path();
    let file = root.join("draft.jinja").display().to_string();
    put(root, "draft.jinja", "{{ builders }} at work{{ quued }}\n");
    let said = ask(&["segment", "--draft", &file], root);
    assert_eq!((said.code, said.stdout.as_str()), (1, "0 at work\n"));
    let want = format!("status-line: {file}: no field `quued` (the fields: builders, ");
    assert!(said.stderr.starts_with(&want), "{}", said.stderr);
    put(root, "draft.jinja", "{{ builders\n");
    let said = ask(&["segment", "--draft", &file], root);
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
    assert!(said.stderr.contains("(in status-line.jinja:1)"));
}

#[test]
fn a_draft_that_is_not_there_and_a_directory_in_no_repository_are_refused() {
    let dir = repo("lane-segment-draft-none");
    let said = ask(&["segment", "--draft", "nope.jinja"], dir.path());
    assert_eq!(said.code, 2);
    assert!(said.stderr.contains("nope.jinja: No such file"));
    let nowhere = scratch("lane-segment-draft-nowhere");
    let said = ask(&["segment", "--draft"], nowhere.path());
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (2, "status-line: no repository here\n")
    );
}
