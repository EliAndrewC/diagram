// A run in a builder's tree lowers its CPU priority at its start, so that the lane's builds get the CPU first; one on the critical path,
// or in any other tree, does not (`nice.rs`).

use std::cell::RefCell;
use std::path::Path;
use std::process::{Child, Command};

use karo_os::tempdir::TempDir;
use karo_text::env::Rooted;
use serde_json::json;

use crate::rustc::nice::{answer, at_start, lower, of, to_stderr, DEFAULT, KNOB};
use crate::rustc::slot::critical::MARK;

// A checkout whose builders' pool holds it for a task, or names it free.
fn pool_tree(held: bool) -> TempDir {
    let dir = TempDir::new("nice-tree");
    let common = dir.path().join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let tasks: Vec<&str> = if held { vec!["T37"] } else { Vec::new() };
    let tree = json!({"tree": dir.path(), "feature": "501", "tasks": tasks, "since": "2026-12-21T00:00:00Z"});
    std::fs::write(
        common.join("builder-pool.json"),
        format!("{}\n", json!({"trees": [tree]})),
    )
    .unwrap();
    dir
}

fn niceness(root: &Path, vars: &[(&str, &str)]) -> Option<i32> {
    of(&Rooted::with(root, vars))
}

// The niceness of the process `pid`: the 19th field of its stat line, read past the command's closing parenthesis.
fn nice_of(pid: u32) -> i32 {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap();
    let after = &stat[stat.rfind(')').unwrap() + 2..];
    after.split(' ').nth(16).unwrap().parse().unwrap()
}

fn sleeper() -> Child {
    Command::new("sleep").arg("30").spawn().unwrap()
}

fn ended(mut child: Child) {
    child.kill().unwrap();
    child.wait().unwrap();
}

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

// Catches: a builder's run left level with the lane's, a critical one or another tree's lowered, and the knob not read or not bounded
// Asserts COMPILER_PLACES_SHARED.builders_yield_cpu.
#[test]
fn a_builders_run_off_the_critical_path_is_lowered_and_no_other_is() {
    let held = pool_tree(true);
    assert_eq!(niceness(held.path(), &[]), Some(DEFAULT));
    assert_eq!(niceness(held.path(), &[(KNOB, " 12 ")]), Some(12));
    assert_eq!(niceness(held.path(), &[(KNOB, "40")]), Some(19));
    assert_eq!(niceness(held.path(), &[(KNOB, "0")]), None);
    assert_eq!(niceness(held.path(), &[(MARK, "1")]), None);
    assert_eq!(niceness(pool_tree(false).path(), &[]), None);
    let outside = TempDir::new("nice-outside");
    assert_eq!(niceness(outside.path(), &[]), None);
}

// Catches: a niceness not set, one lowered back toward 0 (refused unprivileged), and a refusal not said
// Asserts COMPILER_PLACES_SHARED.builders_yield_cpu.
#[test]
fn a_run_is_made_nicer_never_less_nice_and_a_refusal_is_said() {
    let held = pool_tree(true);
    let root = Rooted::with(held.path(), &[]);
    let mut child = sleeper();
    let said = RefCell::new(String::new());
    let say = |s: &str| said.borrow_mut().push_str(s);
    at_start(&root, child.id(), &say);
    assert_eq!(nice_of(child.id()), DEFAULT);
    assert!(lower(child.id(), 2));
    assert_eq!(nice_of(child.id()), DEFAULT);
    assert!(said.borrow().is_empty());
    child.kill().unwrap();
    child.wait().unwrap();
    // a process gone: the kernel refuses, and the run says so
    at_start(&root, child.id(), &say);
    assert!(
        said.borrow().contains("kept its CPU priority"),
        "{}",
        said.borrow()
    );
    // a tree no builder holds: nothing asked, nothing said
    let other = pool_tree(false);
    said.borrow_mut().clear();
    at_start(&Rooted::with(other.path(), &[]), child.id(), &say);
    assert!(said.borrow().is_empty());
}

// Catches: the shell's tool build of a builder's tree not lowered by the step, and a pid it cannot use taken
// Asserts COMPILER_PLACES_SHARED.builders_yield_cpu.
#[test]
fn the_step_lowers_the_launcher_it_names() {
    let held = pool_tree(true);
    let root = Rooted::with(held.path(), &[]);
    let other = sleeper();
    let pid = other.id().to_string();
    let was = nice_of(other.id());
    let reply = answer(&root, &words(&[&pid]));
    assert_eq!((reply.code, reply.stderr.as_str()), (0, ""));
    assert_eq!(nice_of(other.id()), was.max(DEFAULT));
    ended(other);
    for bad in [&[][..], &["1"], &["x"]] {
        assert_eq!(answer(&root, &words(bad)).code, 2);
    }
    let gone = answer(&root, &words(&[&pid]));
    assert!(gone.stderr.contains("refused"), "{}", gone.stderr);
}

// A line with nothing to say prints nothing.
#[test]
fn an_empty_line_prints_nothing() {
    to_stderr("");
}
