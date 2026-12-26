// One blank line between plan sections, whoever writes them. A section at a plan's end, as work from before each task was a file still
// brings one, and the by-section merge ([`super::super::sections`]) must leave the same bytes. Where one of them has a blank line more than the other, every later
// carry of `staging` into the coordinator's tree conflicts on that one empty line.

use super::super::sections;
use super::{as_a_line, at_builder, commit, git, layout};
use crate::held::{asked, repo, QUICK};

const PLAN: &str = "specs/open/features/451-x/plan.md";

// The plan ends in its last section and a blank line. The clone holds a task as a line and a section at the plan's end while
// `staging` fills in the last section. `staging` then takes the clone's filing by section in a commit of its own, not a merge with
// the clone's, as it takes a hand-in's. The clone's later merge of `staging` must be clean, and its plan the one `staging` holds.
#[test]
fn a_filed_section_merged_by_section_then_merged_back_is_clean() {
    let (dir, root) = repo("carry-blank");
    let base = "# Plan\n\n### T9 (nine)\n\nIts words.\n\nIts last words.\n\n";
    commit(
        &root,
        "a plan and a quick",
        &[("Makefile", QUICK), (PLAN, base)],
    );
    layout(&root);
    at_builder(&root);
    let clone = dir.join("clone");
    git(
        &root,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "clone",
            &clone.to_string_lossy(),
        ],
    );
    as_a_line(&clone, "T10", "[kind: mechanism/tooling] the clone's find");
    let ours = base.replace("Its words.", "Its filled words.");
    commit(&root, "staging fills T9", &[(PLAN, &ours)]);
    let theirs = std::fs::read_to_string(clone.join(PLAN)).unwrap();
    let merged = sections::merged(base, &ours, &theirs).unwrap();
    commit(&root, "the clone's filing, by section", &[(PLAN, &merged)]);
    let (rc, out) = git_kept(&clone, &["merge", "-q", "--no-edit", "main"]);
    assert_eq!(
        rc,
        0,
        "{out}\n{}",
        std::fs::read_to_string(clone.join(PLAN)).unwrap()
    );
    assert_eq!(std::fs::read_to_string(clone.join(PLAN)).unwrap(), merged);
    assert!(merged.contains("Its last words.\n\n### T10 ("), "{merged}");
}

// Runs `git` in `tree` and returns its exit and its output. A failure is returned too, where the fixtures' `git` asserts success.
fn git_kept(tree: &std::path::Path, args: &[&str]) -> (i32, String) {
    let out = asked(tree, args);
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code().unwrap_or(-1), text)
}
