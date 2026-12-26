// The decider on the shapes of its rules; `tests/hooks/test-repo-safety-hooks.sh` runs the guard's case table
// (`rust/guard/src/guards/case_tables.rs`).

use serde_json::json;

use super::{decide, verdict, Broken};
use l7r_hooks::protocol::{Answer, Event};
use l7r_os::session::Session;

fn v(cmd: &str) -> Option<&'static str> {
    verdict(cmd, None, false).map(|b| b.key())
}

#[test]
fn a_force_push_is_refused_however_it_is_prefixed() {
    // Asserts HISTORY_NEVER_REWRITTEN.force_push_refused.
    for cmd in [
        "git push --force origin main",
        "git push -f origin main",
        "git push --force-with-lease",
        "git --force push",
        "FOO=\"bar\" git push --force origin main",
        "timeout 5 env A=b git push -f",
        "ls && git push -f",
    ] {
        assert_eq!(v(cmd), Some("force-push"), "{cmd}");
    }
}

#[test]
fn a_history_rewrite_is_refused_and_the_flag_forbidding_it_is_not() {
    // Asserts HISTORY_NEVER_REWRITTEN.rewrite_refused.
    // Asserts HISTORY_NEVER_REWRITTEN.rebase_abort_passes.
    for cmd in [
        "git rebase main",
        "git -C x rebase main",
        "git pull --rebase origin main",
        "git merge --squash x",
        "git commit --amend",
    ] {
        assert_eq!(v(cmd), Some("history-rewrite"), "{cmd}");
    }
    assert_eq!(v("git pull --no-rebase origin main"), None);
    // its abort rewrites nothing, and the landing's refusal of a rebase in progress prints it - alone, never with more after it
    assert_eq!(v("git -C x rebase --abort"), None);
    // ...and every other command that refusal prints (`rust/gate/crates/land/src/land/unfinished.rs`) is no rewrite
    for cmd in [
        "git -C x am --abort",
        "git -C x -c core.editor=true cherry-pick --continue",
        "git -C x -c core.editor=true merge --continue",
        "git -C x -c core.editor=true revert --continue",
        "git -C x cherry-pick --abort",
        "git -C x add -- a b",
        "git -C x restore --staged -- a",
    ] {
        assert_eq!(v(cmd), None, "{cmd}");
    }
    assert_eq!(v("git rebase --abort && git push"), None);
    for cmd in [
        "git rebase --abort main",
        "git rebase --abort; git rebase main",
        "git rebase --continue",
    ] {
        assert_eq!(v(cmd), Some("history-rewrite"), "{cmd}");
    }
}

#[test]
fn a_git_write_at_the_mount_is_refused_a_read_is_not_and_the_escape_lifts_it() {
    // Asserts HOST_REPO_NO_GIT_WRITES.git_write_refused.
    // Asserts HOST_REPO_NO_GIT_WRITES.read_only_passes.
    // Asserts HOST_REPO_NO_GIT_WRITES.misread_escape.
    // Asserts HISTORY_NEVER_REWRITTEN.no_escape.
    assert_eq!(v("git -C /host-l7r-repo commit -a"), Some("host-git-write"));
    assert_eq!(
        v("cd /host-l7r-repo/setting && git add x"),
        Some("host-git-write")
    );
    assert_eq!(v("git -C /host-l7r-repo log"), None);
    assert_eq!(verdict("git -C /host-l7r-repo commit -a", None, true), None);
    assert_eq!(
        verdict("git push -f", None, true),
        Some(Broken::History("force-push"))
    );
}

#[test]
fn payload_is_not_a_command() {
    // Asserts HOST_REPO_NO_GIT_WRITES.git_read_alike.
    // Asserts HISTORY_NEVER_REWRITTEN.mention_passes.
    assert_eq!(v("git commit -m \"never git push --force\""), None);
    assert_eq!(v("git commit -m 'no git commit --amend'"), None);
    assert_eq!(v("cat <<'EOF'\ngit push --force\nEOF"), None);
    assert_eq!(v(""), None);
}

#[test]
fn an_escape_is_recorded_with_its_reason() {
    // Asserts HOST_REPO_NO_GIT_WRITES.misread_escape.
    l7r_os::log::quiet();
    let why = "a read misdetected, unique to this firing record test";
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "tool_input": {"command": format!("git -C /host-l7r-repo add x  # HOST_GIT_OK: {why}")}}),
    };
    assert!(decide(&e, &Session::from_input(&e.input)).is_empty());
    let dir = std::env::var("GUARD_LOG_DIR").unwrap();
    let recorded = std::fs::read_dir(dir).unwrap().flatten().any(|f| {
        let text = std::fs::read_to_string(f.path()).unwrap_or_default();
        text.contains(why) && text.contains("host-git-ok") && text.contains("escaped")
    });
    assert!(recorded);
}

