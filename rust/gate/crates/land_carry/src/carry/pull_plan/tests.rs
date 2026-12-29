// The plan driver on its own, for each file it leaves to git; what a real merge hands it is `e2e`'s.

use std::path::{Path, PathBuf};

use crate::held::repo;
use karo_gate_core::ci::fixtures::{git, put};
use karo_os::tempdir::TempDir;

use super::{driver, USAGE};

const PLAN: &str = "specs/open/features/501-x/plan.md";

// A task's unfilled stub, cut to its headings and a line of each block: alike for every task but for the id.
fn stub(id: &str) -> String {
    format!(
        "### {id} (<why: the finding or measurement that files it>)\n\n- **Approach**: <what changes>.\n\n\
         ### {id} Approach (checklist part A)\n\n1. **The goal.** <the place>\n\n**Performance work?** <no>\n\n"
    )
}

fn commit(root: &Path, plan: &str) {
    put(root, PLAN, plan);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "a plan"]);
}

// A repository whose branch `theirs` turned the plan `base` into `theirs` and whose branch checked out turned it into `ours`; and the sha
// of `theirs`.
fn sides(tag: &str, base: &str, ours: &str, theirs: &str) -> (TempDir, PathBuf, String) {
    sides_in(repo(tag), base, ours, theirs)
}

// [`sides`] in the repository `root`, of the real git (`e2e`) or held in memory.
fn sides_in(
    (dir, root): (TempDir, PathBuf),
    base: &str,
    ours: &str,
    theirs: &str,
) -> (TempDir, PathBuf, String) {
    commit(&root, base);
    git(&root, &["checkout", "-q", "-b", "theirs"]);
    commit(&root, theirs);
    git(&root, &["checkout", "-q", "-"]);
    commit(&root, ours);
    let sha = git(&root, &["rev-parse", "theirs"]).trim().to_owned();
    (dir, root, sha)
}

// The driver on `texts` (base, ours, theirs) in `root`, git naming `heads` as merged in: its exit, its words, and `%A` after.
fn drive(root: &Path, texts: [&str; 3], heads: &[&str]) -> (i32, String, String) {
    for (name, text) in ["o", "a", "b"].iter().zip(texts) {
        put(root, name, text);
    }
    let args = ["o", "a", "b", PLAN].map(str::to_owned);
    let mut env = heads.iter().map(|h| format!("GITHEAD_{h}"));
    let got = driver(&args, root, &mut env);
    let after = std::fs::read_to_string(root.join("a")).unwrap();
    (got.code, got.stderr, after)
}

// Asserts PLAN_MERGED_BY_SECTION.rest_left_to_git and PLAN_MERGED_BY_SECTION.git_merge_alone.
#[test]
fn what_the_driver_does_not_settle_is_left_to_git_untouched() {
    let base = format!("# Plan\n\n{}", stub("T30"));
    let filled = |words: &str| base.replace("<what changes>", words);
    let (ours, theirs) = (filled("ours"), filled("theirs"));
    let (_dir, root, sha) = sides("plan-driver-left", &base, &ours, &theirs);
    let left = |texts: [&str; 3], heads: &[&str], why: &str| {
        let (code, said, after) = drive(&root, texts, heads);
        assert_eq!((code, after.as_str()), (1, texts[1]));
        let opening = format!("land --merge-plan: {PLAN} left to git's merge - {why}");
        assert!(said.starts_with(&opening), "{said}");
    };
    // one section filled on both sides, differently
    left(
        [&base, &ours, &theirs],
        &[&sha],
        "both sides changed the section `### T30 (",
    );
    // a pick's driver, and an octopus's
    left([&base, &ours, &base], &[], "git names 0 commits merged in");
    left(
        [&base, &ours, &base],
        &[&sha, "b"],
        "git names 2 commits merged in",
    );
    // a virtual base holding its own bases' conflict
    let virtual_base = format!("<<<<<<< one\n{base}");
    left(
        [&virtual_base, &ours, &base],
        &[&sha],
        "the merge has 1 merge bases, or its base a conflict",
    );
}

// Asserts PLAN_MERGED_BY_SECTION.rest_left_to_git.
#[test]
fn a_section_theirs_archived_and_ours_changed_is_left_to_the_archive_s_rule() {
    let base = format!("# Plan\n\n{}{}", stub("T29"), stub("T30"));
    let ours = base.replacen("<what changes>", "ours", 1);
    let theirs = format!("# Plan\n\n{}", stub("T30"));
    let (_dir, root, _) = sides("plan-driver-archived", &base, &ours, &theirs);
    git(&root, &["checkout", "-q", "theirs"]);
    put(
        &root,
        "specs/open/features/501-x/archive/plan-done/001-T29-T29.md",
        &stub("T29"),
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "T29 ticked"]);
    let sha = git(&root, &["rev-parse", "HEAD"]).trim().to_owned();
    git(&root, &["checkout", "-q", "-"]);
    let (code, said, after) = drive(&root, [&base, &ours, &theirs], &[&sha]);
    assert_eq!((code, after.as_str()), (1, ours.as_str()));
    assert!(said.contains("one side archived `### T29 (<why"), "{said}");
}

// Asserts PLAN_MERGED_BY_SECTION.rest_left_to_git.
#[test]
fn a_wrong_call_and_a_side_that_cannot_be_read_are_refused() {
    let (_dir, root) = repo("plan-driver-call");
    let got = driver(&[], &root, &mut std::iter::empty());
    assert_eq!((got.code, got.stderr), (2, format!("{USAGE}\n")));
    let args = ["o", "a", "b", PLAN].map(str::to_owned);
    let got = driver(&args, &root, &mut ["GITHEAD_x".to_owned()].into_iter());
    assert_eq!(got.code, 1);
    assert!(
        got.stderr.contains("left to git's merge - o: "),
        "{}",
        got.stderr
    );
}

mod e2e;
