// The decider on the suite's shapes; `tests/hooks/test-no-branch-hooks.sh` drives the hook itself.

use serde_json::json;

use super::decide;
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

fn run(cmd: &str) -> Vec<Answer> {
    karo_os::log::quiet();
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_input": {"command": cmd}}),
    };
    decide(&e, &Session::from_input(&e.input))
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

// Asserts NO_LOCAL_BRANCHES.hand_branch_refused.
#[test]
fn every_spelling_of_making_a_branch_is_refused() {
    for cmd in [
        "git checkout -b x",
        "git checkout -B x",
        "git switch -c x",
        "git switch -C x",
        "git switch --create x",
        "git checkout --branch x",
        "git branch x",
        "bash -c 'git worktree add -b x /tmp/w'",
        "ls /host-l7r-repo; git branch x",
    ] {
        assert!(refused(&run(cmd), "does not use feature branches"), "{cmd}");
    }
}

// The refusal names the session's own tree of the develop branch layout, not a clone, which a session there does not have.
// Asserts NO_LOCAL_BRANCHES.hand_branch_refused.
#[test]
fn the_refusal_names_the_sessions_tree_not_a_clone() {
    let got = run("git checkout -b x");
    let tree = refused(&got, "your tree (.worktrees/<role>)");
    let clone = refused(&got, "clone");
    assert!(tree && !clone, "{got:?}");
}

// Asserts NO_LOCAL_BRANCHES.creation_alone.
// Asserts NO_LOCAL_BRANCHES.other_repository_passes.
#[test]
fn what_is_not_branch_creation_and_another_repository_pass() {
    assert!(
        run("git checkout main").is_empty()
            && run("git branch --list").is_empty()
            && run("").is_empty()
    );
    assert!(run("git -C /host-l7r-repo checkout -b w").is_empty());
}

// Asserts NO_LOCAL_BRANCHES.escape_with_reason.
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
        ("git branch -f staging HEAD", "git show staging:<path>"),
        ("git branch --force staging HEAD", "git show staging:<path>"),
        ("git branch -D develop", "git log develop"),
        ("git branch -df staging", "writes `staging`"),
        ("git branch -m develop old-develop", "writes `develop`"),
        ("git branch staging origin/main", "writes `staging`"),
        (
            "git update-ref refs/heads/staging abc123",
            "update-ref <ref> <new> <old>",
        ),
        (
            "git -C /karo/.worktrees/x update-ref -d refs/heads/develop",
            "writes `develop`",
        ),
        ("git checkout staging", "git switch --detach staging"),
        (
            "cd /tmp && git switch develop && git log",
            "checks out `develop`",
        ),
        ("git worktree add /tmp/w staging", "checks out `staging`"),
        ("git push origin HEAD:staging", "karo-gate backup-push"),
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
    // Asserts UNLANDED_WORK_BACKED_UP.guards_pass_it.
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
        "git worktree lock staging",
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
    let (_dir, repo, [_, b, _, d]) = lane();
    let cmd = format!("cd {repo} && git update-ref refs/heads/staging {d} {b}  # NO_BRANCH_OK: repairing a ref the runner left wrong");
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

// A repository whose `staging` stands at `b`, with `a` its parent, `c` a sibling of `b` on `a`, and `d` a child of `b`: `c` is a commit
// made on the old tip, which swapped over `staging` would drop the hand-in `b`.
fn lane() -> (karo_os::tempdir::TempDir, String, [String; 4]) {
    let dir = karo_os::tempdir::TempDir::new("no-branch-descent");
    let repo = dir.path().to_string_lossy().into_owned();
    // held in memory: the guard's questions of it start no process
    let git = |args: &[&str]| {
        let said = karo_os::testkit::git::run(&repo, args);
        assert!(said.ok(), "{args:?}");
        said.out
    };
    git(&["init", "-q"]);
    let commit = |parent: Option<&str>, m: &str| {
        if let Some(p) = parent {
            git(&["checkout", "-q", "--detach", p]);
        }
        git(&["commit", "-q", "--allow-empty", "-m", m]);
        git(&["rev-parse", "HEAD"])
    };
    let a = commit(None, "a");
    let b = commit(Some(&a), "b");
    let c = commit(Some(&a), "c");
    let d = commit(Some(&b), "d");
    git(&["update-ref", "refs/heads/staging", &b]);
    // HEAD on a branch with no commit yet
    git(&["update-ref", "-d", "refs/heads/main"]);
    git(&["symbolic-ref", "HEAD", "refs/heads/main"]);
    (dir, repo, [a, b, c, d])
}

