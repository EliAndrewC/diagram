// ONE TREE, ONE LAUNCHED BUILDER (477 T556): the runner's two launches of a builder into a pool tree - the batch step's fix-up
// (`dispatch::builder::send`) and the run list's sweep ([`next`]) - each run `make builder-brief`, which hands back the tree a task
// already holds, so on 2026-12-15 repair r530 ran as two `claude -p` on b6 at once (pid 4127475, the fix-up's, at 05:27:30Z; pid
// 4177026, the run list's, at 05:27:44Z). A launch into a tree a live builder the runner started still works is refused, whichever
// path comes second. No real `claude` is ever started: the program is a stand-in this test started and kills itself.

use std::path::{Path, PathBuf};

use l7r_shared::lane_wake::agent::lives;
use l7r_shared::lane_wake::take_unread;
use l7r_shared::tiers::{set, LANE_DISPATCH};

use super::{moves_named, repo, run_list, BY};
use crate::dispatch::builder::{owe, send, CLAIMED};
use crate::dispatch::run::{next, DISPATCHED, REFUSED};
use crate::dispatch::PROGRAM;
use crate::log;

// The repair's name as the run list's walk names it, and its brief command printing a block whose marker names `tree`.
fn r530(tree: &Path) -> (String, String) {
    (
        "477 477:T537,486:T25 (repair r530)".to_owned(),
        format!(
            "printf 'BUILDER-BRIEF 477 T537 KIND=fixup JOBS=1 TREE={}\\nSTOP POINT (fixup): x\\n'",
            tree.display()
        ),
    )
}

// A stand-in builder that lives until killed, and the environment naming it.
fn stub(t: &Path) -> String {
    let stub = t.join("stub");
    l7r_gate_core::write_executable(&stub, "#!/bin/sh\nexec sleep 30\n");
    stub.to_string_lossy().into_owned()
}

