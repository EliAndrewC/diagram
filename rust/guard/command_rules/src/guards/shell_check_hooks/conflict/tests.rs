// `conflict.rs`'s cases: the shapes it refuses and the near misses it passes.
// GUARD_EDIT_OK: 477 T549 - the new rule's own tests

use super::cut_conflict;

fn cut(cmd: &str) -> bool {
    cut_conflict(cmd).is_some()
}

// The coordinator's carry of 477 T515 (2026-12-14) and the shapes the transcripts since 2026-12-01 hold.
#[test]
fn a_merge_cherry_pick_or_revert_piped_into_a_cutter_is_refused() {
    for cmd in [
        "git cherry-pick 54994cc07d d910852e54 2>&1 | tail -10",
        "cd /diagram/.worktrees/coordinator && git -C . merge --no-edit refs/heads/staging 2>&1 | tail -3",
        "git revert --no-edit abc123 | head -5",
        "git merge staging 2>&1 | grep -v Auto",
        "git -c core.editor=true cherry-pick x | sort | tail -2",
        "/usr/bin/git merge x |& tail",
        "timeout 60 git merge x | egrep CONFLICT",
        "git merge x 2>&1 | tail -3; git log --oneline -1",
        "git cherry-pick --continue 2>&1 | tail -3",
        // a group's output: a subshell's or a brace group's, past a later stage too (its plan review, 2026-12-18)
        "(git merge x) | tail",
        "(cd /t && git merge x 2>&1) | tail -3",
        "{ git merge x; } 2>&1 | head -5",
        "{ git merge x; echo done; } | sort | grep -v Auto",
        "(git status; (git revert y)) | tail",
        "(git merge x) 2>&1 | tail -3",
    ] {
        assert!(cut(cmd), "{cmd}");
    }
    let said = cut_conflict("git -C /t cherry-pick abc | tail").unwrap_or_default();
    let named = said.contains("`git cherry-pick` piped into `tail`");
    assert!(named, "{said}");
}

#[test]
fn a_near_miss_passes() {
    for cmd in [
        "git cherry-pick --abort; git status --short | head -2",
        "git merge --abort && git status --short | head -3",
        "git -C . revert --abort; git -C . status --short | head -2",
        "git merge --ff-only staging 2>&1 | tail -3",
        "git merge --no-edit staging > .git/merge.log 2>&1; tail -3 .git/merge.log",
        "git merge-base HEAD x | head -1",
        "git log --merges | head",
        "grep -n 'git merge x | tail' notes.md",
        "echo \"git merge x | tail\"",
        "git merge x 2>&1 | tee /tmp/m.log",
        "git merge x 2>&1 | tail -3; git diff --name-only --diff-filter=U",
        "git -C . cherry-pick a b 2>&1 | tail -2 && git -C . diff --name-only --diff-filter=U",
        "git merge x",
        "git merge x > /tmp/m.log 2>&1 | tail -3",
        "git merge x &>/tmp/m.log | tail -3",
        "git merge x 2>&1 | tail -3; git diff --name-only --diff-filter U",
        "git --version | head -1",
        "git merge x | env",
        "ls | head",
        "(git merge --abort) | tail",
        "(git merge x) | tail -3; git diff --name-only --diff-filter=U",
        "git merge x; { git status; } | head -2",
        "{ git merge x; } > /tmp/m.log; (git log) | head",
        "git log | tail $(git merge-base a b)",
        "git merge x | tee m.log $(echo) | cat",
        "(git merge x) > /tmp/m.log | tail -3",
        "{ git merge x; } &>/tmp/m.log | head",
    ] {
        assert!(!cut(cmd), "{cmd}");
    }
}

// The check run BEFORE the merge answers nothing of it, nor a diff that lists more than the unmerged paths.
#[test]
fn the_check_counts_only_after_the_merge() {
    assert!(cut(
        "git diff --name-only --diff-filter=U; git merge x | tail -3"
    ));
    assert!(cut("git merge x | tail -3; git diff --name-only"));
    assert!(cut("git merge x | tail -3; git diff --diff-filter=AM"));
    assert!(cut("git merge x | tail -3; git diff --diff-filter"));
}
