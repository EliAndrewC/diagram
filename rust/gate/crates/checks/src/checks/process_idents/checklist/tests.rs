// The checklist tag on scratch trees (479 T07's fixtures). A tag is written through [`tag`], never as a literal, so this file holds
// none of its own for the real tree's run to read.

use std::path::Path;

use super::super::cli;
use super::BASELINE;
use crate::checks::tests::{based, commit, put, repo};
use crate::checks::Outcome;

// A checklist's HTML comment naming `words`.
fn tag(words: &str) -> String {
    format!("<!-- {}: {words} -->\n", "PROCESS")
}

// A baseline row for the checklist at `file`.
fn row(file: &str) -> String {
    format!("{{\"kind\": \"checklist\", \"file\": \"{file}\"}}\n")
}

fn run(root: &Path) -> Outcome {
    cli(&[root.display().to_string()])
}

#[test]
fn an_untagged_checklist_is_refused_and_a_tagged_one_passes() {
    let root = repo("pi-checklist");
    put(
        &root,
        "docs/new-checklist.md",
        "# A checklist\n\n- [ ] a step\n",
    );
    put(&root, ".specify/templates/x-checklist.md", "- [ ] a step\n");
    put(
        &root,
        "docs/process/notes/self-assessment.md",
        "- [ ] a step\n",
    );
    put(&root, "docs/placeholder-checklist.md", &tag("<IDENT>"));
    // not checklists: no `checklist` in the name, not Markdown, under no home of checklists
    put(&root, "docs/notes.md", "- [ ] a step\n");
    put(&root, "docs/checklist.txt", "- [ ] a step\n");
    put(&root, "specs/1-x/a-checklist.md", "- [ ] a step\n");
    let out = run(&root);
    assert_eq!(out.code, 1, "{}", out.stdout);
    for path in [
        "docs/new-checklist.md",
        ".specify/templates/x-checklist.md",
        "docs/process/notes/self-assessment.md",
        "docs/placeholder-checklist.md",
    ] {
        assert!(
            out.stderr.contains(&format!(
                "{path} is a checklist with no PROCESS tag - tag it"
            )),
            "{}",
            out.stderr
        );
    }
    for path in ["docs/notes.md", "checklist.txt", "specs/1-x"] {
        assert!(!out.stderr.contains(path), "{}", out.stderr);
    }
    put(&root, "docs/new-checklist.md", &tag("GUESS"));
    put(&root, ".specify/templates/x-checklist.md", &tag("NONE"));
    put(
        &root,
        "docs/process/notes/self-assessment.md",
        &tag("GUESS"),
    );
    put(&root, "docs/placeholder-checklist.md", &tag("GUESS"));
    let out = run(&root);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(
        out.stdout
            .contains("4 checklist(s), 0 untagged in the baseline"),
        "{}",
        out.stdout
    );
}

// A checklist the walk does not reach has its tag judged as any citation is: an ident with no directory is refused.
#[test]
fn a_tag_outside_the_walk_is_judged_too() {
    let root = repo("pi-checklist-walk");
    put(&root, ".specify/a-checklist.md", &tag("NO_SUCH_RULE"));
    put(
        &root,
        "docs/process/notes/self-assessment.md",
        &tag("lower_case"),
    );
    let out = run(&root);
    assert_eq!(out.code, 1, "{}", out.stdout);
    assert!(
        out.stderr
            .contains(".specify/a-checklist.md:1 cites NO_SUCH_RULE, which has no directory"),
        "{}",
        out.stderr
    );
    assert!(
        out.stderr.contains(
            "docs/process/notes/self-assessment.md:1 cites lower_case, not an ident's form"
        ),
        "{}",
        out.stderr
    );
    assert!(!out.stderr.contains("no PROCESS tag"), "{}", out.stderr);
    // under docs/ the walk reads it already: one refusal, not two
    let docs = repo("pi-checklist-docs");
    put(&docs, "docs/a-checklist.md", &tag("NO_SUCH_RULE"));
    let err = run(&docs).stderr;
    let n = err.matches("cites NO_SUCH_RULE").count();
    assert_eq!(n, 1, "{err}");
}

