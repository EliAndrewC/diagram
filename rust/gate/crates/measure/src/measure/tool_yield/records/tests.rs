//! The records' readers on scratch files.

use std::path::Path;

use super::super::tests::put;
use super::*;

#[test]
fn the_readers_take_what_the_python_took() {
    assert!(utc("nope").abs() < f64::EPSILON);
    assert!((utc("1970-01-01T00:00:10Z") - 10.0).abs() < f64::EPSILON);
    let r = crate::checks::scratch("ty-records");
    assert!(jsonl(&r.join("missing")).is_empty());
    put(&r, "a.jsonl", "{\"a\": 1}\n[2]\nnope\n");
    assert_eq!(jsonl(&r.join("a.jsonl")).len(), 1);
    assert!(ledger_rows(&r).unwrap().is_empty());
    put(&r, "dev/review-ledger.md", "no table\n");
    assert!(ledger_rows(&r).unwrap().is_empty());
    assert!(guard_rows(&r.join("nowhere")).is_empty());
    std::fs::create_dir_all(r.join("logs/d.json")).unwrap();
    assert!(guard_rows(&r.join("logs")).is_empty());
}

#[test]
fn a_clone_reads_every_clone_beside_the_mirror() {
    let r = crate::checks::scratch("ty-dirs");
    for d in [".git", ".clones/a/.git", ".clones/.b/.git", ".clones/c"] {
        std::fs::create_dir_all(r.join(d)).unwrap();
    }
    put(&r, ".clones/f", "");
    let mut got = git_dirs(&r.join(".clones/a"));
    got.sort();
    assert_eq!(got, vec![r.join(".clones/a/.git"), r.join(".git")]);
    assert_eq!(git_dirs(&r), git_dirs(&r.join(".clones/c")));
    // a directory in no git tree is its own base: its clones beside it, here none
    let lone = crate::checks::scratch("ty-dirs-lone");
    assert!(git_dirs(&lone).is_empty());
}

#[test]
fn the_arbiter_counts_from_its_first_dispatch() {
    let mut t = Tools::new();
    let events = jsonl_of("{\"t\": \"2026-01-10T00:00:00Z\", \"ev\": \"SubagentStart\", \"agent\": \"round-arbiter\"}\n");
    tally_events(&mut t, &events, 0.0);
    let r = crate::checks::scratch("ty-arbiter");
    put(&r, "specs/1/arbiter.jsonl", "{\"ruling\": \"process-fault\", \"utc\": \"2026-01-01T00:00:00Z\"}\n{\"ruling\": \"process-fault\", \"utc\": \"2026-01-10T00:00:00Z\"}\n");
    assert!(tally_arbiter(&mut t, &r));
    assert_eq!(
        t[&("review".to_owned(), "round-arbiter".to_owned())].hits,
        1
    );
}

/// A line no hook wrote is passed over before its time is read (feature 451 T05): a gate tool's `Phase` line names the run's make
/// target, and is no run of it. A pin: `tally_events` branched on `ev` before it used the time, so no such line was ever counted.
#[test]
fn a_phase_or_a_bgend_line_is_no_run_of_its_target() {
    let mut t = Tools::new();
    let events = jsonl_of(
        "{\"t\": \"2026-01-10T00:00:00Z\", \"ev\": \"Phase\", \"make\": \"static\", \"step\": \"build\"}\n\
         {\"t\": \"2026-01-10T00:00:01Z\", \"ev\": \"BgEnd\", \"make\": \"static\", \"id\": \"x\"}\n",
    );
    tally_events(&mut t, &events, 0.0);
    assert!(t.is_empty());
}

fn jsonl_of(text: &str) -> Vec<Row> {
    objects(text)
}

/// THE DEVELOP BRANCH LAYOUT (463 T056): every tree is a worktree under `<checkout>/.worktrees/`, its `.git` a FILE, so the old
/// derivation (a tree's parent named `.clones`, else the tree itself, its `.git` a directory) found no git directory at all. The
/// resolver's main checkout is read instead: its git directory first, then any clone left under its `.clones/`, a worktree of
/// either never listed twice.
#[test]
fn a_layout_tree_reads_the_main_checkout_s_git_dir() {
    let d = crate::checks::scratch("ty-layout");
    let main = std::fs::canonicalize(d.path()).unwrap().join("diagram");
    let common = main.join(".git");
    let tree = |common: &Path, at: &Path, id: &str| {
        let gd = common.join("worktrees").join(id);
        std::fs::create_dir_all(&gd).unwrap();
        std::fs::create_dir_all(at).unwrap();
        std::fs::write(gd.join("commondir"), "../..\n").unwrap();
        std::fs::write(at.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
    };
    let coordinator = main.join(".worktrees/coordinator");
    tree(&common, &coordinator, "coordinator");
    tree(&common, &main.join(".worktrees/b1"), "b1");
    let entry = l7r_shared::builder_pool::Tree {
        tree: coordinator.clone(),
        feature: String::new(),
        tasks: vec![l7r_shared::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    l7r_shared::builder_pool::write(&common, &[entry]).unwrap();
    // a clone left from today's layout, and its pool tree beside it (a worktree: no git directory of its own)
    let old = main.join(".clones/a/.git");
    std::fs::create_dir_all(&old).unwrap();
    tree(&old, &main.join(".clones/a-b1"), "a-b1");
    let want = vec![common.clone(), old.clone()];
    assert_eq!(git_dirs(&coordinator), want);
    assert_eq!(git_dirs(&main.join(".worktrees/b1")), want);
    assert_eq!(git_dirs(&main), want);
    // today's: a pool tree beside its clone reads as the clone does, the mirror's first
    assert_eq!(git_dirs(&main.join(".clones/a-b1")), want);
}
