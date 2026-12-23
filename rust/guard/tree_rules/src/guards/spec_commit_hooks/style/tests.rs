// The house-style reading of a spec agent's commit (477 T512); the guard over a real repository is `super::super::tests`.
// GUARD_EDIT_OK: 477 T512 - the spec-commit guard's house-style check, its tests

use super::{added, hits, prose, refusal, verbatim, Hit};
use crate::guards::spec_commit_hooks::Commit;

// A British word of the table, built so this file carries none bare (the push's delta check reads it).
fn word(stem: &str) -> String {
    format!("{stem}{}r", "ou")
}

#[test]
fn the_gm_s_request_and_its_parts_are_never_read() {
    // Asserts HOUSE_STYLE_CORRECTED.spec_commit_read.
    assert!(verbatim("specs/488-x/request.md"));
    assert!(verbatim("specs/488-x/request/01-first.md"));
    assert!(!verbatim("specs/488-x/request/01-first.txt"));
    assert!(!verbatim("specs/488-x/plan.md"));
    assert!(!verbatim("specs/488-x/passes/request.md"));
    assert!(!verbatim("docs/request.md"));
    // the new layout (498 T05)
    assert!(verbatim("specs/open/features/488-x/request.md"));
    assert!(verbatim("specs/closed/features/488-x/request/01-a.md"));
    assert!(!verbatim("specs/488-x/request/a/b.md"));
    assert!(!verbatim("specs/open/features/488-x/plan.md"));
    assert!(prose("a/b.md") && prose("a.html") && prose("a.txt") && !prose("a.json"));
}

#[test]
fn a_diff_s_added_lines_are_numbered_per_path() {
    // Asserts HOUSE_STYLE_CORRECTED.spec_commit_read.
    let diff = "diff --git a/x b/x\n--- a/x\n+++ b/x\n@@ -1 +2,2 @@\n-old\n+one\n+two\n@@ -9,0 +12 @@\n+three\n\
                +++ b/y\n@@ -0,0 +1 @@\n+four\n";
    assert_eq!(
        added(diff),
        vec![("x".to_owned(), vec![2, 3, 12]), ("y".to_owned(), vec![1])]
    );
    // a hunk with no path before it is no path's
    assert!(added("@@ -0,0 +1 @@\n+stray\n").is_empty());
}

#[test]
fn a_commit_of_the_request_alone_or_in_no_repository_finds_nothing() {
    // Asserts HOUSE_STYLE_CORRECTED.spec_commit_read.
    let c = Commit {
        repo: "/no/such/repo".to_owned(),
        message: None,
        args: vec!["-m".to_owned(), "488: x".to_owned()],
    };
    assert!(hits(&c, &["specs/488-x/request.md".to_owned()]).is_empty());
    assert!(hits(&c, &["specs/488-x/plan.md".to_owned()]).is_empty());
}

#[test]
fn the_refusal_names_ten_words_and_counts_the_rest() {
    // Asserts HOUSE_STYLE_CORRECTED.spec_commit_read.
    let w = word("col");
    let many: Vec<Hit> = (1..=12)
        .map(|n| {
            (
                "specs/488-x/plan.md".to_owned(),
                n,
                w.clone(),
                "color".to_owned(),
            )
        })
        .collect();
    let text = refusal("spec-cycle", &many);
    let tenth = text.contains(&format!("  specs/488-x/plan.md:10: {w} -> color"));
    assert!(tenth, "{text}");
    let counted = !text.contains("plan.md:11:") && text.contains("... and 2 more");
    assert!(counted, "{text}");
    let escape = text.contains("SPEC_COMMIT_OK=") && text.contains("a spec-cycle commit");
    assert!(escape, "{text}");
    let one = refusal("spec-amend", &many[..1]);
    assert!(!one.contains("... and"), "{one}");
}
