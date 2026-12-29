// A repair's builder is no builder of the status line's count, and its tree is registered as its brief takes it, minutes before the moved
// `owed` line that marks it is written, since that line waits until the builder has started. Read by that line alone, the count would run
// over its limit for as long as the brief compiles. So from the start of the runner's brief its tree is outside the count, with no mark
// until a builder works in it.

use std::path::{Path, PathBuf};
use std::time::Duration;

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::record::repo::utc_now;
use karo_lane::tiers::{set, By, LANE_DISPATCH};
use karo_queue::builder_queue::repairs::runner_held;
use karo_text::builder_pool::{self, Tree};
use serde_json::json;

use super::{ask, World};
use crate::dispatch::builder::{tier, SHELL};
use crate::dispatch::PROGRAM;

// The builders active, as the status line's head says them.
fn head(w: &World) -> String {
    let line = ask(&["segment"], &w.root).stdout;
    line.split_once(" / ").unwrap().0.to_owned()
}

// The trees outside the builder count.
fn outside(w: &World) -> Vec<PathBuf> {
    let trees = builder_pool::read_all(&w.common);
    let held = runner_held(&w.common, &trees);
    held.iter().map(|t| t.tree.clone()).collect()
}

#[test]
fn a_tree_a_repair_s_brief_is_making_ready_is_no_builder_of_the_count() {
    let w = World::new("flow-briefing");
    let now = utc_now();
    let by = By {
        why: "the flow of 497 T08",
        who: "test",
        utc: &now,
    };
    set(&w.coordinator, LANE_DISPATCH, "runner", by).unwrap();
    let entry = crate::repairs::Entry {
        feature: String::new(),
        tasks: Vec::new(),
        kind: "integrate".to_owned(),
        ejected: Vec::new(),
        batch: "main-abc".to_owned(),
        why: "main".to_owned(),
        units: vec!["rust-changed".to_owned()],
        attempt: String::new(),
    };
    let repair = crate::repairs::file_with(&w.common, &now, &entry, &[]).unwrap();
    // six task builders at work, and b9 the brief's
    let pool = w.root.parent().unwrap().to_path_buf();
    let b9 = pool.join("b9");
    std::fs::create_dir_all(&b9).unwrap();
    let mut trees = builder_pool::read_all(&w.common);
    trees.extend((2..7).map(|i| Tree {
        tree: pool.join(format!("b{i}")),
        feature: super::FEATURE.to_owned(),
        tasks: vec![format!("T1{i}")],
        since: String::new(),
    }));
    trees.push(Tree {
        tree: b9.clone(),
        feature: "main".to_owned(),
        tasks: vec![repair.clone()],
        since: String::new(),
    });
    builder_pool::write(&w.common, &trees).unwrap();
    let said = |t: &Path| json!({"t": utc_now(), "ev": "Phase", "tree": t}).to_string() + "\n";
    let busy: String = trees.iter().map(|t| said(&t.tree)).collect();
    put(&w.root, ".git/karo-events/_unassigned.jsonl", &busy);
    // the brief says it began, waits to be let go (90 s at most), then prints its block; the builder works on until it is ended
    let (began, go) = (w.root.join("began"), w.root.join("go"));
    let (shell, claude) = (w.root.join("shell"), w.root.join("claude"));
    let script = format!(
        "#!/bin/sh\ntouch '{}'\ni=0\nwhile [ ! -e '{}' ] && [ $i -lt 1800 ]; do sleep 0.05; i=$((i+1)); done\necho 'BUILDER-BRIEF main {repair} KIND=fix JOBS=1 TREE={}'\n",
        began.display(),
        go.display(),
        b9.display()
    );
    karo_gate_core::write_executable(&shell, &script);
    karo_gate_core::write_executable(&claude, "#!/bin/sh\nsleep 120\n");
    let env = |k: &str| match k {
        PROGRAM => Some(claude.to_string_lossy().into_owned()),
        SHELL => Some(shell.to_string_lossy().into_owned()),
        _ => None,
    };
    let fields = json!({"id": "check-7", "repair": repair, "line": "check-7 red"});
    let (during, built) = std::thread::scope(|s| {
        let owed = s.spawn(|| tier::owe(&w.common, &env, &fields));
        // ended by the brief begun, or by the start over without one; the limit is for a start that hangs, and only a failure waits it out
        let _ = karo_base::poll::until(Duration::from_secs(600), Duration::from_millis(20), || {
            began.exists() || owed.is_finished()
        });
        let during = (began.exists(), head(&w), outside(&w));
        std::fs::write(&go, "").unwrap();
        (during, owed.join().unwrap())
    });
    let pid = built.unwrap().unwrap().sent.pid;
    let after = (head(&w), outside(&w));
    crate::dispatch::builder::stop(&[pid]);
    assert_eq!(during, (true, "6".to_owned(), vec![b9.clone()]));
    // its builder started: marked as a lane repair's
    assert_eq!(after, ("6 + 1fix".to_owned(), vec![b9]));
}
