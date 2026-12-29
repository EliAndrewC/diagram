// The decider on the suite's shapes; `tests/hooks/test-discard-hooks.sh` drives the hook itself.

use serde_json::json;

use super::{decide, dirty, judge};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;
use karo_os::tool::ask;

// The repository is held in memory: no process is started, and the guard's own questions are answered from it.
fn git(dir: &str, args: &[&str]) {
    assert!(karo_os::testkit::git::run(dir, args).ok(), "git {args:?}");
}

// A repository with one committed file left modified and one clean.
fn repo(tag: &str) -> karo_os::tempdir::Held<String> {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-discard-{tag}"));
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

// A merge under way does not open the flags for a file not in conflict: git writes its staged copy over it (519 T70). A real
// conflict is `e2e.rs`'s.
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.merge_side_passes.
#[test]
fn a_side_of_a_merge_is_refused_for_a_file_not_in_conflict() {
    let at = repo("merge");
    let refuse = || {
        for cmd in [
            "git checkout --ours -- dirty.py",
            "git restore --theirs dirty.py",
            "git checkout -- dirty.py",
        ] {
            assert!(refused(&run(cmd, &at), "dirty.py"), "{cmd}");
        }
    };
    refuse();
    std::fs::write(format!("{at}/.git/MERGE_HEAD"), "x").unwrap();
    refuse();
    assert!(run("git checkout --ours -- dirty.py", "/no/such/repo").is_empty());
}

// Git's own options before the subcommand, one or several, in any order (519 T89).
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.discard_refused.
#[test]
fn an_option_of_git_before_the_subcommand_hides_nothing() {
    let at = repo("global");
    for cmd in [
        "git -c k=v checkout -- dirty.py",
        "git --no-pager checkout -- dirty.py",
        "git --no-pager restore dirty.py",
        "git -c a=b --no-pager -c c=d -P restore dirty.py",
        "git --namespace n --config-env=a=B checkout dirty.py",
        "git  checkout -- dirty.py",
        "git -C sub -C .. checkout -- dirty.py",
        "git --no-pager -C sub checkout -- ../dirty.py",
    ] {
        assert!(refused(&run(cmd, &at), "dirty.py"), "{cmd}");
    }
    for cmd in [
        "git -c k=v checkout -- clean.py",
        "git --no-pager checkout main",
        "git --no-pager log -- checkout",
        "git --no-pager",
        "git -c",
    ] {
        assert!(run(cmd, &at).is_empty(), "{cmd}");
    }
}

// A command is judged wherever the shell would run it, and in the directory it would run in (519 T62).
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.discard_refused.
#[test]
fn a_discard_is_found_on_any_line_and_in_the_directory_it_runs_in() {
    let at = repo("placed");
    for cmd in [
        "git status\ngit checkout -- dirty.py",
        "(git checkout -- dirty.py)",
        "cd sub && git checkout -- ../dirty.py",
        "(cd sub); git checkout -- dirty.py",
        "if git restore dirty.py; then echo x; fi",
        "bash <<'S'\ngit checkout -- dirty.py\nS",
        "sh -s <<'S'\ncd sub\ngit checkout -- ../dirty.py\nS",
        "cat <<'S' | bash\ngit checkout -- dirty.py\nS",
        "bash -c 'git checkout -- dirty.py'",
        // a `cd` to a place not there, or that only the shell knows, may leave the shell where it was
        "cd /no/such/place; git checkout -- dirty.py",
        "cd \"$W\" && git checkout -- dirty.py",
    ] {
        assert!(refused(&run(cmd, &at), "dirty.py"), "{cmd}");
    }
    for cmd in [
        format!("cd {at} && git checkout -- dirty.py"),
        format!("W={at}\ncd $W\ngit checkout -- dirty.py"),
    ] {
        assert!(refused(&run(&cmd, "/"), "dirty.py"), "{cmd}");
    }
}

// What only names a command, or writes it to a file, runs nothing (519 T62).
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.lossless_passes.
#[test]
fn a_command_only_mentioned_passes() {
    let at = repo("mention");
    for cmd in [
        "echo git checkout -- dirty.py",
        "git commit -m \"a note; git checkout -- dirty.py\"",
        "git commit -F - <<'M'\nnever run\ngit checkout -- dirty.py\nM",
        "cat > s.sh <<'S'\ncd /elsewhere\ngit checkout HEAD -- dirty.py\nS",
        "cat <<'S' > s.sh\ngit checkout main -- dirty.py\nS\nchmod +x s.sh",
        "ls # git checkout -- dirty.py",
        // judged in the directory it runs in, where no such file is changed
        "cd sub && git checkout -- dirty.py",
        "cd / && git checkout -- dirty.py",
    ] {
        assert!(run(cmd, &at).is_empty(), "{cmd}");
    }
}

// A forced switch writes over every changed file, staged or not; a plain one keeps them (519 T62).
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.discard_refused.
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.lossless_passes.
#[test]
fn a_forced_switch_over_changed_files_is_refused_and_a_plain_one_passes() {
    let at = repo("forced");
    git(&at, &["update-ref", "refs/heads/side", "HEAD"]);
    git(&at, &["update-ref", "refs/remotes/origin/far", "HEAD"]);
    let forced = [
        "git checkout -f side",
        "git checkout --force side",
        "git checkout -qf side --",
        "git checkout -f",
        "git checkout -f far",
        "git checkout -f -",
        "git checkout -f -b new",
        "git checkout -fbnew",
        "cd sub && git checkout -f side",
    ];
    for cmd in forced {
        assert!(refused(&run(cmd, &at), "dirty.py"), "{cmd}");
    }
    for cmd in [
        "git checkout side",
        "git checkout far",
        "git checkout -",
        "git checkout side --",
        "git checkout -b new side",
        "git checkout --orphan=new",
        "git checkout -f clean.py",
        "git checkout",
    ] {
        assert!(run(cmd, &at).is_empty(), "{cmd}");
    }
    git(&at, &["add", "dirty.py"]);
    assert!(refused(&run(forced[0], &at), "dirty.py"));
    git(&at, &["commit", "-q", "-m", "two"]);
    std::fs::write(format!("{at}/new.txt"), "").unwrap();
    for cmd in forced {
        assert!(run(cmd, &at).is_empty(), "{cmd}");
    }
}

// A lone name is a file's where no branch has it (519 T62, 509 T49).
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.discard_refused.
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.lossless_passes.
#[test]
fn a_bare_name_is_a_file_unless_a_branch_has_it() {
    let at = repo("bare");
    std::fs::write(format!("{at}/Makefile"), "a\n").unwrap();
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "two"]);
    assert!(run("git checkout Makefile", &at).is_empty());
    std::fs::write(format!("{at}/Makefile"), "b\n").unwrap();
    assert!(refused(&run("git checkout Makefile", &at), "Makefile"));
    git(&at, &["update-ref", "refs/heads/Makefile", "HEAD"]);
    assert!(run("git checkout Makefile", &at).is_empty());
    assert!(refused(&run("git checkout -- Makefile", &at), "Makefile"));
}

