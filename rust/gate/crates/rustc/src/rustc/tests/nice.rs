// A run in a builder's tree lowers its CPU priority at its start, so that the lane's builds get the CPU first; one on the critical path,
// or in any other tree, does not (`nice.rs`).

use std::cell::RefCell;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use l7r_base::env::Rooted;
use l7r_base::tempdir::TempDir;
use serde_json::json;

use crate::rustc::nice::{
    answer, at_start, group, group_nice, lower, of, proc_of, to_stderr, DEFAULT, KNOB,
};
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

// A session of its own whose leader is `program`: a shell blocked on its own builtin `read` (no child to leave behind), or `sleep`.
fn session(shell: bool) -> Child {
    let mut cmd = Command::new("setsid");
    if shell {
        cmd.args(["bash", "-c", "read -r -t 30 x; true"]);
    } else {
        cmd.args(["sleep", "30"]);
    }
    let child = cmd.stdin(Stdio::piped()).spawn().unwrap();
    // looked at only once it leads its own session under its own name: before its exec it stands in the test's
    let name = if shell { "bash" } else { "sleep" };
    let stat = format!("/proc/{}/stat", child.id());
    let led = || {
        let line = std::fs::read_to_string(&stat).unwrap_or_default();
        let own = format!("{} ({name}) S ", child.id());
        line.starts_with(&own) && line.split(' ').nth(5) == Some(&child.id().to_string())
    };
    assert!(l7r_base::poll::until(
        Duration::from_secs(5),
        Duration::from_millis(1),
        led
    ));
    child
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

// Catches: a shell-led session's group left at 0, where the scheduler shares the cores between sessions first; a group lowered whose
// leader is no shell (the agent's own process, whose group holds the coordinating session); a group lowered back
// Asserts COMPILER_PLACES_SHARED.builders_yield_cpu.
#[test]
fn a_shell_led_sessions_group_is_made_nicer_and_no_other_is() {
    // a new session's group starts at its creator's niceness, so each figure is read from where it starts. This is the one test that writes a
    // group: the kernel takes one such write a tenth of a second from the whole machine, so two of them would wait for each other
    let held = pool_tree(true);
    let shell = session(true);
    let start = group_nice(shell.id()).unwrap();
    let n = (start + 2).min(19);
    let root = Rooted::with(held.path(), &[(KNOB, &n.to_string())]);
    let reply = answer(&root, &words(&[&shell.id().to_string()]));
    assert_eq!((reply.code, reply.stderr.as_str()), (0, ""));
    assert_eq!(group_nice(shell.id()), Some(n));
    assert!(group(shell.id(), n - 1));
    assert_eq!(group_nice(shell.id()), Some(n));
    ended(shell);
    let other = session(false);
    let start = group_nice(other.id()).unwrap();
    assert!(group(other.id(), (start + 2).min(19)));
    assert_eq!(group_nice(other.id()), Some(start));
    ended(other);
}

// Catches: the shell's tool build of a builder's tree not lowered by the step, and a pid it cannot use taken
// Asserts COMPILER_PLACES_SHARED.builders_yield_cpu.
#[test]
fn the_step_lowers_the_launcher_it_names() {
    let held = pool_tree(true);
    let root = Rooted::with(held.path(), &[]);
    let other = session(false);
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

// `0` is this process, and a line with nothing to say prints nothing.
#[test]
fn this_process_is_named_self() {
    assert_eq!(proc_of(0), "/proc/self");
    assert_eq!(proc_of(7), "/proc/7");
    to_stderr("");
}
