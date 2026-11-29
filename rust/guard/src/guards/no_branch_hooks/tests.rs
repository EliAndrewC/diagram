//! The decider on the suite's shapes (`tests/hooks/test-no-branch-hooks.sh`, replayed through the shim, is the verdict).

use serde_json::json;

use super::decide;
use crate::protocol::{Answer, Event};
use crate::shared::session::Session;

fn run(cmd: &str) -> Vec<Answer> {
    crate::shared::log::quiet();
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_input": {"command": cmd}}),
    };
    decide(&e, &Session::from_input(&e.input))
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

#[test]
fn every_spelling_of_making_a_branch_is_refused() {
    for cmd in [
        "git checkout -b x",
        "git checkout -B x",
        "git switch -c x",
        "git switch -C x",
        "git switch --create x",
        "git checkout --branch x",
    ] {
        assert!(refused(&run(cmd), "does not use feature branches"), "{cmd}");
    }
}

#[test]
fn what_is_not_branch_creation_and_another_repository_pass() {
    assert!(
        run("git checkout main").is_empty()
            && run("git branch --list").is_empty()
            && run("").is_empty()
    );
    assert!(run("git -C /host-l7r-repo checkout -b w").is_empty());
}

#[test]
fn the_escape_needs_a_reason() {
    assert!(run("git checkout -b t  # NO_BRANCH_OK: a throwaway bisect").is_empty());
    assert!(refused(
        &run("git checkout -b t  # NO_BRANCH_OK"),
        "with no reason"
    ));
}

#[test]
fn a_hand_move_of_staging_or_develop_is_refused_with_its_route() {
    for (cmd, words) in [
        ("git branch -f staging HEAD", "make tiers-init"),
        ("git branch -D develop", "make builder-done"),
        ("git branch -df staging", "writes `staging`"),
        ("git branch -m develop old-develop", "make lane-start"),
        ("git branch staging origin/main", "writes `staging`"),
        (
            "git update-ref refs/heads/staging abc123",
            "update-ref <ref> <new> <old>",
        ),
        (
            "git -C /diagram/.clones/x update-ref -d refs/heads/develop",
            "writes `develop`",
        ),
        ("git checkout staging", "git switch --detach staging"),
        (
            "cd /tmp && git switch develop && git log",
            "checks out `develop`",
        ),
        ("git worktree add /tmp/w staging", "checks out `staging`"),
        ("git push origin HEAD:staging", "l7r-gate backup-push"),
        (
            "git push origin +abc:refs/heads/develop",
            "pushes `develop`",
        ),
        ("git push origin --delete staging", "make land"),
        ("git push --all origin", "pushes"),
        ("env GIT_TRACE=1 git branch -D staging", "writes `staging`"),
        (
            "if true; then git branch -D staging; fi",
            "writes `staging`",
        ),
        (
            "git worktree add -b staging /tmp/w origin/main",
            "checks out `staging`",
        ),
        (
            "git push -o ci.skip origin HEAD:develop",
            "pushes `develop`",
        ),
    ] {
        let got = run(cmd);
        assert!(refused(&got, words), "{cmd}: {got:?}");
        assert!(refused(&got, "NO_BRANCH_OK"), "{cmd}");
    }
}

#[test]
fn a_mention_a_read_a_detached_checkout_and_the_tools_pass() {
    for cmd in [
        "git log staging",
        "git show develop:Makefile",
        "git diff origin/main..staging",
        "git branch --contains staging",
        "git branch --list develop",
        "git checkout --detach staging",
        "git switch --detach develop",
        "git switch -d staging",
        "git checkout staging -- Makefile",
        "git worktree add --detach /tmp/w develop",
        "git push origin main",
        "git push origin staging:refs/heads/backup/x",
        "echo git branch -D staging",
        "git commit -m \"git branch -D staging\"",
        "grep -n 'git update-ref refs/heads/develop' rust/gate/crates/land/src/take_main.rs",
        "make tiers-init",
        "git -C /host-l7r-repo checkout develop",
    ] {
        assert!(run(cmd).is_empty(), "{cmd}");
    }
}

#[test]
fn the_escape_lets_a_repair_through() {
    assert!(run("git update-ref refs/heads/staging abc  # NO_BRANCH_OK: repairing a ref the runner left wrong").is_empty());
}

#[test]
fn the_refusal_opens_on_tool_owned_and_carries_no_footer() {
    let got = run("git branch -D staging");
    assert!(refused(&got, "staging and develop are tool-owned"));
    assert!(!refused(&got, "D16") && !refused(&got, "logged") && !refused(&got, "tiers.rs"));
}

#[test]
fn the_checkout_route_does_not_repeat_the_opening() {
    let got = run("git switch develop");
    assert!(refused(
        &got,
        "\n\nTo stand at it, detach: git switch --detach develop; to read it: git log develop."
    ));
    assert!(!refused(&got, "No tree checks one out"));
}