#[test]
fn a_repair_whose_new_tip_drops_the_current_one_is_refused() {
    let (_dir, repo, [a, b, c, _]) = lane();
    // an <old> read after a hand-in moved staging matches, so git's swap would go through; the guard reads the tip itself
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
        format!("NO_BRANCH_OK=\"tip again here\" git -C {repo} update-ref -m why refs/heads/staging {b} {b}"),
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

// The GM's report of 2026-12-23: the guard stopped on such a command, so nothing in it was judged.
#[test]
fn a_git_with_no_subcommand_passes_and_what_follows_it_is_still_judged() {
    for cmd in ["git --version", "git", "git -C /tmp"] {
        assert!(run(cmd).is_empty(), "{cmd}");
    }
    let (_dir, repo, [_, _, c, _]) = lane();
    let got = run(&format!(
        "git --version; NO_BRANCH_OK=\"repair by hand\" git -C {repo} update-ref refs/heads/staging {c}"
    ));
    assert!(refused(&got, "does not descend from"), "{got:?}");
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

// A repository the guard cannot read is refused: read as a ref with no tip, a creation, it would pass unjudged.
#[test]
fn a_repository_the_guard_cannot_read_is_refused_asking_for_a_literal_path() {
    let (dir, repo, [_, _, c, _]) = lane();
    // a home with no clone in it: `~/clone` is read there, and no repository stands at it
    karo_text::env::set("HOME", dir.path().join("home"));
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
        karo_text::env::unset("HOME");
        assert!(refused(&got, "by a literal path"), "{got:?}");
    }
    // the same repair with the repository named literally is judged, and this one drops the tip
    let named = run(&format!(
        "NO_BRANCH_OK=\"a hand repair\" git -C \"{repo}\" update-ref refs/heads/staging {c}"
    ));
    assert!(refused(&named, "does not descend from"), "{named:?}");
    karo_text::env::unset("HOME");
}

// A `-d` of a ref with a tip drops the whole tip, so it is refused unless the rewind escape names it.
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

// A hand `git branch` that writes `staging` (forced, deleted, renamed or copied onto it, or away from it) is judged as an
// update-ref of it is, and one that keeps its tip is refused with the compare-and-swap to use instead.
#[test]
fn a_hand_git_branch_of_staging_is_judged_as_an_update_ref_is() {
    let (_dir, repo, [_, b, c, d]) = lane();
    let side = ["update-ref", "refs/heads/side", c.as_str()];
    assert!(karo_os::testkit::git::run(&repo, &side).ok());
    let tip = &b[..10];
    for (args, words) in [
        (
            format!("branch -f staging {c}"),
            "does not descend from".to_owned(),
        ),
        (
            format!("branch --force staging {c}"),
            "does not descend from".to_owned(),
        ),
        (
            "branch -M side staging".to_owned(),
            "does not descend from".to_owned(),
        ),
        (
            "branch -C side staging".to_owned(),
            "does not descend from".to_owned(),
        ),
        (
            "branch -D staging".to_owned(),
            format!("deleting `staging` drops its tip {tip}"),
        ),
        (
            "branch -m staging old".to_owned(),
            format!("deleting `staging` drops its tip {tip}"),
        ),
        (
            "branch -f staging".to_owned(),
            "cannot read `HEAD`".to_owned(),
        ),
        // HEAD renamed onto staging
        (
            "branch -m staging".to_owned(),
            "cannot read `HEAD`".to_owned(),
        ),
        (
            format!("branch -f staging {d}"),
            format!("git update-ref refs/heads/staging {} {tip}", &d[..10]),
        ),
    ] {
        let cmd = format!("NO_BRANCH_OK=\"a hand repair\" git -C {repo} {args}");
        let got = run(&cmd);
        assert!(refused(&got, &words), "{cmd}: {got:?}");
    }
    // staging only read, or the ref another one
    for args in [
        "branch -c staging copy",
        "branch -f other staging",
        "branch -m",
    ] {
        let cmd = format!("NO_BRANCH_OK=\"a hand repair\" git -C {repo} {args}");
        assert!(run(&cmd).is_empty(), "{cmd}");
    }
}

// `git update-ref --stdin` moves whatever its input names, which the guard cannot read: refused where the command names
// either branch, escaped or not; one that names neither passes.
#[test]
fn an_update_ref_from_stdin_naming_staging_is_refused() {
    let (_dir, repo, [_, _, c, _]) = lane();
    let piped =
        format!("printf 'update refs/heads/staging {c}\\n' | git -C {repo} update-ref --stdin");
    assert!(refused(&run(&piped), "writes `staging`"), "{piped}");
    for cmd in [
        format!("{piped}  # NO_BRANCH_OK: a hand repair"),
        format!("NO_BRANCH_OK=\"a hand repair\" git -C {repo} update-ref --stdin <<'EOF'\nupdate refs/heads/staging {c}\nEOF"),
    ] {
        let got = run(&cmd);
        assert!(refused(&got, "--stdin"), "{cmd}: {got:?}");
    }
    let twice = "update staging a\nupdate develop b\nupdate staging c";
    assert_eq!(super::descent::named(twice), ["staging", "develop"]);
    assert!(run(&format!(
        "printf 'update refs/karo/x {c}\\n' | git -C {repo} update-ref --stdin"
    ))
    .is_empty());
}

// `~`, `~/<path>`, `$HOME` and `${HOME}` are the shell's own and read as the home they name; a single-quoted one and
// `~user` stay unreadable.
#[test]
fn a_repository_under_the_home_is_read_where_the_shell_reads_it() {
    let (_dir, repo, [_, _, c, _]) = lane();
    let path = std::path::Path::new(&repo);
    let name = path.file_name().unwrap().to_string_lossy().into_owned();
    karo_text::env::set("HOME", path.parent().unwrap());
    for cmd in [
        format!("cd ~/{name} && git update-ref refs/heads/staging {c}  # NO_BRANCH_OK: a hand repair"),
        format!("cd ~ && git -C {name} update-ref refs/heads/staging {c}  # NO_BRANCH_OK: a hand repair"),
        format!("cd && cd {name} && git update-ref refs/heads/staging {c}  # NO_BRANCH_OK: a hand repair"),
        format!("NO_BRANCH_OK=\"a hand repair\" git -C $HOME/{name} update-ref refs/heads/staging {c}"),
        format!("NO_BRANCH_OK=\"a hand repair\" git -C \"${{HOME}}/{name}\" update-ref refs/heads/staging {c}"),
        format!("NO_BRANCH_OK=\"a hand repair\" git -C \"$HOME\"/{name} update-ref refs/heads/staging {c}"),
        format!("cd \"$HOME\" && git -C {name} update-ref refs/heads/staging {c}  # NO_BRANCH_OK: a hand repair"),
    ] {
        let got = run(&cmd);
        assert!(refused(&got, "does not descend from"), "{cmd}: {got:?}");
    }
    for cmd in [
        format!("NO_BRANCH_OK=\"a hand repair\" git -C '$HOME/{name}' update-ref refs/heads/staging {c}"),
        format!("NO_BRANCH_OK=\"a hand repair\" git -C '$HOME/{name} b' update-ref refs/heads/staging {c}"),
        format!("NO_BRANCH_OK=\"a hand repair\" git -C ~nobody/{name} update-ref refs/heads/staging {c}"),
        format!("NO_BRANCH_OK=\"a hand repair\" git -C \"~/{name}\" update-ref refs/heads/staging {c}"),
    ] {
        let got = run(&cmd);
        assert!(refused(&got, "cannot read a repository at"), "{cmd}: {got:?}");
    }
    // with no home the shell has nothing to put in
    karo_text::env::set("HOME", "");
    let got = run(&format!(
        "NO_BRANCH_OK=\"a hand repair\" git -C ~/{name} update-ref refs/heads/staging {c}"
    ));
    assert!(refused(&got, "cannot read a repository at"), "{got:?}");
}

// The hook reads the tip before the command runs, and a hand-in can move it between: a hand move of a ref with a tip carries `<old>`,
// so git's own compare-and-swap checks the tip at the moment it moves, and its descent is judged from that `<old>`.
#[test]
fn a_hand_move_of_a_tip_carries_the_old_value_git_swaps_on() {
    let (_dir, repo, [a, b, c, d]) = lane();
    let (tip, new) = (&b[..10], &d[..10]);
    for cmd in [
        format!("NO_BRANCH_OK=\"forward repair here\" git -C {repo} update-ref refs/heads/staging {d}"),
        format!("NO_BRANCH_OK=\"forward repair here\" git -C {repo} update-ref refs/heads/staging {d} $OLD"),
        // hex, but too short to be an id
        format!("NO_BRANCH_OK=\"forward repair here\" git -C {repo} update-ref refs/heads/staging {d} abc"),
    ] {
        let got = run(&cmd);
        assert!(refused(&got, "no <old>"), "{cmd}: {got:?}");
        let swap = format!("git update-ref refs/heads/staging {new} {tip}");
        assert!(refused(&got, &swap), "{cmd}: {got:?}");
    }
    // judged from the <old> git checks: c descends from a, and git itself refuses the swap while staging stands at b
    assert!(run(&format!(
        "NO_BRANCH_OK=\"forward repair here\" git -C {repo} update-ref refs/heads/staging {c} {a}"
    ))
    .is_empty());
    // a refusal of staging names the filing's own swap
    let got = run(&format!(
        "NO_BRANCH_OK=\"a hand repair\" git -C {repo} update-ref refs/heads/staging {c} {b}"
    ));
    assert!(refused(&got, "make file-staged"), "{got:?}");
}

// A branch-making word inside another command's quoted argument is a mention, not a move, such as a `make task-add` TITLE naming
// `git checkout -B`; each invocation is still refused, past a leader or after `&&`.
// Asserts NO_LOCAL_BRANCHES.mention_passes.
// Asserts NO_LOCAL_BRANCHES.hand_branch_refused.
#[test]
fn a_mover_named_inside_a_quoted_argument_is_no_move() {
    for cmd in [
        "make task-add F=464 TITLE=\"the descent check misses git checkout -B, git switch -C and git push .\"",
        "echo 'git checkout -b x'",
        "git commit -m \"never git switch -c x\"",
        "cat <<'EOF'\ngit switch --create x\nEOF",
    ] {
        assert!(run(cmd).is_empty(), "{cmd}");
    }
    for cmd in [
        "cd /tmp && git checkout -q -b x",
        "env A=1 git -c x=y switch -C x",
        "if true; then git checkout -B x; fi",
    ] {
        assert!(refused(&run(cmd), "does not use feature branches"), "{cmd}");
    }
}

// Would catch a move of staging unread because an option of git's own, its value the next word, stands before the subcommand.
#[test]
fn a_move_of_staging_is_read_past_git_s_valued_options() {
    for option in karo_text::spelled::GIT_VALUED {
        let cmd = format!("git {option} x branch -f staging HEAD~1");
        assert!(super::tiers::hit(&cmd).is_some(), "{cmd}");
    }
}

// `git checkout -B`, `git switch -C` and a forced local `git push .` move a branch as `git branch -f` does, with no `<old>`
// git swaps on, so under `NO_BRANCH_OK` each is judged as one; a delete by push drops the tip; a plain local push, which git refuses
// unless it fast-forwards the ref as it moves, and a move of another branch pass.
#[test]
fn a_forced_checkout_switch_or_local_push_of_staging_is_judged() {
    let (_dir, repo, [_, b, c, d]) = lane();
    let tip = &b[..10];
    let deletes = format!("deleting `staging` drops its tip {tip}");
    for (args, words) in [
        (format!("checkout -B staging {c}"), "does not descend from"),
        (
            format!("checkout -q -B staging {c}"),
            "does not descend from",
        ),
        (format!("switch -C staging {c}"), "does not descend from"),
        (
            format!("switch --force-create staging {c}"),
            "does not descend from",
        ),
        ("checkout -B staging".to_owned(), "cannot read `HEAD`"),
        (format!("checkout -B staging {d}"), "no <old>"),
        (format!("push . +{c}:staging"), "does not descend from"),
        (
            format!("push --force . {c}:refs/heads/staging"),
            "does not descend from",
        ),
        (format!("push -f . {d}:staging"), "no <old>"),
        // a valued option before the repository
        (
            format!("push -o ci.skip . +{c}:staging"),
            "does not descend from",
        ),
        ("push . :staging".to_owned(), deletes.as_str()),
        ("push --delete . staging".to_owned(), deletes.as_str()),
        ("push -d . staging".to_owned(), deletes.as_str()),
        (
            format!("push --force-with-lease . {c}:staging"),
            "does not descend from",
        ),
    ] {
        let cmd = format!("NO_BRANCH_OK=\"a hand repair\" git -C {repo} {args}");
        let got = run(&cmd);
        assert!(refused(&got, words), "{cmd}: {got:?}");
    }
    for args in [
        format!("push . {d}:staging"),
        format!("push . {c}:other"),
        format!("checkout -B other {c}"),
        format!("switch -C other {c}"),
        format!("push origin +{c}:staging"),
    ] {
        let cmd = format!("NO_BRANCH_OK=\"a hand repair\" git -C {repo} {args}");
        assert!(run(&cmd).is_empty(), "{cmd}");
    }
}

// `<old>` is a swap only as a commit id. A ref name - `staging`, `refs/heads/staging`, `HEAD` at it, `staging@{0}` - is resolved again
// by git as it runs, so a hand-in landing between becomes the `<old>` and is dropped: it is read as no `<old>`. A full or abbreviated
// id is one.
#[test]
fn an_old_value_named_by_a_ref_is_no_old() {
    let (_dir, repo, [_, b, _, d]) = lane();
    let head = ["symbolic-ref", "HEAD", "refs/heads/staging"];
    assert!(karo_os::testkit::git::run(&repo, &head).ok());
    for old in ["staging", "refs/heads/staging", "HEAD", "staging@{0}"] {
        let cmd = format!(
            "NO_BRANCH_OK=\"forward repair here\" git -C {repo} update-ref refs/heads/staging {d} {old}"
        );
        let got = run(&cmd);
        assert!(refused(&got, "no <old>"), "{cmd}: {got:?}");
    }
    for old in [b.as_str(), &b[..10], &b[..7]] {
        let cmd = format!(
            "NO_BRANCH_OK=\"forward repair here\" git -C {repo} update-ref refs/heads/staging {d} {old}"
        );
        assert!(run(&cmd).is_empty(), "{cmd}");
    }
}

// An update-ref `--stdin` whose input the command does not write - a file redirected in, another command's output - can
// move either branch unseen, so it is refused in a repository where either has a tip, escaped or not; where neither has one, and
// for an input the command writes that names neither, it passes.
#[test]
fn an_update_ref_from_an_input_the_guard_cannot_read_is_refused() {
    let (_dir, repo, _) = lane();
    for cmd in [
        format!("NO_BRANCH_OK=\"a hand repair\" git -C {repo} update-ref --stdin < moves.txt"),
        format!("NO_BRANCH_OK=\"a hand repair\" git -C {repo} update-ref --stdin <moves.txt"),
        format!("cat moves.txt | git -C {repo} update-ref --stdin  # NO_BRANCH_OK: a hand repair"),
        format!("git -C {repo} update-ref --stdin < moves.txt"),
    ] {
        let got = run(&cmd);
        assert!(refused(&got, "--stdin"), "{cmd}: {got:?}");
    }
    let bare = karo_os::tempdir::TempDir::new("no-branch-bare");
    let empty = bare.path().to_string_lossy().into_owned();
    assert!(karo_os::testkit::git::run(&empty, &["init", "-q"]).ok());
    for cmd in [
        format!("NO_BRANCH_OK=\"a hand repair\" git -C {empty} update-ref --stdin < moves.txt"),
        format!("git -C {empty} update-ref --stdin < moves.txt"),
    ] {
        assert!(run(&cmd).is_empty(), "{cmd}");
    }
}

// An `echo` or `printf` writes the input only where it is the command piped straight into the update-ref; one elsewhere in the command
// (`echo start;`, `&& echo done`) leaves another command's output unread, judged against both branches, escaped or not.
#[test]
fn an_echo_elsewhere_in_the_command_does_not_make_a_piped_input_written() {
    let (_dir, repo, _) = lane();
    for cmd in [
        format!("cat moves.txt | git -C {repo} update-ref --stdin && echo done"),
        format!("echo start; cat moves.txt | git -C {repo} update-ref --stdin"),
        format!("NO_BRANCH_OK=\"a hand repair\" git -C {repo} update-ref --stdin < moves.txt && echo done"),
        format!("printf x | cat moves.txt - | git -C {repo} update-ref --stdin  # NO_BRANCH_OK: a hand repair"),
    ] {
        let got = run(&cmd);
        assert!(refused(&got, "--stdin"), "{cmd}: {got:?}");
    }
}

// Every branch the input of an update-ref `--stdin` might name is judged, not the first word naming one: a branch with no tip named
// first (in the input, an earlier `git log`, the escape's reason) must not let a move of the other through.
#[test]
fn every_branch_an_update_ref_from_stdin_names_is_judged() {
    let (_dir, repo, [_, _, c, _]) = lane();
    for cmd in [
        format!("NO_BRANCH_OK=\"a hand repair\" git -C {repo} update-ref --stdin <<'EOF'\nupdate refs/heads/develop {c}\nupdate refs/heads/staging {c}\nEOF"),
        format!("git log develop && printf 'update refs/heads/staging {c}\\n' | git -C {repo} update-ref --stdin  # NO_BRANCH_OK: a hand repair"),
        format!("NO_BRANCH_OK=\"repair develop\" printf 'update refs/heads/staging {c}\\n' | git -C {repo} update-ref --stdin"),
    ] {
        let got = run(&cmd);
        assert!(refused(&got, "--stdin"), "{cmd}: {got:?}");
    }
}

// A `git branch` that only reads a branch - a listing, `--contains`, `--merged` - writes nothing, escaped or not.
#[test]
fn a_git_branch_listing_of_staging_passes_under_the_escape() {
    let (_dir, repo, _) = lane();
    for args in [
        "branch --list staging",
        "branch --contains staging",
        "branch --merged staging",
        "branch -v --no-merged staging",
    ] {
        let cmd = format!("NO_BRANCH_OK=\"a hand repair\" git -C {repo} {args}");
        assert!(run(&cmd).is_empty(), "{cmd}: {:?}", run(&cmd));
    }
}

// The first refusal a session meets for a hand write of staging names the filing's own route, as the descent check's does.
#[test]
fn a_refusal_naming_staging_points_to_make_file_staged() {
    for cmd in [
        "git update-ref refs/heads/staging abc123",
        "git branch -f staging HEAD",
        "git push origin HEAD:staging",
    ] {
        assert!(refused(&run(cmd), "make file-staged"), "{cmd}");
    }
    assert!(!refused(&run("git branch -D develop"), "make file-staged"));
}

// Every refusal's `NO_BRANCH_OK` command spells the two-word reason, the unreadable value and repository are answered with the whole
// command, and the filing's route is named without its mechanism.
#[test]
fn every_refusal_spells_its_escape_whole() {
    let (dir, repo, [a, b, c, _]) = lane();
    let tip = &b[..10];
    let mut shapes = vec![
        "git update-ref refs/heads/staging abc123".to_owned(),
        "git branch -f staging HEAD".to_owned(),
        "git push origin HEAD:staging".to_owned(),
        format!("NO_BRANCH_OK=\"a hand repair\" git -C {repo} update-ref refs/heads/staging {c} {b}"),
        format!("NO_BRANCH_OK=\"a hand repair\" git -C {repo} update-ref refs/heads/staging $NEW"),
        format!("NO_BRANCH_OK=\"a hand repair\" git -C {repo} update-ref -d refs/heads/staging"),
        format!("NO_BRANCH_OK=\"a hand repair\" git -C {repo} update-ref --stdin <<< \"update refs/heads/staging {a}\""),
        format!("NO_BRANCH_OK=\"a hand repair\" git -C {repo} update-ref refs/heads/staging {b}"),
    ];
    karo_text::env::set("HOME", dir.path().join("home"));
    shapes.push(format!(
        "NO_BRANCH_OK=\"a hand repair\" git -C \"$CLONE\" update-ref refs/heads/staging {c}"
    ));
    for cmd in &shapes {
        let got = run(cmd);
        assert!(
            matches!(got.as_slice(), [Answer::Refuse(t)] if !t.contains("NO_BRANCH_OK=\"<why>\"") && !t.contains("its swap"))
        );
    }
    karo_text::env::unset("HOME");
    let unread = run(&shapes[4]);
    let whole = format!("NO_BRANCH_OK=\"<why: 2+ words, 8+ characters>\" git update-ref refs/heads/staging <commit id> {tip}");
    assert!(refused(&unread, &whole), "{unread:?}");
    karo_text::env::set("HOME", dir.path().join("home"));
    let norepo = run(&shapes[8]);
    karo_text::env::unset("HOME");
    let whole = "NO_BRANCH_OK=\"<why: 2+ words, 8+ characters>\" git -C /the/clone update-ref refs/heads/staging <new> <old>";
    assert!(refused(&norepo, whole), "{norepo:?}");
}

// A `task/` branch is a handout's, made by `make builder-tree` alone - every hand spelling that makes one is refused naming
// that maker, and the escape still lets one through.
// Asserts NO_LOCAL_BRANCHES.task_branch_by_handout.
// Asserts NO_LOCAL_BRANCHES.escape_with_reason.
#[test]
fn a_hand_made_task_branch_is_refused_naming_make_builder_tree() {
    let (whose, maker) = (
        "a task/ branch is made by",
        "`make builder-tree T=<task>`, not by hand",
    );
    let escape = "NO_BRANCH_OK=\"<why: 2+ words, 8+ characters>\"";
    for cmd in [
        "git checkout -b task/463-T157",
        "git checkout -B task/463-T157 HEAD",
        "git switch -c task/463-T157+T158",
        "git switch --create task/464-T82",
        "git branch task/463-T157",
        "git branch -f refs/heads/task/463-T157 HEAD",
        "git branch -m task/463-T157",
        "git branch -c old heads/task/463-T157",
        "git worktree add -b task/463-T157 /tmp/w HEAD",
        "cd /tmp && git -C /karo/.worktrees/b2 branch task/463-T157",
        "git branch --track task/463-T157 origin/main",
        "git branch -t task/463-T157 origin/main",
        "git branch --track=direct task/463-T157 origin/main",
        "git branch --no-track task/463-T157 origin/main",
        "git branch -q task/463-T157",
        "git branch --quiet -f task/463-T157 HEAD",
        "git branch --create-reflog task/463-T157",
        "git branch --recurse-submodules task/463-T157",
        "git branch -q -m old task/463-T157",
        "git update-ref refs/heads/task/463-T157 HEAD",
        "git update-ref \"refs/heads/task/463-T157\" HEAD",
        "cd /tmp && git -C /karo update-ref --no-deref -m why refs/heads/task/463-T157 abc123 def456",
        "git symbolic-ref refs/heads/task/463-T157 refs/heads/main",
        "printf 'create refs/heads/task/463-T157 abc\\n' | git update-ref --stdin",
        "git update-ref --stdin <<'EOF'\nupdate refs/heads/task/463-T157 abc\nEOF",
        "git checkout -btask/463-T157",
        "git checkout -qb task/463-T157",
        "git checkout --orphan task/463-T157",
        "git switch --orphan=task/463-T157",
        "git switch --create=task/463-T157",
        "git switch -t origin/task/463-T157",
        "git worktree add -Btask/463-T157 /tmp/w",
        "git fetch origin main:task/463-T157",
        "git fetch . +HEAD:refs/heads/task/463-T157",
        "git stash branch task/463-T157",
        "git push . HEAD:refs/heads/task/463-T157",
        "git push -o ci.skip -f /karo +HEAD:task/463-T157",
        "git branch -fq task/463-T157 HEAD",
        "bash -c 'git branch task/463-T157'",
    ] {
        let got = run(cmd);
        assert!(refused(&got, whose) && refused(&got, maker), "{cmd}");
        assert!(refused(&got, escape), "{cmd}");
    }
    assert!(
        run("git branch task/463-T157 HEAD  # NO_BRANCH_OK: a hand repair of a handout").is_empty()
    );
}

// The tools, a mention in a quoted argument, a read, a delete and another repository pass; a branch of another name made by
// hand keeps the feature-branch refusal.
// Asserts NO_LOCAL_BRANCHES.creation_alone.
// Asserts NO_LOCAL_BRANCHES.mention_passes.
// Asserts NO_LOCAL_BRANCHES.other_repository_passes.
#[test]
fn the_tools_a_mention_a_read_and_a_delete_of_a_task_branch_pass() {
    for cmd in [
        "make builder-tree",
        "make builder-done T=T157 F=463 MSG=\"its commit kept on task/463-T157\"",
        "make task-add F=463 TITLE=\"git branch task/463-T157 by hand\"",
        "git log --oneline task/463-T157",
        "git branch -D task/463-T157",
        "git branch --list task/*",
        "git branch -m task/463-T157 old-name",
        "git branch -u origin/main task/463-T157",
        "git branch --set-upstream-to=origin/main task/463-T157",
        "git branch --unset-upstream task/463-T157",
        "git branch -d task/463-T157",
        "git branch -q -D task/463-T157",
        "git checkout task/463-T157",
        "git worktree add /tmp/w task/463-T157",
        "git update-ref -d refs/heads/task/463-T157",
        "git update-ref refs/heads/task/463-T157 0000000000000000000000000000000000000000",
        "git update-ref refs/heads/task/463-T157",
        "git update-ref refs/karo/done/463-T157 refs/heads/task/463-T157",
        "printf 'delete refs/heads/task/463-T157\\n' | git update-ref --stdin",
        "printf 'update refs/karo/x abc\\n' | git update-ref --stdin",
        "git symbolic-ref refs/heads/task/463-T157",
        "git symbolic-ref -d refs/heads/task/463-T157",
        "git fetch origin task/463-T157",
        "git fetch origin refs/heads/task/463-T157:refs/remotes/origin/task/463-T157",
        "git push origin HEAD:refs/heads/task/463-T157",
        "git push git@github.com:x/y.git HEAD:refs/heads/task/463-T157",
        "git push /host-l7r-repo HEAD:refs/heads/task/463-T157",
        "git push . :refs/heads/task/463-T157",
        "git push . --delete task/463-T157",
        "git push . HEAD:refs/karo/x",
        "git push",
        "git stash list",
        "make task-add F=463 TITLE=\"git update-ref refs/heads/task/463-T157 HEAD by hand\"",
        "git -C /host-l7r-repo branch task/x",
    ] {
        assert!(run(cmd).is_empty(), "{cmd}");
    }
    assert!(refused(
        &run("git checkout -b tasks/x"),
        "does not use feature branches"
    ));
    assert!(refused(
        &run("git switch -c x"),
        "does not use feature branches"
    ));
}