// The test's own started builder's group killed (fix.md, 468 T190: a pid its own spawn returned, above 1).
fn kill(pid: u32) {
    l7r_shared::signal::send(
        l7r_shared::signal::Target::Group(pid),
        l7r_shared::signal::SIGKILL,
    );
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_run_list_s_launch_into_a_tree_the_fix_up_s_builder_works_is_refused() {
    let (t, common) = repo("t556-fixup-first");
    let tree = t.path().join("b6");
    std::fs::create_dir_all(&tree).unwrap();
    let program = stub(t.path());
    let env = |k: &str| (k == PROGRAM).then(|| program.clone());
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let (name, cmd) = r530(&tree);
    run_list(&common, &[&name], "2026-12-14T04:03:20Z");
    let fixup = send(&common, &env, ("lane-486", "r530"), &cmd, &[]).unwrap();
    let second = next(&common, &env, "2026-12-15T05:27:44Z", Some((name, cmd)));
    let started: Vec<u32> = moves_named(&common, DISPATCHED)
        .iter()
        .filter_map(|d| d["pid"].as_u64().and_then(|p| u32::try_from(p).ok()))
        .collect();
    started.iter().for_each(|p| kill(*p));
    kill(fixup.sent.pid);
    assert_eq!(started, Vec::<u32>::new());
    assert_eq!(
        second.last().map(|l| l["move"].clone()),
        Some(REFUSED.into())
    );
    let said = second.last().unwrap()["said"].as_str().unwrap().to_owned();
    let pid = fixup.sent.pid.to_string();
    let named = said.contains(&format!("a builder already works {}", tree.display()));
    assert!(named, "{said}");
    assert!(said.contains(&pid) && said.contains("lane-486"), "{said}");
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_fix_up_s_owed_line_whose_builder_already_works_names_it_and_claims_no_tree() {
    let (t, common) = repo("t556-fixup-twice");
    let tree = t.path().join("b6");
    std::fs::create_dir_all(&tree).unwrap();
    let program = stub(t.path());
    let env = |k: &str| (k == PROGRAM).then(|| program.clone());
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let (_, cmd) = r530(&tree);
    let first = send(&common, &env, ("lane-486", "r530"), &cmd, &[]).unwrap();
    let owed = owe(&common, &env, ("lane-486", "r530"), &cmd, "lane: r530").unwrap();
    if let Some(b) = &owed {
        kill(b.sent.pid);
    }
    kill(first.sent.pid);
    assert_eq!(owed, None);
    let said = take_unread(&common);
    let head = format!(
        "lane: r530 - the runner's brief took the pool tree {} but started no builder: a builder already works {}: pid {} (lane-486, launched ",
        tree.display(),
        tree.display(),
        first.sent.pid
    );
    assert_eq!(said.len(), 1);
    assert!(said[0].starts_with(&head), "{said:?}");
    let last = log::read(&common).to_vec().pop().unwrap();
    assert!(last.get(CLAIMED).is_none() && last.get("moved").is_none());
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_fix_up_s_launch_into_a_tree_the_run_list_s_builder_works_is_refused() {
    let (t, common) = repo("t556-run-first");
    let tree: PathBuf = t.path().join("b6");
    std::fs::create_dir_all(&tree).unwrap();
    let program = stub(t.path());
    let env = |k: &str| (k == PROGRAM).then(|| program.clone());
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let (name, cmd) = r530(&tree);
    run_list(&common, &[&name], "2026-12-14T04:03:20Z");
    let first = next(
        &common,
        &env,
        "2026-12-15T05:26:53Z",
        Some((name, cmd.clone())),
    );
    let pid = first.last().unwrap()["pid"].as_u64().unwrap();
    let second = send(&common, &env, ("lane-486", "r530"), &cmd, &[]);
    if let Ok(b) = &second {
        kill(b.sent.pid);
    }
    // the fix-up's own line: unmoved, naming the live builder, the tree claimed for no hand brief (a third), owing the session
    // nothing - no second brief is run (489 T60), and the run list says its builder's end
    let owed = owe(&common, &env, ("lane-486", "r530"), &cmd, "lane: r530").unwrap();
    if let Some(b) = &owed {
        kill(b.sent.pid);
    }
    kill(u32::try_from(pid).unwrap());
    assert_eq!(first.last().unwrap()["move"], DISPATCHED);
    assert!(second.is_err(), "{second:?}");
    assert_eq!(owed, None);
    let said = take_unread(&common);
    let head = format!(
        "lane: r530 - the run list's builder run-477-r530 (pid {pid}, output {}) works it in {}, ",
        first.last().unwrap()["agent_log"].as_str().unwrap(),
        tree.display()
    );
    assert_eq!(said.len(), 1);
    assert!(said[0].starts_with(&head), "{said:?}");
    let last = log::read(&common).to_vec().pop().unwrap();
    let unclaimed = last.get(CLAIMED).is_none() && last.get("moved").is_none();
    assert!(unclaimed, "{last}");
    assert_eq!(last[l7r_shared::lane_wake::INFO], true);
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_tree_whose_builder_ended_takes_a_new_one() {
    let (t, common) = repo("t556-ended");
    let tree = t.path().join("b6");
    std::fs::create_dir_all(&tree).unwrap();
    let program = stub(t.path());
    let env = |k: &str| (k == PROGRAM).then(|| program.clone());
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let (name, cmd) = r530(&tree);
    run_list(&common, &[&name], "2026-12-14T04:03:20Z");
    let fixup = send(&common, &env, ("lane-486", "r530"), &cmd, &[]).unwrap();
    kill(fixup.sent.pid);
    let proc = Path::new("/proc");
    assert!(super::within(|| !lives(
        proc,
        u64::from(fixup.sent.pid),
        "lane-486"
    )));
    let again = next(&common, &env, "2026-12-15T05:40:00Z", Some((name, cmd)));
    let d = again.last().unwrap();
    if let Some(p) = d["pid"].as_u64() {
        kill(u32::try_from(p).unwrap());
    }
    assert_eq!(d["move"], DISPATCHED);
}
