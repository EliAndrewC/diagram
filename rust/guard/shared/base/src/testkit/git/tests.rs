// The repository in memory: who it answers, a linked tree of it, and what it refuses to guess. `e2e.rs` holds its answers to the real
// git's.

use std::path::Path;

use super::{answer, run, stage};
use crate::tempdir::TempDir;
use crate::tool::{ask, ask_git_private, ask_within};

mod e2e;

fn top(tag: &str) -> crate::tempdir::Held<String> {
    let d = TempDir::new(&format!("git-in-memory-{tag}"));
    let at = d.path().canonicalize().unwrap();
    d.hold(at.to_string_lossy().into_owned())
}

// Every asker of the guards is answered from memory, a directory of no repository refused, and a thread whose repository is gone asks
// the real git again.
#[test]
fn the_askers_read_it_while_it_stands() {
    let held = top("askers");
    run(&held, &["init", "-q"]);
    let args = ["-C", held.as_str(), "status", "--porcelain"];
    std::fs::write(format!("{}/n.md", *held), "n\n").unwrap();
    let limit = std::time::Duration::from_secs(5);
    let root = Path::new("/");
    assert_eq!(ask(root, "git", &args, "").out, "?? n.md");
    assert_eq!(ask_within(root, "git", &args, limit).out, "?? n.md");
    assert_eq!(ask_git_private(root, &held, &args[2..]).out, "?? n.md");
    assert_eq!(answer(root, &["status"]).unwrap().code, 128);
    assert_eq!(
        answer(Path::new("/no/such"), &["status"]).unwrap().code,
        128
    );
    // another program is started as ever
    assert_eq!(ask(root, "echo", &["hi"], "").out, "hi");
    drop(held);
    assert!(answer(root, &["status"]).is_none());
}

// A linked tree is a repository of its own there, at the commit it was made from.
#[test]
fn a_linked_tree_stands_at_its_commit() {
    let held = top("linked");
    let at = held.as_str();
    run(at, &["init", "-q"]);
    std::fs::write(format!("{at}/f.md"), "f\n").unwrap();
    std::fs::write(format!("{at}/.gitignore"), "trees\n").unwrap();
    run(at, &["add", "."]);
    run(at, &["commit", "-q", "-m", "one"]);
    run(at, &["worktree", "add", "-q", "--detach", "trees/w"]);
    let tree = format!("{at}/trees/w");
    assert_eq!(run(&tree, &["rev-parse", "--show-toplevel"]).out, tree);
    let own = run(&tree, &["rev-parse", "--absolute-git-dir"]).out;
    assert_eq!(own, format!("{at}/.git/worktrees/w"));
    let common = ["rev-parse", "--path-format=absolute", "--git-common-dir"];
    assert_eq!(run(&tree, &common).out, format!("{at}/.git"));
    let head = |of: &str| run(of, &["rev-parse", "HEAD"]).out;
    assert_eq!(head(&tree), head(at));
    std::fs::write(format!("{tree}/f.md"), "changed\n").unwrap();
    assert_eq!(run(&tree, &["status", "--porcelain"]).out, " M f.md");
    assert_eq!(run(at, &["status", "--porcelain"]).out, "");
}

// A launcher a thread stands in for answers its words; another script is run.
#[test]
fn a_launcher_stood_in_for_starts_no_process() {
    let d = TempDir::new("launcher");
    let script = d.join("gate.sh");
    crate::testkit::launcher(&script, |words| crate::testkit::says(3, &words.join(" ")));
    let at = script.to_string_lossy();
    let said = ask(&d, "bash", &[&at, "plan", "x"], "");
    assert_eq!((said.code, said.out.as_str()), (3, "plan x"));
    let run = ask(&d, "bash", &["-c", "echo ran"], "");
    assert_eq!(run.out, "ran");
}

#[test]
#[should_panic(expected = "does not know")]
fn a_command_it_does_not_know_stops_the_test() {
    let held = top("unknown");
    run(&held, &["init", "-q"]);
    run(&held, &["bisect", "start"]);
}

#[test]
#[should_panic(expected = "does not know `--short`")]
fn an_option_it_does_not_know_stops_the_test() {
    let held = top("unknown-option");
    run(&held, &["init", "-q"]);
    run(&held, &["status", "--short"]);
}

