// The decider on the suite's shapes; `tests/hooks/test-discard-hooks.sh` drives the hook itself.

use serde_json::json;

use super::{decide, dirty, judge};
use l7r_base::session::Session;
use l7r_base::tool::ask;
use l7r_hooks::protocol::{Answer, Event};

// The repository is held in memory: no process is started, and the guard's own questions are answered from it.
fn git(dir: &str, args: &[&str]) {
    assert!(l7r_base::testkit::git::run(dir, args).ok(), "git {args:?}");
}

// A repository with one committed file left modified and one clean.
fn repo(tag: &str) -> l7r_base::tempdir::Held<String> {
    l7r_base::log::quiet();
    let d = l7r_base::tempdir::TempDir::new(&format!("guard-discard-{tag}"));
    std::fs::create_dir_all(d.join("sub")).unwrap();
    let at = d.to_string_lossy().into_owned();
    git(&at, &["init", "-q", "-b", "main"]);
    for f in ["dirty.py", "clean.py", "sub/deep.py"] {
        std::fs::write(d.join(f), "a\n").unwrap();
    }
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "one"]);
    std::fs::write(d.join("dirty.py"), "b\n").unwrap();
    let held = at;
    d.hold(held)
}

fn run(cmd: &str, at: &str) -> Vec<Answer> {
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_input": {"command": cmd}}),
    };
    judge(&e, &Session::from_input(&e.input), at)
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.discard_refused.
#[test]
fn every_spelling_that_discards_a_modified_file_is_refused() {
    let at = repo("block");
    for cmd in [
        "git checkout -- dirty.py",
        "git checkout dirty.py",
        "git checkout HEAD -- dirty.py",
        "git checkout HEAD dirty.py",
        "git restore dirty.py",
        "git restore --worktree dirty.py",
        "git checkout -- .",
        "echo x && git checkout -- dirty.py",
        "git checkout abcdef1 dirty.py",
    ] {
        assert!(refused(&run(cmd, &at), "dirty.py"), "{cmd}");
    }
    assert!(refused(
        &run(&format!("git -C {at} -c a=b checkout -- dirty.py"), "/"),
        "throw away UNCOMMITTED"
    ));
    assert_eq!(
        dirty("git checkout -- dirty.py; git restore dirty.py", &at),
        ["dirty.py"]
    );
}

// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.lossless_passes.
#[test]
fn what_discards_nothing_passes() {
    let at = repo("allow");
    for cmd in [
        "",
        "ls",
        "git checkout main",
        "git checkout -b x",
        "git checkout -- clean.py",
        "git restore --staged dirty.py",
        "git log",
        "git",
        "git -C",
        "git -C /somewhere",
        "git status && echo git checkout",
    ] {
        assert!(run(cmd, &at).is_empty(), "{cmd}");
    }
}

// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.discard_refused.
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.lossless_passes.
#[test]
fn an_unclosed_quote_falls_back_to_whitespace() {
    let at = repo("quote");
    assert!(refused(
        &run("git checkout -- dirty.py 'x", &at),
        "dirty.py"
    ));
    std::fs::write(format!("{at}/new.txt"), "").unwrap();
    assert!(run("git checkout -- new.txt", &at).is_empty());
}

// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.merge_side_passes.
#[test]
fn a_side_of_a_merge_is_resolution_only_during_a_merge() {
    let at = repo("merge");
    assert!(refused(
        &run("git checkout --ours -- dirty.py", &at),
        "dirty.py"
    ));
    std::fs::write(format!("{at}/.git/MERGE_HEAD"), "x").unwrap();
    assert!(run("git checkout --ours -- dirty.py", &at).is_empty());
    assert!(run("git restore --theirs dirty.py", &at).is_empty());
    assert!(refused(&run("git checkout -- dirty.py", &at), "dirty.py"));
    assert!(run("git checkout --ours -- dirty.py", "/no/such/repo").is_empty());
}

// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.escape_with_reason.
#[test]
fn the_escape_needs_a_reason_and_the_entry_reads_the_cwd() {
    let at = repo("esc");
    assert!(run(
        "git checkout -- dirty.py  # DISCARD_OK: reverting my own test edit",
        &at
    )
    .is_empty());
    assert!(refused(
        &run("git checkout -- dirty.py  # DISCARD_OK", &at),
        "with no reason"
    ));
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_input": {"command": "echo hi"}}),
    };
    assert!(decide(&e, &Session::from_input(&e.input)).is_empty());
}

// A `git checkout .` names every modified file of the tree; the refusal names the first few and `git status --short`.
// Asserts GUARD_MESSAGE_TERSE.list_capped.
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.discard_refused.
#[test]
fn a_checkout_of_many_modified_files_names_the_first_few_and_the_command_for_the_rest() {
    let at = repo("many");
    for i in 0..9 {
        let f = std::path::Path::new(&*at).join(format!("m{i}.py"));
        std::fs::write(&f, "a\n").unwrap();
    }
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "more"]);
    for i in 0..9 {
        std::fs::write(std::path::Path::new(&*at).join(format!("m{i}.py")), "b\n").unwrap();
    }
    let got = run("git checkout -- .", &at);
    assert!(refused(&got, "  and 7 more: `git status --short`"));
    assert!(refused(&got, "DISCARD_OK"));
}

