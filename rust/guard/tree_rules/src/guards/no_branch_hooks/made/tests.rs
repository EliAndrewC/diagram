// The branch read out of each form that makes one, and the commands that make none in this project.

use super::made;

// Where nothing is a repository, so every ref written there reads as a new one.
const HERE: &str = "/nowhere-at-all";

fn named(cmd: &str) -> Option<String> {
    made(cmd, HERE)
}

// Asserts NO_LOCAL_BRANCHES.hand_branch_refused.
// Asserts NO_LOCAL_BRANCHES.task_branch_by_handout.
#[test]
fn every_form_that_makes_a_branch_names_it() {
    for cmd in [
        "git checkout -b x",
        "git checkout -bx",
        "git checkout -qb x HEAD",
        "git checkout --orphan x",
        "git checkout --orphan=x",
        "git checkout --track origin/x",
        "git checkout -t refs/remotes/origin/x",
        "git switch -cx",
        "git switch --create=x",
        "git switch --force-create x",
        "git switch --orphan x",
        "git switch --track=direct origin/x",
        "git worktree add -b x /tmp/w",
        "git worktree add -Bx /tmp/w HEAD",
        "git worktree add --orphan -b x /tmp/w",
        "git worktree add /tmp/x/",
        "git worktree add --lock --reason why /tmp/x",
        "git worktree add -f /tmp/x",
        "git worktree add --orphan /tmp/x",
        "git branch x",
        "git branch -fq x HEAD",
        "git branch --track=direct x origin/main",
        "git branch -c old x",
        "git branch --copy old x",
        "git stash branch x stash@{0}",
        "git fetch origin main:x",
        "git fetch --depth 1 origin +main:refs/heads/x",
        "git pull origin main:heads/x",
        "git update-ref refs/heads/x HEAD",
        "git update-ref -m why refs/heads/x HEAD",
        "git update-ref --stdin <<'EOF'\ncreate refs/heads/x abc\nEOF",
        "printf 'option no-deref\\nupdate refs/heads/x abc\\n' | git update-ref --stdin",
        "git symbolic-ref refs/heads/x refs/heads/main",
        "git push . HEAD:x",
        "git push -o ci.skip -f /diagram +HEAD:refs/heads/x",
        "git push file:///diagram HEAD:x",
        "B=x; git branch $B",
        "if true; then git branch x; fi",
    ] {
        assert_eq!(named(cmd).as_deref(), Some("x"), "{cmd}");
    }
    let task = "git update-ref refs/heads/task/463-T157 HEAD";
    assert_eq!(named(task).as_deref(), Some("task/463-T157"));
}