#[test]
fn a_baselined_checklist_passes_and_its_row_goes_once_it_is_tagged_or_gone() {
    let root = repo("pi-checklist-base");
    put(&root, "docs/old-checklist.md", "- [ ] a step\n");
    put(&root, "docs/gone-checklist.md", "- [ ] a step\n");
    // a settings row (479 T06's), its knob standing: another kind's, passed over
    put(&root, "Makefile", "OTHER_CHECKLIST = 3\n");
    put(
        &root,
        BASELINE,
        &format!(
            "{}{}{{\"kind\": \"knob\", \"file\": \"Makefile\", \"name\": \"OTHER_CHECKLIST\", \"init\": \"3\"}}\nnot json\n",
            row("docs/old-checklist.md"),
            row("docs/gone-checklist.md")
        ),
    );
    let out = run(&root);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(
        out.stdout
            .contains("2 checklist(s), 2 untagged in the baseline"),
        "{}",
        out.stdout
    );
    // committed, then deleted: git still lists the gone one, which is read as gone
    commit(&root);
    put(&root, "docs/old-checklist.md", &tag("GUESS"));
    std::fs::remove_file(root.join("docs/gone-checklist.md")).unwrap();
    let out = run(&root);
    assert_eq!(out.code, 1, "{}", out.stdout);
    assert!(out.stderr.contains(&format!("{BASELINE} lists the checklist docs/old-checklist.md, which now carries its tag - take its line out")), "{}", out.stderr);
    assert!(out.stderr.contains(&format!("{BASELINE} lists the checklist docs/gone-checklist.md, which is no longer found - take its line out")), "{}", out.stderr);
    assert!(!out.stderr.contains("OTHER_CHECKLIST"), "{}", out.stderr);
}

// The baseline only shrinks: a row the merge base's copy lacks is refused; with no baseline at the base, the first one is free.
#[test]
fn a_row_the_merge_base_lacks_is_refused() {
    let root = repo("pi-checklist-grow");
    put(&root, "docs/a-checklist.md", "- [ ] a step\n");
    commit(&root);
    based(&root);
    put(&root, BASELINE, &row("docs/a-checklist.md"));
    assert_eq!(run(&root).code, 0);
    commit(&root);
    based(&root);
    put(&root, "docs/b-checklist.md", "- [ ] a step\n");
    put(
        &root,
        BASELINE,
        &format!(
            "{}{}",
            row("docs/a-checklist.md"),
            row("docs/b-checklist.md")
        ),
    );
    let out = run(&root);
    assert_eq!(out.code, 1, "{}", out.stdout);
    assert!(out.stderr.contains(&format!("{BASELINE} gained the checklist docs/b-checklist.md, which the merge base's copy does not list - the baseline only shrinks")), "{}", out.stderr);
    assert!(
        !out.stderr
            .contains("gained the checklist docs/a-checklist.md"),
        "{}",
        out.stderr
    );
}

// 496 T18: our templates stand under `.tooling/`, each a link at its old path, which is no second checklist.
#[test]
fn a_checklist_in_the_tooling_home_is_judged_once_and_its_old_link_is_not() {
    let root = repo("pi-checklist-link");
    put(&root, ".tooling/templates/x-checklist.md", "- [ ] a step\n");
    std::fs::create_dir_all(root.join(".specify/templates")).unwrap();
    std::os::unix::fs::symlink(
        "../../.tooling/templates/x-checklist.md",
        root.join(".specify/templates/x-checklist.md"),
    )
    .unwrap();
    let err = run(&root).stderr;
    let untagged = err.contains("x-checklist.md is a checklist with no PROCESS tag");
    assert!(untagged, "{err}");
    assert!(!err.contains(".specify/"), "{err}");
}