// A linked tree is listed beside its checkout, on a branch or at a commit alone, and is gone once removed.
#[test]
fn the_linked_trees_are_listed_until_they_are_removed() {
    let held = top("listed");
    let at = held.as_str();
    run(at, &["init", "-q"]);
    run(at, &["commit", "-q", "--allow-empty", "-m", "one"]);
    run(at, &["worktree", "add", "-q", "w1"]);
    run(at, &["worktree", "add", "-q", "--detach", "w2"]);
    let head = run(at, &["rev-parse", "HEAD"]).out;
    let entry = |top: &str, on: &str| format!("worktree {top}\nHEAD {head}\n{on}\n\n");
    let (w1, w2) = (format!("{at}/w1"), format!("{at}/w2"));
    let first = entry(at, "branch refs/heads/main") + &entry(&w1, "branch refs/heads/w1");
    let list = || run(at, &["worktree", "list", "--porcelain"]).out;
    let all = first.clone() + &entry(&w2, "detached");
    assert_eq!(list(), all.trim_end());
    assert!(run(at, &["worktree", "remove", "--force", &w2]).ok());
    assert_eq!(list(), first.trim_end());
    assert!(!Path::new(&w2).exists());
    assert!(!run(at, &["worktree", "remove", "--force", &w2]).ok());
}

// A held index lock refuses what would write the index, in git's words, and nothing that only reads it.
#[test]
fn a_held_index_lock_refuses_the_writes() {
    let held = top("locked");
    let at = held.as_str();
    run(at, &["init", "-q"]);
    std::fs::write(Path::new(at).join("f.md"), "f\n").unwrap();
    std::fs::write(Path::new(at).join(".git/index.lock"), "").unwrap();
    let said = run(at, &["add", "."]);
    assert_eq!(said.code, 128);
    let why = format!("fatal: Unable to create '{at}/.git/index.lock': File exists.");
    assert_eq!(said.err, why);
    assert_eq!(run(at, &["status", "--porcelain"]).out, "?? f.md");
}

// A stage set by hand is the one read, and leaves the path unmerged with no other side to take.
#[test]
fn a_stage_set_by_hand_leaves_its_path_unmerged() {
    let held = top("staged");
    let at = held.as_str();
    run(at, &["init", "-q"]);
    std::fs::write(Path::new(at).join("f.md"), "f\n").unwrap();
    run(at, &["add", "."]);
    stage(Path::new(at), "f.md", [Some("base\n"), None, None]);
    assert_eq!(
        run(at, &["diff", "--name-only", "--diff-filter=U"]).out,
        "f.md"
    );
    assert_eq!(run(at, &["show", ":1:f.md"]).out, "base");
    assert!(!run(at, &["checkout", "--ours", "--", "f.md"]).ok());
}

// Lines git would join by itself, and a question of an unmerged tree it would word its own way, stop the test.
#[test]
fn what_the_merge_does_not_work_out_stops_the_test() {
    let stops = |tag: &str, theirs: &str, last: &[&str]| {
        let held = top(tag);
        let at = held.as_str();
        let put = |text: &str| std::fs::write(Path::new(at).join("f.md"), text).unwrap();
        run(at, &["init", "-q", "-b", "main"]);
        put("1\n2\n3\n");
        run(at, &["add", "."]);
        run(at, &["commit", "-qm", "base"]);
        run(at, &["checkout", "-q", "-b", "side"]);
        put(theirs);
        run(at, &["commit", "-qam", "theirs"]);
        run(at, &["checkout", "-q", "main"]);
        put("one\n2\n3\n");
        run(at, &["commit", "-qam", "ours"]);
        let end = || {
            run(at, &["merge", "-q", "side"]);
            run(at, last);
        };
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(end)).is_err()
    };
    assert!(stops("joined", "1\n2\nthree\n", &["show", "HEAD:f.md"]));
    assert!(!stops("met", "uno\n2\n3\n", &["show", "HEAD:f.md"]));
    assert!(stops("asked", "uno\n2\n3\n", &["status", "--porcelain"]));
}