// Text a shell runs is a command, however deep; the same text handed to anything else is a mention.
// Asserts NO_LOCAL_BRANCHES.hand_branch_refused.
// Asserts NO_LOCAL_BRANCHES.mention_passes.
#[test]
fn text_a_shell_runs_is_read_and_any_other_is_a_mention() {
    for cmd in [
        "bash -c 'git checkout -b x'",
        "sh -ec \"cd /tmp && git branch x\"",
        "bash -c \"bash -c 'git branch x'\"",
        "eval git checkout -b x",
        "eval \"git switch -c x\"",
        "bash <<'EOF'\ngit checkout -b x\nEOF",
        "cat <<'EOF' | bash\ngit branch x\nEOF",
        "echo \"$(git checkout -b x)\"",
        "(cd /tmp && git branch x)",
        "echo 'git branch x' | bash",
        "printf 'git branch %s\\n' x | sh -e",
        "bash <<< 'git branch x'",
        "{ echo 'cd /tmp'; echo 'git branch x'; } | bash",
        "bash <(echo 'git branch x')",
        "echo x | xargs git branch",
        "echo x | xargs -I{} git branch {}",
        "printf x | xargs git branch",
        "xargs git branch <<< x",
        "cat > /tmp/f.sh <<'EOF'\ngit branch x\nEOF\nbash /tmp/f.sh",
        "F=/tmp/f.sh; tee $F <<'EOF'\n#!/bin/bash\ngit branch x\nEOF\nchmod +x $F && $F",
        "cd /tmp; echo 'git branch x' >f.sh; . ./f.sh",
        "echo cd >/tmp/f; echo 'git branch x' >> /tmp/f; (bash /tmp/f)",
        "(echo 'git branch x' > /tmp/f.sh); bash /tmp/f.sh",
    ] {
        assert_eq!(named(cmd).as_deref(), Some("x"), "{cmd}");
    }
    for cmd in [
        "echo 'git branch x'",
        "git commit -m \"bash -c 'git checkout -b x'\"",
        "make task-add TITLE=\"eval git branch x passes\"",
        "echo 'git branch x' | grep x",
        "echo 'git branch x'; bash /tmp/f.sh",
        "cat > /tmp/f.sh <<'EOF'\ngit branch x\nEOF",
        "echo 'git branch x' > /tmp/f; echo ls > /tmp/f; bash /tmp/f",
        "cat > /tmp/f.py <<'EOF'\n#!/usr/bin/python3\ngit branch x\nEOF\n/tmp/f.py",
        "cat > notes.md <<'EOF'\ngit checkout -b x\nEOF",
        "git commit -F - <<'EOF'\ngit update-ref refs/heads/x HEAD\nEOF",
    ] {
        assert_eq!(named(cmd), None, "{cmd}");
    }
}

// Asserts NO_LOCAL_BRANCHES.creation_alone.
#[test]
fn what_makes_no_local_branch_is_read_as_none() {
    for cmd in [
        "git",
        "git --version",
        "git checkout main",
        "git checkout -- -b",
        "git checkout HEAD -- src/b.rs",
        "git switch --detach origin/main",
        "git switch --force main",
        "git worktree add --detach /tmp/w",
        "git worktree add -d /tmp/w",
        "git worktree add /tmp/w main",
        "git worktree add",
        "git worktree list",
        "git branch",
        "git branch -a",
        "git branch -D x",
        "git branch --list x",
        "git branch -m old x",
        "git branch --move task/a x",
        "git stash",
        "git stash push x",
        "git fetch origin main",
        "git fetch --depth 1 git@github.com:a/b",
        "git fetch https://github.com/a/b main",
        "git fetch origin main:refs/remotes/origin/main",
        "git fetch origin main:",
        "git fetch origin v1:refs/tags/v1",
        "git push origin HEAD:refs/heads/backup/x",
        "git push . :x",
        "git push . --delete x",
        "git push . -d x",
        "git push . HEAD:refs/keep/x",
        "git push /host-l7r-repo HEAD:x",
        "git push",
        "git symbolic-ref refs/heads/x",
        "git update-ref refs/heads/x 0000000000000000000000000000000000000000",
        "git update-ref -d refs/heads/x",
        "git update-ref refs/keep/x HEAD",
        "git update-ref --stdin < lines",
        "git log x",
    ] {
        assert_eq!(named(cmd), None, "{cmd}");
    }
}

// The repository is the one git acts in, never a path merely named beside it.
// Asserts NO_LOCAL_BRANCHES.other_repository_passes.
// Asserts NO_LOCAL_BRANCHES.hand_branch_refused.
#[test]
fn only_a_git_call_acting_in_the_other_repository_passes() {
    for cmd in [
        "git -C /host-l7r-repo checkout -b x",
        "git -C /host-l7r-repo/docs branch x",
        "cd /host-l7r-repo && git branch x",
        "R=/host-l7r-repo; git -C $R branch x",
        "git --git-dir=/host-l7r-repo/.git branch x",
        "git --git-dir /host-l7r-repo/.git branch x",
        "GIT_DIR=/host-l7r-repo/.git git branch x",
        "bash -c 'cd /host-l7r-repo && git branch x'",
    ] {
        assert_eq!(named(cmd), None, "{cmd}");
    }
    assert_eq!(made("git branch x", "/host-l7r-repo"), None);
    for cmd in [
        "ls /host-l7r-repo && git checkout -b x",
        "git checkout -b x # like /host-l7r-repo",
        "(cd /host-l7r-repo && git status); git branch x",
        "git -C /host-l7r-repo/../diagram branch x",
        "git -C /host-l7r-repo-copy branch x",
        "git -C /host-l7r-repo status && git branch x",
        "cd /host-l7r-repo && git -C /diagram branch x",
    ] {
        assert_eq!(named(cmd).as_deref(), Some("x"), "{cmd}");
    }
}

