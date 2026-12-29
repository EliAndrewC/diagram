// An unfinished carry-over lands nothing: the state a real, stopped `git cherry-pick` leaves is refused before the landing's first pass;
// each state's printed command, run, finishes it; a linked worktree's own git directory is the one read.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put, scratch};

use super::{cli, refusals};
use crate::testkit::held::repo;
use crate::testkit::{has, t270_state, with_line};

// The command a refusal prints after `after`, between its backquotes.
fn printed<'a>(line: &'a str, after: &str) -> &'a str {
    let rest = &line[line.find(after).unwrap() + after.len()..];
    rest.split('`').nth(1).unwrap()
}

// The [`printed`] command answered by the repository in memory: `git` and its words, none of them quoted.
fn run_printed(line: &str, after: &str) {
    let cmd = printed(line, after);
    let words: Vec<&str> = cmd.split(' ').collect();
    assert_eq!(words[0], "git", "{cmd}");
    git(Path::new("/"), &words[1..]);
}

#[test]
fn the_printed_commands_finish_a_stopped_cherry_pick() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.finishing_command.
    let (_dir, root) = repo("unfinished-finish");
    t270_state(&root);
    let stops = refusals(&root).unwrap();
    assert_eq!(stops.len(), 1, "{stops:?}");
    // resolved by hand, then the two commands as printed
    put(
        &root,
        "specs/open/features/451-x/tasks.md",
        &with_line("T271"),
    );
    run_printed(&stops[0], "unmerged path(s)");
    run_printed(&stops[0], "then ");
    assert_eq!(refusals(&root).unwrap(), Vec::<String>::new());
    assert_eq!(
        git(&root, &["log", "-1", "--format=%s"]),
        "451 T270: the builder's commit"
    );
    assert!(root.join("rust/held.rs").exists());
    assert_eq!(cli(&root).code, 0);
}

#[test]
fn a_linked_worktrees_own_git_directory_is_read() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.unfinished_refused.
    // its `.git` is a file: the pick's marker stands in <common>/worktrees/<name>, never in <tree>/.git/
    let (dir, root) = repo("unfinished-worktree");
    let tree = dir.join("linked");
    git(
        &root,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "side",
            &tree.to_string_lossy(),
        ],
    );
    assert!(tree.join(".git").is_file());
    t270_state(&tree);
    let stops = refusals(&tree).unwrap();
    has(&stops[0], "a cherry-pick is in progress in ");
    has(
        &stops[0],
        &format!(
            "`git -C {} add -- specs/open/features/451-x/tasks.md`",
            tree.display()
        ),
    );
    // the clone the worktree hangs off holds none of it
    assert_eq!(refusals(&root).unwrap(), Vec::<String>::new());
    let said = cli(&tree);
    assert_eq!(said.code, 2);
    assert!(said
        .stderr
        .starts_with("unfinished: a cherry-pick is in progress in "));
}

#[test]
fn unmerged_paths_and_staged_changes_are_refused_with_nothing_in_progress() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.unfinished_refused.
    let (_dir, root) = repo("unfinished-staged");
    t270_state(&root);
    // the pick's marker gone, as after `git cherry-pick --quit`: the paths still stand
    std::fs::remove_file(root.join(".git/CHERRY_PICK_HEAD")).unwrap();
    let stops = refusals(&root).unwrap();
    assert_eq!(stops.len(), 2, "{stops:?}");
    has(&stops[0], "1 path(s) unmerged in ");
    has(
        &stops[0],
        "(specs/open/features/451-x/tasks.md) - resolve each, then `git -C ",
    );
    has(&stops[1], "1 staged path(s) stand uncommitted in ");
    has(&stops[1], "(rust/held.rs) - commit them: `git -C ");
    put(
        &root,
        "specs/open/features/451-x/tasks.md",
        &with_line("T271"),
    );
    run_printed(&stops[0], "resolve each, then ");
    // unstaged as printed: an untracked file is no refusal of this check's
    run_printed(&stops[1], "(or unstage them: ");
    assert_eq!(refusals(&root).unwrap(), Vec::<String>::new());
    // past six paths the rest are counted
    for n in 0..8 {
        put(&root, &format!("rust/n{n}.rs"), "x");
    }
    git(&root, &["add", "-A"]);
    let stops = refusals(&root).unwrap();
    has(&stops[0], "9 staged path(s) stand uncommitted in ");
    has(&stops[0], "rust/n4.rs and 3 more) - commit them");
    // the count stands in the prose alone: the command names all nine, and run as printed unstages them
    run_printed(&stops[0], "(or unstage them: ");
    assert_eq!(refusals(&root).unwrap(), Vec::<String>::new());
}

#[test]
fn a_directory_that_is_no_git_tree_is_said_so() {
    let dir = scratch("unfinished-no-git");
    let err = refusals(&dir).unwrap_err();
    has(&err, "is no git tree");
    let said = cli(&dir);
    assert_eq!(said.code, 2);
    has(&said.stderr, "unfinished: ");
    assert!(super::git(Path::new("/"), &["-C", "\0"]).is_err());
}

#[test]
fn a_merge_left_uncommitted_is_named_with_the_command_that_finishes_it() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.finishing_command.
    // a merge that stands with nothing unmerged, its tree clean but for what it staged
    let (_dir, root) = repo("unfinished-merge");
    git(&root, &["checkout", "-q", "-b", "side"]);
    put(&root, "rust/side.rs", "fn side() {}\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "side"]);
    git(&root, &["checkout", "-q", "main"]);
    git(&root, &["merge", "-q", "--no-ff", "--no-commit", "side"]);
    let stops = refusals(&root).unwrap();
    assert_eq!(stops.len(), 1, "{stops:?}");
    has(&stops[0], "a merge is in progress in ");
    has(
        &stops[0],
        "(MERGE_HEAD, 1 staged path(s) uncommitted) - finish it: `git -C ",
    );
    run_printed(&stops[0], "finish it: ");
    assert_eq!(refusals(&root).unwrap(), Vec::<String>::new());
}

mod e2e;
