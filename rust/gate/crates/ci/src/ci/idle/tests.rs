// The idle timer's mark and the walk up to it.

use std::collections::BTreeMap;

use super::super::fixtures::scratch;
use super::{ancestors, guarded, idle_context, LiveTable, Table};

#[derive(Default)]
struct Pretend(BTreeMap<u32, (Option<u32>, &'static str)>);

impl Table for Pretend {
    fn parent(&self, pid: u32) -> Option<u32> {
        self.0.get(&pid).and_then(|(p, _)| *p)
    }

    fn cmdline(&self, pid: u32) -> String {
        self.0.get(&pid).map_or("", |(_, c)| c).to_owned()
    }
}

#[test]
fn the_walk_ends_at_init_at_a_vanished_process_and_at_its_depth_cap() {
    let mut t = Pretend::default();
    t.0.insert(5, (Some(4), ""));
    t.0.insert(4, (Some(1), ""));
    assert_eq!(ancestors(5, &t), [4, 1]);
    assert_eq!(ancestors(9, &t), Vec::<u32>::new());
    t.0.insert(7, (Some(0), ""));
    assert_eq!(ancestors(7, &t), Vec::<u32>::new());
    let mut deep = Pretend::default();
    for pid in 2..100 {
        deep.0.insert(pid, (Some(pid + 1), ""));
    }
    assert_eq!(ancestors(2, &deep).len(), 64);
}

// Asserts IDLE_SESSION_RUNS_TESTS.own_record.
#[test]
fn idle_needs_the_marker_an_ancestor_and_the_timer_s_command_line() {
    let dir = scratch("idle");
    let mut t = Pretend::default();
    t.0.insert(5, (Some(4), ""));
    t.0.insert(4, (Some(1), "karo-guard --idle-tests timer x"));
    assert!(!idle_context(&dir, 5, &t));
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    std::fs::write(dir.join(".git/idle-tests.running"), "4\n").unwrap();
    assert!(idle_context(&dir, 5, &t));
    assert!(!idle_context(&dir, 9, &t));
    t.0.insert(4, (Some(1), "something else"));
    assert!(!idle_context(&dir, 5, &t));
    assert!(!LiveTable.cmdline(std::process::id()).is_empty());
    assert_eq!(LiveTable.parent(u32::MAX), None);
    assert!(LiveTable.parent(std::process::id()).is_some());
}

// A tree whose `.git` is a file, as every worktree's is, reads the idle timer's mark from the git common directory, where the timer
// writes it (`idle_tests_hooks::state_file`), never `<tree>/.git/...`.
// Asserts IDLE_SESSION_RUNS_TESTS.own_record.
#[test]
fn a_worktree_reads_the_idle_timer_s_mark_from_the_common_directory() {
    let dir = scratch("idle-layout");
    let checkout = std::fs::canonicalize(&dir).unwrap().join("karo");
    // a worktree as git writes it: its `.git` a file that names its own directory under the common one
    let b1 = checkout.join(".worktrees/b1");
    let own = checkout.join(".git/worktrees/b1");
    std::fs::create_dir_all(&own).unwrap();
    std::fs::create_dir_all(&b1).unwrap();
    std::fs::write(
        own.join("commondir"),
        "../..
",
    )
    .unwrap();
    std::fs::write(
        b1.join(".git"),
        format!(
            "gitdir: {}
",
            own.display()
        ),
    )
    .unwrap();
    let mut t = Pretend::default();
    t.0.insert(5, (Some(4), ""));
    t.0.insert(4, (Some(1), "karo-guard --idle-tests timer x"));
    assert!(!idle_context(&b1, 5, &t));
    std::fs::write(checkout.join(".git/idle-tests.running"), "4\n").unwrap();
    for tree in [&checkout, &b1] {
        assert!(idle_context(tree, 5, &t), "{}", tree.display());
    }
}

// Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_under_make.
#[test]
fn the_mark_is_refused_outside_make_and_answered_under_it() {
    use karo_gate_core::via_make::Procs;
    struct Tree(&'static str, String);
    impl Procs for Tree {
        fn ancestry(&self) -> Vec<u32> {
            vec![2]
        }
        fn comm(&self, _pid: u32) -> String {
            self.0.to_owned()
        }
        fn cwd(&self, _pid: u32) -> String {
            self.1.clone()
        }
        fn cmdline(&self, _pid: u32) -> Vec<String> {
            Vec::new()
        }
    }
    let dir = scratch("idle-guard");
    let at = dir.display().to_string();
    assert_eq!(guarded(&dir, &Tree("bash", at.clone())).code, 2);
    assert_eq!(guarded(&dir, &Tree("make", at)).stdout, "0\n");
}