// Git spelled by its path, behind a `\` or a wrapper is git; a program whose name only ends in git is not.
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.any_spelling_read.
#[test]
fn git_is_read_however_it_is_spelled() {
    let at = repo("spelled");
    for cmd in [
        "/usr/bin/git checkout -- dirty.py",
        "\\git checkout -- dirty.py",
        "command git restore dirty.py",
        "env /usr/bin/git checkout dirty.py",
    ] {
        assert!(refused(&run(cmd, &at), "dirty.py"), "{cmd}");
    }
    for cmd in [
        "/tmp/mygit checkout -- dirty.py",
        "legit checkout -- dirty.py",
        "/tmp/git/run checkout -- dirty.py",
    ] {
        assert!(run(cmd, &at).is_empty(), "{cmd}");
    }
}

// A repository with four worktrees under `.worktrees/`: one with a modified file, one with only an untracked file, one with only an
// ignored build directory, and one clean.
fn trees(tag: &str) -> l7r_base::tempdir::Held<String> {
    l7r_base::log::quiet();
    let d = l7r_base::tempdir::TempDir::new(&format!("guard-discard-wt-{tag}"));
    let at = d.to_string_lossy().into_owned();
    git(&at, &["init", "-q", "-b", "main"]);
    std::fs::write(d.join(".gitignore"), "target/\n.worktrees/\n").unwrap();
    std::fs::write(d.join("f.py"), "a\n").unwrap();
    std::fs::create_dir_all(d.join("plain")).unwrap();
    std::fs::write(d.join("plain/g.py"), "a\n").unwrap();
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "one"]);
    for n in ["modified", "untracked", "ignored", "clean"] {
        git(
            &at,
            &[
                "worktree",
                "add",
                "-q",
                "--detach",
                &format!(".worktrees/{n}"),
            ],
        );
    }
    let wt = d.join(".worktrees");
    std::fs::write(wt.join("modified/f.py"), "b\n").unwrap();
    std::fs::write(wt.join("untracked/probe.rs"), "x\n").unwrap();
    std::fs::create_dir_all(wt.join("ignored/target")).unwrap();
    std::fs::write(wt.join("ignored/target/out"), "x\n").unwrap();
    std::fs::write(d.join("f.py"), "dirty main\n").unwrap();
    d.hold(at)
}

// `git worktree remove` (forced or not) of a worktree that holds modified or untracked files is refused, both kinds named.
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.tree_removal_refused.
#[test]
fn removing_a_worktree_that_holds_uncommitted_work_is_refused() {
    let at = trees("block");
    let abs = format!("{at}/.worktrees/modified");
    for (cmd, base, names) in [
        (
            "git worktree remove --force .worktrees/modified",
            at.as_str(),
            "f.py",
        ),
        (
            "git worktree remove .worktrees/modified",
            at.as_str(),
            "f.py",
        ),
        (
            "git worktree remove -f -f .worktrees/untracked",
            at.as_str(),
            "probe.rs",
        ),
        (
            "echo x && git worktree remove --force .worktrees/untracked",
            at.as_str(),
            "probe.rs",
        ),
        (&*format!("git worktree remove --force {abs}"), "/", "f.py"),
        (
            &*format!("git -C {at} worktree remove --force .worktrees/modified"),
            "/",
            "f.py",
        ),
    ] {
        let got = run(cmd, base);
        assert!(refused(&got, names), "{cmd}: {got:?}");
        assert!(refused(&got, "DISCARD_OK"), "{cmd}");
        assert!(refused(&got, "commit -m"), "{cmd}");
    }
}

// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.tree_removal_refused.
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.escape_with_reason.
#[test]
fn removing_a_worktree_that_holds_nothing_uncommitted_passes() {
    let at = trees("allow");
    for cmd in [
        "git worktree remove --force .worktrees/clean",
        "git worktree remove .worktrees/ignored",
        "git worktree remove --force .worktrees/gone",
        "git worktree remove --force plain",
        "git worktree remove",
        "git worktree list",
        "git worktree add .worktrees/new",
        "git worktree remove --force .worktrees/modified  # DISCARD_OK: the probe is copied out already",
    ] {
        assert!(run(cmd, &at).is_empty(), "{cmd}");
    }
}

// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.discard_refused.
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.tree_removal_refused.
#[test]
fn a_checkout_and_a_worktree_removal_in_one_command_are_both_named() {
    let at = trees("both");
    let got = run(
        "git checkout -- f.py; git worktree remove --force .worktrees/untracked",
        &at,
    );
    assert!(refused(&got, "f.py"));
    assert!(refused(&got, "probe.rs"));
    assert!(refused(&got, "worktree removal"));
}
