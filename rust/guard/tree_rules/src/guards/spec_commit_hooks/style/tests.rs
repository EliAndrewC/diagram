// The house-style reading of a spec agent's commit; the guard over a real repository is `super::super::tests`.

use super::{added, hits, prose, refusal, verbatim, Hit};
use crate::guards::spec_commit_hooks::Commit;

// A British word of the table, built so this file carries none bare (the push's delta check reads it).
fn word(stem: &str) -> String {
    format!("{stem}{}r", "ou")
}

#[test]
fn the_gm_s_request_and_its_parts_are_never_read() {
    // Asserts HOUSE_STYLE_CORRECTED.spec_commit_read.
    assert!(verbatim("specs/open/features/488-x/request.md"));
    assert!(verbatim("specs/open/features/488-x/request/01-first.md"));
    assert!(!verbatim("specs/open/features/488-x/request/01-first.txt"));
    assert!(!verbatim("specs/open/features/488-x/plan.md"));
    assert!(!verbatim("specs/open/features/488-x/passes/request.md"));
    assert!(!verbatim("docs/request.md"));
    // the new layout
    assert!(verbatim("specs/open/features/488-x/request.md"));
    assert!(verbatim("specs/closed/features/488-x/request/01-a.md"));
    assert!(!verbatim("specs/open/features/488-x/request/a/b.md"));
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
    // a file removed adds none, and an added line that opens with plus signs is counted as any other is
    let diff = "+++ /dev/null\n@@ -1 +0,0 @@\n-old\n+++ b/z\n@@ -0,0 +1,4 @@\n+++count\n+++ b/no path\n+++ x\n+last\n";
    assert_eq!(added(diff), vec![("z".to_owned(), vec![1, 2, 3, 4])]);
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
    assert!(hits(&c, &["specs/open/features/488-x/request.md".to_owned()]).is_empty());
    assert!(hits(&c, &["specs/open/features/488-x/plan.md".to_owned()]).is_empty());
}

#[test]
fn the_refusal_names_ten_words_and_counts_the_rest() {
    // Asserts HOUSE_STYLE_CORRECTED.spec_commit_read.
    let w = word("col");
    let many: Vec<Hit> = (1..=12)
        .map(|n| {
            (
                "specs/open/features/488-x/plan.md".to_owned(),
                n,
                w.clone(),
                "color".to_owned(),
            )
        })
        .collect();
    let text = refusal("spec-cycle", &many);
    let tenth = text.contains(&format!(
        "  specs/open/features/488-x/plan.md:10: {w} -> color"
    ));
    assert!(tenth, "{text}");
    let counted = !text.contains("plan.md:11:") && text.contains("... and 2 more");
    assert!(counted, "{text}");
    let escape = text.contains("SPEC_COMMIT_OK=") && text.contains("a spec-cycle commit");
    assert!(escape, "{text}");
    let one = refusal("spec-amend", &many[..1]);
    assert!(!one.contains("... and"), "{one}");
}

// Asserts HOUSE_STYLE_CORRECTED.spec_commit_read.
// Catches a British spelling that stood before the commit laid to the lines it adds.
#[test]
fn a_british_spelling_on_a_line_the_commit_does_not_add_is_no_hit() {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new("guard-style-old");
    let at = d.canonicalize().unwrap().to_string_lossy().into_owned();
    let git = |args: &[&str]| assert!(karo_os::testkit::git::run(&at, args).ok(), "{args:?}");
    let (path, british) = ("plan.md", word("col"));
    let write = |text: &str| std::fs::write(d.join(path), text).unwrap();
    git(&["init", "-q"]);
    write(&format!("the {british}\n"));
    git(&["add", path]);
    git(&["commit", "-q", "-m", "as it stood"]);
    write(&format!("the {british}\na new {british}\n"));
    git(&["add", path]);
    let c = Commit {
        repo: at.clone(),
        message: None,
        args: vec!["-m".to_owned(), "488: x".to_owned()],
    };
    let lines: Vec<usize> = hits(&c, &[path.to_owned()]).iter().map(|h| h.1).collect();
    assert_eq!(lines, [2]);
}
