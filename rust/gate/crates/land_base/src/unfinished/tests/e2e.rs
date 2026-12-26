// The operations the repositories in memory do not run - a revert gone on with, a pick of several commits, a rebase and a mailbox apply -
// with each printed command run by the shell.

use super::{git, has, printed, put, refusals};
use crate::testkit::repo;

// The printed command, run by the shell.
fn run_printed(line: &str, after: &str) {
    let cmd = printed(line, after);
    let mut bash = std::process::Command::new("bash");
    let done = bash.args(["-c", cmd]).output().unwrap();
    assert!(done.status.success(), "{cmd}: {done:?}");
}

#[test]
fn a_revert_a_rebase_and_a_mailbox_apply_are_each_named_with_their_command() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.finishing_command.
    // Asserts HISTORY_NEVER_REWRITTEN.rebase_abort_passes.
    let (_dir, root) = repo("unfinished-revert");
    git(&root, &["checkout", "-q", "-b", "side"]);
    put(&root, "rust/side.rs", "fn side() {}\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "side"]);
    git(&root, &["checkout", "-q", "main"]);
    git(&root, &["merge", "-q", "--no-ff", "--no-edit", "side"]);
    // a revert left uncommitted
    git(&root, &["revert", "--no-commit", "side"]);
    let stops = refusals(&root).unwrap();
    has(&stops[0], "a revert is in progress in ");
    has(&stops[0], "-c core.editor=true revert --continue`");
    run_printed(&stops[0], "finish it: ");
    assert_eq!(refusals(&root).unwrap(), Vec::<String>::new());
    // a rebase, either of its directories, is named once and taken back, never continued
    git(&root, &["checkout", "-q", "side"]);
    put(&root, "rust/lib.rs", "fn side_edit() {}\n");
    git(&root, &["commit", "-qam", "side edits lib"]);
    git(&root, &["checkout", "-q", "main"]);
    put(&root, "rust/lib.rs", "fn main_edit() {}\n");
    git(&root, &["commit", "-qam", "main edits lib"]);
    let (rc, _) = super::super::git(&root, &["rebase", "side"]).unwrap();
    assert_ne!(rc, 0);
    std::fs::create_dir_all(root.join(".git/rebase-apply")).unwrap();
    let stops = refusals(&root).unwrap();
    assert_eq!(stops.len(), 1, "{stops:?}");
    has(&stops[0], "a rebase is in progress in ");
    has(
        &stops[0],
        "this project rewrites no history, take it back: `git -C ",
    );
    std::fs::remove_dir_all(root.join(".git/rebase-apply")).unwrap();
    // the printed command is the one form of `git rebase` the history guard lets through (its own test holds each printed form)
    let rest = &stops[0][stops[0].find("take it back: ").unwrap()..];
    assert!(rest.split('`').nth(1).unwrap().ends_with(" rebase --abort"));
    run_printed(&stops[0], "take it back: ");
    assert_eq!(refusals(&root).unwrap(), Vec::<String>::new());
    // a mailbox apply (git am) stopped on a patch that does not apply: named as itself, taken back by its own abort
    let patch = root.join("../p.patch");
    std::fs::write(&patch, "From 0000000000000000000000000000000000000000 Mon Sep 17 00:00:00 2001\nFrom: t <t@t>\nDate: Thu, 26 Nov 2026 00:00:00 +0000\nSubject: [PATCH] p\n\n---\n rust/gone.rs | 2 +-\n\ndiff --git a/rust/gone.rs b/rust/gone.rs\n--- a/rust/gone.rs\n+++ b/rust/gone.rs\n@@ -1 +1 @@\n-old\n+new\n-- \n2.0\n").unwrap();
    let (rc, _) = super::super::git(&root, &["am", &patch.to_string_lossy()]).unwrap();
    assert_ne!(rc, 0);
    let stops = refusals(&root).unwrap();
    assert_eq!(stops.len(), 1, "{stops:?}");
    has(&stops[0], "a mailbox apply (git am) is in progress in ");
    has(
        &stops[0],
        "(rebase-apply) - this project rewrites no history, take it back: `git -C ",
    );
    run_printed(&stops[0], "take it back: ");
    assert_eq!(refusals(&root).unwrap(), Vec::<String>::new());
}

