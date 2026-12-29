// The rarer questions and refusals, one step for each way a command can go that no other script takes, asked of the real git and of the one
// in memory.

use std::path::Path;
use std::process::{Command, Output};

use super::super::top;
use super::clones::compared;
use super::real_git;
use crate::Said;

const SCRIPT: &str = "\
a init -q -b main
a log --no-walk=unsorted --format=%s
put @/a/f.md 1 2 3 4 5 6 7 8
put @/a/sub/ok.md clean
a add
a status --porcelain
a add -A
a commit -qm one
a log --no-walk=unsorted --ignore-missing --format=%s 0123456789012345678901234567890123456789
a grep -n -E (clean|none) HEAD
a diff --name-only HEAD: HEAD:sub
a diff-tree -r --name-only HEAD nowhere
a merge-base --all HEAD HEAD
a rev-parse -q --verify abc
a ls-tree --name-only 0123456789012345678901234567890123456789
a check-ignore -q -- ../outside
a diff --name-only -- @/outside
a/sub rev-parse --git-dir
put @/a/f.md 1 2 3 4 5 6 7 staged
a diff --name-only -- @/a/f.md
a add f.md
a stash push -q -m kept
a rev-parse -q --verify refs/stash
a status --porcelain
put @/a/more.md 1 2
a add -A
a commit -qm more
a diff --shortstat HEAD~1 HEAD
a mv -- more.md moved.md
a commit -qm moved
a rm -q moved.md
put @/a/empty.md
a add -A
a diff --cached -M --name-status
a commit -qm empty
put @/a/nothing.md
a add -A
a commit -qm nothing
a diff --shortstat HEAD~1 HEAD
put @/a/f.md changed
a rm -q f.md
a rm -q -f f.md
a status --porcelain
a commit -qm gone
put @/a/.git/refs/heads/x.lock
a update-ref refs/heads/x HEAD
rm @/a/.git/refs/heads/x.lock
a update-ref refs/heads/x HEAD
a init -q @/a/in
a add -u
a add -A
rmdir @/a/in";

// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn a_file_s_and_a_commit_s_rarer_questions_are_answered_as_the_real_git_does() {
    compared(SCRIPT);
}

const JOINS: &str = "\
a init -q -b main
put @/a/f.md base
put @/a/sub/ok.md clean
a add -A
a commit -qm one
a checkout -q -b side
put @/a/f.md side
a commit -qam side
a checkout -q main
put @/a/f.md loose
a merge -q --no-edit side
a status --porcelain
put @/a/f.md base
put @/a/sub/ok.md staged
a add -A
a merge -q --no-ff --no-edit side
a status --porcelain
put @/a/sub/ok.md clean
put @/a/f.md main
a add -A
a commit -qm main
a merge -q --no-edit side
a diff --cached --name-only -- sub
a diff --cached --name-only
a checkout -q side
a merge -q --no-edit side
put @/a/f.md main
a add -A
a merge -q --no-edit side
a commit -qm joined
a checkout -q -b picks HEAD~1
a cherry-pick side
put @/a/f.md picked
a add -A
a config gpg.program false
a config commit.gpgsign true
a -c core.editor=true cherry-pick --continue
a commit -qm unsigned
a status --porcelain
a config commit.gpgsign false
a config gpg.program true
a -c core.editor=true cherry-pick --continue
a log --format=%s";

// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn a_join_is_refused_where_the_real_git_refuses_it() {
    compared(JOINS);
}