#[test]
fn the_refusals_and_the_escape() {
    // Asserts HOST_REPO_NO_GIT_WRITES.git_write_refused.
    // Asserts HOST_REPO_NO_GIT_WRITES.misread_escape.
    // Asserts HOST_REPO_NO_GIT_WRITES.edits_pass.
    // Asserts HISTORY_NEVER_REWRITTEN.force_push_refused.
    // Asserts HISTORY_NEVER_REWRITTEN.rewrite_refused.
    l7r_os::log::quiet();
    let run = |cmd: &str| {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Bash", "tool_input": {"command": cmd}}),
        };
        decide(&e, &Session::from_input(&e.input))
    };
    let refused =
        |got: &[Answer], words: &str| matches!(got, [Answer::Refuse(t)] if t.contains(words));
    assert!(refused(&run("git push -f"), "BLOCKED: git push --force."));
    assert!(refused(&run("git rebase x"), "BLOCKED: a history rewrite"));
    assert!(refused(
        &run("git -C /host-l7r-repo add x"),
        "BLOCKED (repo-safety): `git add` writes in /host-l7r-repo: the GM does"
    ));
    assert!(
        run("git -C /host-l7r-repo add x  # HOST_GIT_OK: a read misdetected by the guard")
            .is_empty()
    );
    assert!(refused(
        &run("git -C /host-l7r-repo add x  # HOST_GIT_OK"),
        "with no reason"
    ));
    // the mount's name for this repository is sent to its own path
    assert!(refused(
        &run("git -C /host-l7r-repo/diagram commit -m x"),
        "Run it by its /diagram path"
    ));
    assert!(run("ls").is_empty());
    // a command naming nothing is judged where the session stands
    let standing = |cwd: &str| {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Bash", "cwd": cwd, "tool_input": {"command": "git commit -m x"}}),
        };
        decide(&e, &Session::from_input(&e.input))
    };
    assert!(refused(&standing("/host-l7r-repo/setting"), "git commit"));
    assert!(standing("/diagram").is_empty());
    let bare = Event {
        name: "PreToolUse".to_owned(),
        input: json!({}),
    };
    assert!(decide(&bare, &Session::from_input(&bare.input)).is_empty());
}

// Git spelled by its path, behind a `\` or a wrapper is git; a program whose name only ends in git is not.
#[test]
fn git_is_read_however_it_is_spelled() {
    // Asserts HOST_REPO_NO_GIT_WRITES.git_read_alike.
    // Asserts HISTORY_NEVER_REWRITTEN.git_however_spelled.
    for s in [
        "/usr/bin/",
        "\\",
        "command ",
        "env ",
        "/usr/bin/env ",
        "sudo /usr/bin/",
        "exec ",
        "sudo -u x ",
        "env -i A=1 ",
        "A=1 nice ",
        "xargs -0 ",
        "xargs -I {} ",
        "xargs -0I {} ",
        "xargs --max-lines ",
        "sudo -nu x ",
        "sudo --close-from 3 --user x ",
    ] {
        for (rest, rule) in [
            ("git push --force origin main", "force-push"),
            ("git --force push", "force-push"),
            ("git rebase main", "history-rewrite"),
            ("git -C /x pull --rebase", "history-rewrite"),
            ("git merge --squash b", "history-rewrite"),
            ("git commit --amend", "history-rewrite"),
            ("git -C /host-l7r-repo commit -a", "host-git-write"),
        ] {
            assert_eq!(v(&format!("{s}{rest}")), Some(rule), "{s}{rest}");
            assert_eq!(v(&format!("ls && {s}{rest}")), Some(rule), "{s}{rest}");
        }
    }
    for cmd in [
        "/tmp/mygit rebase main",
        "legit commit --amend",
        "/tmp/git/run push --force",
        "echo /usr/bin/git rebase main",
    ] {
        assert_eq!(v(cmd), None, "{cmd}");
    }
}

// A quoted git is git (`"git" push -f`), not a payload to blank; a quoted `git` that is not the command word stays payload.
#[test]
fn a_quoted_git_is_read_as_git() {
    // Asserts HOST_REPO_NO_GIT_WRITES.git_read_alike.
    // Asserts HISTORY_NEVER_REWRITTEN.git_however_spelled.
    // Asserts HISTORY_NEVER_REWRITTEN.mention_passes.
    for (cmd, rule) in [
        ("\"git\" push --force origin main", "force-push"),
        ("'git' rebase main", "history-rewrite"),
        ("ls && \"/usr/bin/git\" commit --amend", "history-rewrite"),
    ] {
        assert_eq!(v(cmd), Some(rule), "{cmd}");
    }
    for cmd in [
        "echo \"git\" push --force",
        "FOO=\"git\" push -f",
        "git commit -m \"git push --force\"",
        "git log --grep \"rebase\"",
    ] {
        assert_eq!(v(cmd), None, "{cmd}");
    }
}
