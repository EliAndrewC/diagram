// `conflict.rs`'s cases: the shapes it refuses and the near misses it passes.

use super::cut_conflict;

fn cut(cmd: &str) -> bool {
    cut_conflict(cmd).is_some()
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.cut_conflict.
#[test]
fn a_merge_cherry_pick_or_revert_piped_into_a_cutter_is_refused() {
    let refused = [
        "git cherry-pick 54994cc07d d910852e54 2>&1 | tail -10",
        "cd /diagram/.worktrees/coordinator && git -C . merge --no-edit refs/heads/staging 2>&1 | tail -3",
        "git --attr-source HEAD merge x | tail -3",
        "git revert --no-edit abc123 | head -5",
        "git merge staging 2>&1 | grep -v Auto",
        "git -c core.editor=true cherry-pick x | sort | tail -2",
        "/usr/bin/git merge x |& tail",
        "timeout 60 git merge x | egrep CONFLICT",
        "git merge x 2>&1 | tail -3; git log --oneline -1",
        "git cherry-pick --continue 2>&1 | tail -3",
        // a group's output: a subshell's or a brace group's, past a later stage too
        "(git merge x) | tail",
        "(cd /t && git merge x 2>&1) | tail -3",
        "{ git merge x; } 2>&1 | head -5",
        "{ git merge x; echo done; } | sort | grep -v Auto",
        "(git status; (git revert y)) | tail",
        "(git merge x) 2>&1 | tail -3",
        // behind a script's own words
        "if true; then git merge x 2>&1 | tail -3; fi",
        "for b in x y; do git merge $b | tail -3; done",
        "if a; then b; else git revert x | head; fi",
        "if a; then b; elif git merge x | grep -q done; then c; fi",
        "while ! git cherry-pick x | tail -1; do sleep 1; done",
        "if a; then timeout 60 git merge x | tail; fi",
        "if a; then { git merge x; } | tail; fi",
        "if a; then (git merge x) | tail; fi",
        // a compound's output
        "if a; then git merge x; fi | tail -3",
        "for b in x y; do git merge $b; done 2>&1 | tail -3",
        "for b in x; do if a; then git merge $b; fi; done | sort | head",
        "if git merge x; then echo ok; fi | tail",
        // in a `case` arm
        "case $x in a) git merge b | tail -3;; esac",
        "case $x in\na)\n  git merge b | tail -3 ;;\nesac",
        "case $x in (a) git merge b | tail -3;; esac",
        "case $x in a|b) true;; *) git merge b | tail -3;; esac",
        "case $x in a) git merge b;; esac | tail -3",
        "case $x in a) true;; b) git merge b;; esac | tail -3",
        "(case $x in a) git merge b;; esac) | tail -3",
        // past git's own options
        "git --config-env core.editor=E merge x | tail -3",
        "git --config-env=core.editor=E merge x | tail -3",
    ];
    let missed: Vec<&str> = refused.into_iter().filter(|c| !cut(c)).collect();
    assert!(missed.is_empty(), "{missed:#?}");
    let said = cut_conflict("git -C /t cherry-pick abc | tail").unwrap_or_default();
    let named = said.contains("`git cherry-pick` piped into `tail`");
    assert!(named, "{said}");
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.cut_conflict.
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
        "if a; then git merge --abort | tail; fi",
        "if a; then git merge x; fi; git status | head -2",
        "git merge x; for b in y; do git status; done | tail",
        "for b in x y; do git merge $b; done > /tmp/m.log | tail",
        "if a; then git merge x | tail; fi; if b; then git diff --diff-filter=U; fi",
        "git --config-env merge=E status | tail",
        "done | tail",
    ] {
        assert!(!cut(cmd), "{cmd}");
    }
}

// The check run BEFORE the merge answers nothing of it, nor a diff that lists more than the unmerged paths.
// Asserts SHELL_COMMAND_CHECKED_FIRST.cut_conflict.
#[test]
fn the_check_counts_only_after_the_merge() {
    assert!(cut(
        "git diff --name-only --diff-filter=U; git merge x | tail -3"
    ));
    assert!(cut("git merge x | tail -3; git diff --name-only"));
    assert!(cut("git merge x | tail -3; git diff --diff-filter=AM"));
    assert!(cut("git merge x | tail -3; git diff --diff-filter"));
}