const TREES: &str = "\
a init -q -b main
e init -q -b main
a commit -q --allow-empty -m one
a worktree add -q --detach @/w
w rev-parse --git-dir
a worktree remove @/w
a worktree add -q --detach @/w
a worktree lock @/w
rmdir @/w
a worktree prune
a worktree list --porcelain
a worktree add -q --detach @/v
rmdir @/v
a worktree add -q --detach @/v
a worktree add -q --force --detach @/v
v rev-parse HEAD
rmdir @/v
a worktree prune
a worktree list --porcelain
e fetch -q @/a refs/heads/none/*:refs/heads/none/*
a clone -q --bare @/a @/far.git
a clone -q @/far.git @/c
c rev-parse refs/remotes/origin/main
rm @/far.git/HEAD
far.git rev-parse HEAD";

// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn a_linked_tree_and_a_second_repository_answer_as_the_real_ones_do() {
    compared(TREES);
}

// Three texts joined, and one compared with another: a run of lines moved back up to where the other text changed, a line that repeats, a
// rarer line met after a longer run, two stops near and far apart, and lines too common to stand on (`#`).
const LINES: &str = "\
a init -q -b main
put @/a/f.md a a
a add -A
a commit -qm one
put @/a/f.md b a
a diff -U0
put @/a/b a a
put @/a/o a a c
put @/a/t b a a
a merge-file -p --diff-algorithm histogram o b t
put @/a/b a b b
put @/a/o a b b c
put @/a/t b a
a merge-file -p --diff-algorithm histogram o b t
put @/a/b 0
put @/a/o 1 a b 2
put @/a/t 3 a b 4
a merge-file -p o b t
put @/a/o 1 a b c d e 2
put @/a/t 3 a b c d e 4
a merge-file -p o b t
put @/a/b #
put @/a/o # z
put @/a/t y #
a merge-file -p --diff-algorithm histogram o b t";

// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn lines_that_repeat_are_joined_as_the_real_git_joins_them() {
    compared(&LINES.replace('#', ["x"; 70].join(" ").as_str()));
}

// What is asked with an index file named or on stdin: the tree's own index by its path and a copy of it, a stage put in another, a merge's own changed
// files, and a directory among the files read.
fn asked(
    init: &dyn Fn(&str, &[&str]) -> Said,
    run: &dyn Fn(&mut Command, &str) -> Output,
) -> Vec<(bool, String)> {
    let at = top("arms");
    assert!(init(&at, &["init", "-q", "-b", "main"]).ok());
    let git = |index: Option<&str>, words: &str, input: &str| {
        let mut cmd = Command::new("git");
        cmd.args(["-C", &at, "-c", "user.name=t", "-c", "user.email=t@t"]);
        cmd.args(words.split(' '));
        if let Some(index) = index {
            cmd.env("GIT_INDEX_FILE", format!("{}/.git/{index}", *at));
        }
        let done = run(&mut cmd, input);
        let text = String::from_utf8_lossy(&done.stdout).into_owned();
        (done.status.success(), text)
    };
    let write = |path: &str, text: &str| {
        let path = Path::new(at.as_str()).join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    write("f.md", "one\n");
    write("sub/ok.md", "clean\n");
    git(None, "add -A", "");
    git(None, "commit -qm one", "");
    git(None, "checkout -q -b side", "");
    write("side.md", "side\n");
    git(None, "add -A", "");
    git(None, "commit -qm side", "");
    git(None, "checkout -q main", "");
    git(None, "merge -q --no-ff --no-edit side", "");
    let joined = git(None, "rev-parse HEAD", "").1;
    let changed = "diff-tree --stdin -r -z --root --always --name-only --no-renames";
    let (ok, text) = git(None, changed, &joined);
    let mut said = vec![(ok, text.replace(joined.trim_end(), "<joined>"))];
    let (ok, text) = git(None, "cat-file --batch", "HEAD:sub\n");
    said.push((ok, text.split(' ').nth(1).unwrap().to_owned()));
    write("f.md", "two\n");
    said.push(git(Some("index"), "add f.md", ""));
    said.push(git(None, "diff --cached --name-only", ""));
    let copied = |name: &str| format!("{}/.git/{name}", *at);
    std::fs::copy(copied("index"), copied("copy")).unwrap();
    write("sub/ok.md", "changed\n");
    said.push(git(Some("copy"), "add sub/ok.md", ""));
    said.push(git(Some("copy"), "diff --cached --name-only", ""));
    said.push(git(None, "diff --cached --name-only", ""));
    let blob = git(None, "rev-parse HEAD:f.md", "").1;
    let row = format!("100644 {} 2\tnew.md\n", blob.trim_end());
    said.push(git(Some("own"), "read-tree HEAD", ""));
    said.push(git(Some("own"), "update-index --index-info", &row));
    said.push(git(Some("own"), "diff --cached --name-only", ""));
    said.push(git(None, "ls-files -s", ""));
    // files named on stdin, taken from the disk, and written out again
    write("new.md", "new\n");
    std::fs::remove_file(Path::new(at.as_str()).join("side.md")).unwrap();
    let take = "update-index -z --add --remove --stdin";
    said.push(git(Some("own"), take, "new.md\0side.md\0none.md\0"));
    said.push(git(Some("own"), "ls-files -s", ""));
    said.push(git(Some("own"), take, "sub\0"));
    std::fs::remove_file(Path::new(at.as_str()).join("new.md")).unwrap();
    let out = "checkout-index -q -u -z --stdin";
    said.push(git(Some("own"), out, "new.md\0"));
    let back = std::fs::read_to_string(Path::new(at.as_str()).join("new.md"));
    said.push((true, back.unwrap()));
    said
}

// Asserts TESTS_DECIDE_ON_VALUES.unknown_git_stops_test.
#[test]
fn an_index_named_and_a_list_on_stdin_are_answered_as_the_real_git_does() {
    let real = asked(&real_git, &|cmd, input| {
        karo_os::spawn::fed(cmd, input.to_owned()).unwrap()
    });
    let held = asked(&crate::run, &|cmd, input| {
        crate::output(cmd, input).unwrap()
    });
    assert_eq!(held, real);
    assert_eq!(real[0].1, "<joined>\0");
    assert_eq!(real[1].1, "tree");
}