#[test]
fn a_pick_of_several_commits_paused_between_two_is_refused() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.unfinished_refused.
    // the first commit's conflict resolved and committed by a plain `git commit`: no CHERRY_PICK_HEAD, a clean status, the second commit's
    // file not in the tree; only `sequencer/todo` tells that something is unfinished
    let (_dir, root) = repo("unfinished-sequencer");
    git(&root, &["checkout", "-q", "-b", "builder"]);
    put(&root, "rust/lib.rs", "fn builder() {}\n");
    git(&root, &["commit", "-qam", "A"]);
    put(&root, "rust/second.rs", "fn second() {}\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "B"]);
    git(&root, &["checkout", "-q", "main"]);
    put(&root, "rust/lib.rs", "fn main_edit() {}\n");
    git(&root, &["commit", "-qam", "main edits lib"]);
    let (rc, _) = super::super::git(&root, &["cherry-pick", "builder~1", "builder"]).unwrap();
    assert_ne!(rc, 0);
    // stopped on its first commit, the pick is named once, by its CHERRY_PICK_HEAD
    let stops = refusals(&root).unwrap();
    assert_eq!(stops.len(), 1, "{stops:?}");
    has(
        &stops[0],
        "(CHERRY_PICK_HEAD) - finish it: resolve 1 unmerged path(s)",
    );
    put(&root, "rust/lib.rs", "fn both() {}\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "A, resolved by hand"]);
    assert!(!root.join(".git/CHERRY_PICK_HEAD").exists());
    assert_eq!(git(&root, &["status", "--porcelain"]), "");
    assert!(!root.join("rust/second.rs").exists());
    let stops = refusals(&root).unwrap();
    assert_eq!(stops.len(), 1, "{stops:?}");
    has(
        &stops[0],
        "a cherry-pick of several commits is in progress in ",
    );
    has(&stops[0], "(sequencer/todo) - finish it: `git -C ");
    has(&stops[0], "(or take it back: `git -C ");
    has(&stops[0], " cherry-pick --abort`)");
    run_printed(&stops[0], "finish it: ");
    assert!(root.join("rust/second.rs").exists());
    assert_eq!(refusals(&root).unwrap(), Vec::<String>::new());
    // a revert of several, paused the same way, is named a revert
    std::fs::create_dir_all(root.join(".git/sequencer")).unwrap();
    std::fs::write(root.join(".git/sequencer/todo"), "revert 1234567 B\n").unwrap();
    let stops = refusals(&root).unwrap();
    has(&stops[0], "a revert of several commits is in progress in ");
    has(&stops[0], "-c core.editor=true revert --continue`");
}

#[test]
fn a_command_over_many_paths_and_names_the_shell_would_split_runs_as_printed() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.finishing_command.
    // Catches a command holding the prose's "and 3 more", and a name with a space, an apostrophe or a letter git escapes left bare.
    let (_dir, root) = repo("unfinished-many");
    let names = [
        "a.rs",
        "b.rs",
        "c.rs",
        "d.rs",
        "e.rs",
        "f g.rs",
        "it's.rs",
        "d\u{14d}ba's.rs",
        "$h.rs",
    ];
    let write = |text: &str| {
        for name in names {
            put(&root, &format!("rust/{name}"), text);
        }
    };
    let commit = |text: &str| {
        write(text);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", text]);
    };
    commit("base");
    git(&root, &["checkout", "-q", "-b", "side"]);
    commit("side");
    git(&root, &["checkout", "-q", "main"]);
    commit("main");
    let (rc, _) = crate::unfinished::git(&root, &["cherry-pick", "side"]).unwrap();
    assert_ne!(rc, 0);
    // the pick in progress: its add takes all nine, and the pick then goes on
    write("both");
    let stops = refusals(&root).unwrap();
    has(&stops[0], "resolve 9 unmerged path(s) (");
    has(&stops[0], " and 3 more), `git -C ");
    run_printed(&stops[0], "unmerged path(s)");
    run_printed(&stops[0], "then ");
    assert_eq!(refusals(&root).unwrap(), Vec::<String>::new());
    // the same nine unmerged with nothing in progress, then staged
    git(&root, &["reset", "-q", "--hard", "HEAD~1"]);
    let (rc, _) = crate::unfinished::git(&root, &["cherry-pick", "side"]).unwrap();
    assert_ne!(rc, 0);
    std::fs::remove_file(root.join(".git/CHERRY_PICK_HEAD")).unwrap();
    write("both");
    let stops = refusals(&root).unwrap();
    has(&stops[0], "9 path(s) unmerged in ");
    run_printed(&stops[0], "resolve each, then ");
    let stops = refusals(&root).unwrap();
    has(&stops[0], "9 staged path(s) stand uncommitted in ");
    run_printed(&stops[0], "(or unstage them: ");
    assert_eq!(refusals(&root).unwrap(), Vec::<String>::new());
}
