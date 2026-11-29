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
    let (_dir, repo, [_, _, _, d]) = lane();
    let cmd = format!("cd {repo} && git update-ref refs/heads/staging {d}  # NO_BRANCH_OK: repairing a ref the runner left wrong");
    assert!(run(&cmd).is_empty());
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

/// A repository whose `staging` stands at `b`, with `a` its parent, `c` a sibling of `b` on `a`, and `d` a child of `b`: the
/// incident's shape (464 T35), where a commit made on the old tip was swapped over a hand-in's.
fn lane() -> (crate::shared::tempdir::TempDir, String, [String; 4]) {
    let dir = crate::shared::tempdir::TempDir::new("no-branch-descent");
    let repo = dir.path().to_string_lossy().into_owned();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t", "-C", &repo])
            .args(args)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    };
    git(&["init", "-q"]);
    let tree = git(&["mktree"]);
    let commit = |parent: Option<&str>, m: &str| match parent {
        Some(p) => git(&["commit-tree", &tree, "-p", p, "-m", m]),
        None => git(&["commit-tree", &tree, "-m", m]),
    };
    let a = commit(None, "a");
    let b = commit(Some(&a), "b");
    let c = commit(Some(&a), "c");
    let d = commit(Some(&b), "d");
    git(&["update-ref", "refs/heads/staging", &b]);
    (dir, repo, [a, b, c, d])
}

#[test]
fn a_repair_whose_new_tip_drops_the_current_one_is_refused() {
    let (_dir, repo, [a, b, c, _]) = lane();
    // 2026-11-29: the swap's <old> was read after the hand-in moved staging, so it matched; the guard reads the tip itself
    let got = run(&format!(
        "NO_BRANCH_OK=\"dedupe the staged commit\" git -C {repo} update-ref refs/heads/staging {c} {b}"
    ));
    assert!(refused(&got, "does not descend from"), "{got:?}");
    let pick = format!("git cherry-pick {}..{}", &b[..10], &c[..10]);
    assert!(refused(&got, &pick), "{got:?}");
    assert!(refused(&got, "NO_BRANCH_REWIND_OK"), "{got:?}");
    // a move back to an ancestor drops the tip as well
    let back = run(&format!(
        "cd {repo} && git update-ref refs/heads/staging {a}  # NO_BRANCH_OK: rewinding a bad hand-in"
    ));
    assert!(refused(&back, "does not descend from"), "{back:?}");
    // a relative -C is read from where the shell stands
    let path = std::path::Path::new(&repo);
    let (up, name) = (
        path.parent().unwrap().display(),
        path.file_name().unwrap().to_string_lossy(),
    );
    let relative = run(&format!(
        "cd {up} && git -C {name} update-ref --no-deref refs/heads/staging {c}  # NO_BRANCH_OK: a relative repair here"
    ));
    assert!(refused(&relative, "does not descend from"), "{relative:?}");
}

#[test]
fn a_repair_that_descends_from_the_tip_or_names_the_rewind_escape_passes() {
    let (_dir, repo, [_, b, c, d]) = lane();
    for cmd in [
        format!("NO_BRANCH_OK=\"forward repair here\" git -C {repo} update-ref refs/heads/staging {d} {b}"),
        format!("NO_BRANCH_OK=\"tip again here\" git -C {repo} update-ref -m why refs/heads/staging {b}"),
        format!("NO_BRANCH_OK=\"delete nothing here\" git -C {repo} update-ref -d refs/heads/develop"),
        format!("NO_BRANCH_OK=\"delete it now\" NO_BRANCH_REWIND_OK=\"the GM asked it\" git -C {repo} update-ref -d refs/heads/staging"),
        format!("NO_BRANCH_OK=\"made fresh here\" git -C {repo} update-ref refs/heads/develop {c}"),
        format!(
            "NO_BRANCH_OK=\"drop a bad commit\" NO_BRANCH_REWIND_OK=\"the GM asked it\" git -C {repo} update-ref refs/heads/staging {c}"
        ),
    ] {
        assert!(run(&cmd).is_empty(), "{cmd}");
    }
}

#[test]
fn a_new_value_the_guard_cannot_read_is_refused_and_the_rewind_escape_needs_a_reason() {
    let (_dir, repo, _) = lane();
    let got = run(&format!(
        "NO_BRANCH_OK=\"repair by name\" git -C {repo} update-ref refs/heads/staging $NEW"
    ));
    assert!(refused(&got, "cannot read `$NEW`"), "{got:?}");
    let bare = run(&format!(
        "NO_BRANCH_OK=\"repair by name\" git -C {repo} update-ref refs/heads/staging $NEW  # NO_BRANCH_REWIND_OK"
    ));
    assert!(refused(&bare, "with no reason"), "{bare:?}");
}

/// Review f26 of batch lane-21: a repository the guard cannot read was read as a ref with no tip, a creation, and passed unjudged.
#[test]
fn a_repository_the_guard_cannot_read_is_refused_asking_for_a_literal_path() {
    let (_dir, repo, [_, _, c, _]) = lane();
    for cmd in [
        format!(
            "NO_BRANCH_OK=\"a hand repair\" git -C \"$CLONE\" update-ref refs/heads/staging {c}"
        ),
        format!(
            "cd ~/clone && git update-ref refs/heads/staging {c}  # NO_BRANCH_OK: a repair by hand"
        ),
    ] {
        let got = run(&cmd);
        assert!(refused(&got, "cannot read a repository at"), "{got:?}");
        assert!(refused(&got, "by a literal path"), "{got:?}");
    }
    // the same repair with the repository named literally is judged, and this one drops the tip
    let named = run(&format!(
        "NO_BRANCH_OK=\"a hand repair\" git -C \"{repo}\" update-ref refs/heads/staging {c}"
    ));
    assert!(refused(&named, "does not descend from"), "{named:?}");
}

/// Review f27 of batch lane-21: a `-d` of a ref with a tip drops the whole tip, so it is refused unless the rewind escape names it.
#[test]
fn a_delete_of_staging_that_has_a_tip_is_refused() {
    let (_dir, repo, [_, b, _, _]) = lane();
    let got = run(&format!(
        "NO_BRANCH_OK=\"delete it now\" git -C {repo} update-ref -d refs/heads/staging"
    ));
    let words = format!("deleting `staging` drops its tip {}", &b[..10]);
    assert!(refused(&got, &words), "{got:?}");
    assert!(refused(&got, "NO_BRANCH_REWIND_OK"), "{got:?}");
}
