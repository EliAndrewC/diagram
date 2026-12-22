// The repository in memory: who it answers, a linked tree of it, and what it refuses to guess. `e2e.rs` holds its answers to the real
// git's.

use std::path::Path;

use super::{answer, run};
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