// What the index holds is not lost by a checkout from it; it is by one that writes over the index too (519 T62, 509 T49).
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.discard_refused.
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.lossless_passes.
#[test]
fn a_change_staged_whole_is_lost_only_where_the_index_is_written_over() {
    let at = repo("staged");
    for cmd in ["git restore -S dirty.py", "git restore -s HEAD -S dirty.py"] {
        assert!(run(cmd, &at).is_empty(), "{cmd}");
    }
    assert!(refused(
        &run("git restore -sHEAD dirty.py", &at),
        "dirty.py"
    ));
    git(&at, &["add", "dirty.py"]);
    for cmd in [
        "git checkout -- dirty.py",
        "git checkout dirty.py",
        "git checkout dirty.py clean.py",
        "git checkout --conflict diff3 -- dirty.py",
        "git restore dirty.py",
        "git restore --source HEAD dirty.py",
        "git restore --source=HEAD -- dirty.py",
    ] {
        assert!(run(cmd, &at).is_empty(), "{cmd}");
    }
    for cmd in [
        "git checkout HEAD -- dirty.py",
        "git checkout main dirty.py",
        "git restore -SW dirty.py",
        "git restore --staged --worktree dirty.py",
    ] {
        assert!(refused(&run(cmd, &at), "dirty.py"), "{cmd}");
    }
    std::fs::write(format!("{at}/dirty.py"), "c\n").unwrap();
    assert!(refused(&run("git checkout -- dirty.py", &at), "dirty.py"));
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
fn trees(tag: &str) -> karo_os::tempdir::Held<String> {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-discard-wt-{tag}"));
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
        // an option of git's own before `worktree` (519 T96), a line of its own, a subshell and a `cd`
        (
            "git --no-pager worktree remove --force .worktrees/modified",
            at.as_str(),
            "f.py",
        ),
        (
            "git --no-pager -c k=v worktree remove -f .worktrees/untracked",
            at.as_str(),
            "probe.rs",
        ),
        (
            "git status\n(git worktree remove --force .worktrees/modified)",
            at.as_str(),
            "f.py",
        ),
        (
            "cd .worktrees && git worktree remove --force modified",
            at.as_str(),
            "f.py",
        ),
        (
            &*format!("bash <<'S'\ncd {at}\ngit worktree remove --force .worktrees/modified\nS"),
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
        "git --no-pager worktree remove --force .worktrees/clean",
        "echo git worktree remove --force .worktrees/modified",
        "cat > s.sh <<'S'\ngit worktree remove --force .worktrees/modified\nS",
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

mod e2e;

// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.merge_side_passes.
// Catches a file in conflict, by any of git's codes for one, held as a loss where a side of the merge is chosen, and one changed on
// this side alone passed.
#[test]
fn a_side_chosen_loses_nothing_of_a_file_in_conflict() {
    for line in ["UU a", "AA a", "DD a", "AU a", "UD a"] {
        let lost = [true, false].map(|side| super::loses(line, false, side));
        assert_eq!(lost, [false, true], "{line}");
    }
    assert!(super::loses(" M a", false, true));
}

// Catches a deletion held as lost text, and a staged edit lost with it, or an edit beside it, passed.
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.lossless_passes.
#[test]
fn a_deletion_holds_no_text_to_lose_and_the_staged_edit_under_it_does() {
    // the line, whether it loses with the staged copy kept, and with that written over too
    for (line, kept, over) in [
        (" D a", false, false),
        ("D  a", false, false),
        ("MD a", false, true),
        ("AD a", false, true),
        (" M a", true, true),
        ("M  a", false, true),
    ] {
        let lost = [false, true].map(|staged_too| super::loses(line, staged_too, false));
        assert_eq!(lost, [kept, over], "{line}");
    }
    let at = repo("deleted");
    std::fs::remove_file(format!("{at}/clean.py")).unwrap();
    assert!(run("git checkout -- clean.py", &at).is_empty());
    assert!(run("git checkout HEAD -- clean.py", &at).is_empty());
    assert_eq!(dirty("git checkout -- .", &at), ["dirty.py"]);
}

// Catches a decision's generated list refused, and a file only named like one, or beside one, passed.
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.generated_list_passes.
#[test]
fn a_decision_s_generated_list_is_no_work() {
    for code in [" M", "UU", "M "] {
        let line = format!("{code} docs/process/ANY_RULE/refs.json");
        assert!(!super::loses(&line, true, false), "{line}");
    }
    for path in [
        "refs.json",
        "docs/process/refs.json",
        "docs/process/ANY_RULE/ident.json",
        "docs/process/ANY_RULE/measurements/refs.json",
        "other/docs/process/ANY_RULE/refs.json",
    ] {
        assert!(super::loses(&format!(" M {path}"), false, false), "{path}");
    }
}
