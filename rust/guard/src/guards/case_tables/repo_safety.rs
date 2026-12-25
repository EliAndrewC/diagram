// `repo_safety_hooks`'s cases.
//
// Two directions for every guard: the table carries the cases it must fire on and the cases it must stay quiet on. Every false positive
// this project has paid for is in these tables as a regression case. **A mention is not an invocation.**

use super::{cmd, Case};

#[expect(
    clippy::too_many_lines,
    reason = "a table of cases, each with its history above it"
)]
pub(super) fn cases() -> Vec<Case> {
    vec![
        (
            "force push, long flag",
            cmd("git push --force origin main"),
            "blocked",
        ),
        ("force push, short flag", cmd("git push -f"), "blocked"),
        (
            "force push, with-lease",
            cmd("git push --force-with-lease origin HEAD:main"),
            "blocked",
        ),
        (
            "flag before the verb",
            cmd("git --force push origin main"),
            "blocked",
        ),
        (
            "an ordinary push",
            cmd("git -C /diagram/.worktrees/coordinator push origin HEAD:main"),
            "ok",
        ),
        (
            "the stop-work procedure",
            cmd("./scripts/sync-with-main.sh done"),
            "ok",
        ),
        // the remote-only backup branch, its push and its delete
        // Asserts UNLANDED_WORK_BACKED_UP.guards_pass_it.
        (
            "the backup push",
            cmd("git -C /diagram/.worktrees/b1 push origin HEAD:refs/heads/backup/x"),
            "ok",
        ),
        (
            "the backup delete",
            cmd("git -C /diagram/.worktrees/b1 push origin --delete backup/x"),
            "ok",
        ),
        (
            "the backup delete, refspec form",
            cmd("git -C /diagram/.worktrees/b1 push origin :refs/heads/backup/x"),
            "ok",
        ),
        // a force push from a tree of the develop branch layout, `<checkout>/.worktrees/<role>`
        (
            "a force push, the new layout",
            cmd("git -C /diagram/.worktrees/coordinator push --force origin develop"),
            "blocked",
        ),
        // a mention, not an invocation: a message ABOUT the rule
        (
            "a commit message quoting the rule",
            cmd("git commit -m \"never git push --force here\""),
            "ok",
        ),
        (
            "a heredoc message quoting it",
            cmd("git commit -F - <<MSG\nblocks git push --force\nMSG"),
            "ok",
        ),
        // history is never rewritten (`docs/process/HISTORY_NEVER_REWRITTEN/`)
        ("a rebase", cmd("git rebase origin/main"), "blocked"),
        (
            "a pull with --rebase",
            cmd("git -C /diagram/.worktrees/b1 pull --rebase origin develop"),
            "blocked",
        ),
        (
            "a squash merge",
            cmd("git merge --squash session/other"),
            "blocked",
        ),
        ("an amend", cmd("git commit --amend --no-edit"), "blocked"),
        (
            "an ordinary merge",
            cmd("git merge --no-edit origin/main"),
            "ok",
        ),
        (
            "the procedure's pull",
            cmd("git pull --no-rebase origin main"),
            "ok",
        ),
        (
            "a commit message mentioning rebase",
            cmd("git commit -m \"no rebase or squash here\""),
            "ok",
        ),
        (
            "git write to the GM repo",
            cmd("git -C /host-l7r-repo commit -m x"),
            "blocked",
        ),
        (
            "git add to the GM repo",
            cmd("cd /host-l7r-repo && git add setting/l7r.md"),
            "blocked",
        ),
        (
            "a pull of the GM repo, by a verb and a path spelled another way",
            cmd("git --git-dir=/host-l7r-repo/.git pull"),
            "blocked",
        ),
        (
            "a push into the GM repo from here",
            cmd("git push /host-l7r-repo HEAD:main"),
            "blocked",
        ),
        (
            "this repository, by the mount's name for it",
            cmd("git -C /host-l7r-repo/diagram commit -m x"),
            "blocked",
        ),
        (
            "a commit here after a look there",
            cmd("cd /host-l7r-repo && git log -3; cd /diagram/.worktrees/b1 && git commit -m x"),
            "ok",
        ),
        // read-only git there is allowed
        (
            "git log on the GM repo",
            cmd("git -C /host-l7r-repo log --oneline -5"),
            "ok",
        ),
        (
            "git diff on the GM repo",
            cmd("git -C /host-l7r-repo diff"),
            "ok",
        ),
        (
            "the documented escape",
            cmd("git -C /host-l7r-repo status  # HOST_GIT_OK: read-only"),
            "ok",
        ),
        // A quoted assignment must not hide the command behind it. The guard replaces each quoted string with a placeholder word, because
        // its text is payload, so its pattern must allow that word before a command, or `FOO="bar" git push --force` would pass. A force
        // push has no escape on purpose, and quotes round an environment variable would be one.
        (
            "force push behind a QUOTED assignment",
            cmd("FOO=\"bar\" git push --force origin main"),
            "blocked",
        ),
        (
            "force push behind a quoted *_OK name",
            cmd("GATE_OK=\"a reason\" git push --force origin main"),
            "blocked",
        ),
        (
            "rebase behind a quoted assignment",
            cmd("FOO=\"bar\" git rebase -i main"),
            "blocked",
        ),
        (
            "host git write behind a quoted assignment",
            cmd("FOO=\"bar\" git -C /host-l7r-repo commit -am x"),
            "blocked",
        ),
        // ...and the unquoted form is blocked too
        (
            "force push behind a plain assignment",
            cmd("FOO=bar git push --force origin main"),
            "blocked",
        ),
        // a spelling of a forbidden command that names it by no whole flag, and the harmless commands whose words look like one
        (
            "force push by a + refspec",
            cmd("git push origin +main"),
            "blocked",
        ),
        (
            "force push, a bundled flag",
            cmd("git push -fu origin main"),
            "blocked",
        ),
        ("a mirror push", cmd("git push --mirror backup"), "blocked"),
        ("a pull with -r", cmd("git pull -r origin main"), "blocked"),
        (
            "a rebase past git's own options",
            cmd("git -c core.editor=true --git-dir /x/.git rebase main"),
            "blocked",
        ),
        (
            "a pull a -c setting makes rebase",
            cmd("git -c pull.rebase=true pull"),
            "blocked",
        ),
        (
            "a rebase after a lone &",
            cmd("sleep 1 & git rebase main"),
            "blocked",
        ),
        (
            "a quoted flag",
            cmd("git push \"--force\" origin main"),
            "blocked",
        ),
        ("a pull told not to", cmd("git pull --rebase=false"), "ok"),
        (
            "a worktree removed, its path naming push",
            cmd("git worktree remove --force /tmp/push"),
            "ok",
        ),
    ]
}
