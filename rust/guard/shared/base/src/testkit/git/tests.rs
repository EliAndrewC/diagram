// The guards' askers over a repository in memory. What that repository answers is its own crate's tests' (`l7r_held_git`).

use std::path::Path;

use super::{answer, run};
use crate::tempdir::TempDir;
use crate::tool::{ask, ask_git_private, ask_within};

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