// A fetch, a pull and an update-ref move a branch that stands and make one that does not, and a `worktree add` checks a standing one
// out: git is asked which it is.
// Asserts NO_LOCAL_BRANCHES.creation_alone.
// Asserts NO_LOCAL_BRANCHES.hand_branch_refused.
#[test]
fn a_ref_that_stands_is_moved_and_not_made() {
    let dir = l7r_base::tempdir::TempDir::new("no-branch-made");
    let repo = dir.path().to_string_lossy().into_owned();
    let commit = ["commit", "-q", "--allow-empty", "-m", "a"];
    let update = ["update-ref", "refs/heads/old", "HEAD"];
    for args in [&["init", "-q"][..], &commit, &update] {
        assert!(l7r_base::testkit::git::run(&repo, args).ok());
    }
    for make in [
        "git update-ref refs/heads/@ HEAD",
        "git symbolic-ref refs/heads/@ refs/heads/main",
        "git fetch . HEAD:@",
        "git pull . HEAD:@",
        "git push . HEAD:@",
        "git worktree add /tmp/@",
    ] {
        assert_eq!(made(&make.replace('@', "old"), &repo), None, "{make}");
        let new = made(&make.replace('@', "new"), &repo);
        assert_eq!(new.as_deref(), Some("new"), "{make}");
    }
    // a handout's branch is refused where it stands too
    let task = ["update-ref", "refs/heads/task/1-T1", "HEAD"];
    assert!(l7r_base::testkit::git::run(&repo, &task).ok());
    let moved = made("git push . HEAD:task/1-T1", &repo);
    assert_eq!(moved.as_deref(), Some("task/1-T1"));
}

// Given a name only a remote holds, git makes the local branch itself; a name that stands here, a detached checkout and a path make none.
// Asserts NO_LOCAL_BRANCHES.hand_branch_refused.
// Asserts NO_LOCAL_BRANCHES.creation_alone.
#[test]
fn a_switch_to_a_remotes_branch_makes_it_here() {
    let dir = l7r_base::tempdir::TempDir::new("no-branch-guess");
    let repo = dir.path().to_string_lossy().into_owned();
    let commit = ["commit", "-q", "--allow-empty", "-m", "a"];
    let ours = ["update-ref", "refs/heads/old", "HEAD"];
    let theirs = ["update-ref", "refs/remotes/origin/x", "HEAD"];
    let both = ["update-ref", "refs/remotes/origin/old", "HEAD"];
    for args in [&["init", "-q"][..], &commit, &ours, &theirs, &both] {
        assert!(l7r_base::testkit::git::run(&repo, args).ok());
    }
    for cmd in [
        "git switch x",
        "git checkout x",
        "git checkout -q x --",
        "git worktree add /tmp/w x",
    ] {
        assert_eq!(made(cmd, &repo).as_deref(), Some("x"), "{cmd}");
    }
    for cmd in [
        "git switch old",
        "git checkout old",
        "git switch --no-guess x",
        "git checkout --detach origin/x",
        "git checkout origin/x",
        "git checkout -- x",
        "git checkout HEAD x",
        "git switch nothing-of-the-name",
        "git worktree add /tmp/w old",
        "git worktree add --detach /tmp/w x",
    ] {
        assert_eq!(made(cmd, &repo), None, "{cmd}");
    }
}
