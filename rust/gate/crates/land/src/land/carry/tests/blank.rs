//! ONE BLANK LINE BETWEEN PLAN SECTIONS, WHOEVER WRITES THEM (477 T39): `make task-add`'s section at a plan's end and the by-section
//! merge ([`super::super::sections`]) leave the same bytes. On 2026-12-07 every carry of `staging` into the coordinator's tree
//! stopped twice on plan.md (lines 404 and 520), HEAD's side one empty line, staging's none, just before a `### T<n> (` section:
//! task-add wrote a blank line of its own before the section on a plan that already ended in one (two blank lines), and the
//! by-section merge of that filing onto `staging` (8f04ede8b8, a held-back filing's single-parent commit) rebuilt it with one.

use super::super::super::unfinished::tests::repo;
use super::super::sections;
use super::{at_builder, commit, filed, git, layout};

const PLAN: &str = "specs/451-x/plan.md";

/// RED FIRST: a plan ending as task-add leaves it (its last section, then a blank line); the clone files a task by the real
/// `make task-add`, while `staging` fills the last section's words; `staging` then takes the clone's filing by section, in a commit
/// of its own (no merge with the clone's: a held-back filing's, a hand-in's). The clone's later merge of `staging` is clean, its
/// plan the one `staging` holds. On the old code the merge stopped: the clone's side held one empty line staging's lacked.
#[test]
fn a_filed_section_merged_by_section_then_merged_back_is_clean() {
    let (dir, root) = repo("carry-blank");
    let base = "# Plan\n\n### T9 (nine)\n\nIts words.\n\nIts last words.\n\n";
    commit(
        &root,
        "a plan and a quick",
        &[("Makefile", "quick:\n\t@true\n"), (PLAN, base)],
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
    filed(&clone, "[kind: local/tooling] the clone's find");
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

/// `git` in `tree`, its exit and its output, a failure kept (the fixtures' `git` asserts success).
fn git_kept(tree: &std::path::Path, args: &[&str]) -> (i32, String) {
    let out = std::process::Command::new("git")
        .args(["-c", "user.email=t@t", "-c", "user.name=t"])
        .args(args)
        .current_dir(tree)
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code().unwrap_or(-1), text)
}
