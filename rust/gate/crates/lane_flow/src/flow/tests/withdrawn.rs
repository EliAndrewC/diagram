// A run-list builder whose task is withdrawn (`make builder-done ALREADY_BUILT=`: a `withdrawn` line of the pool's log, its tree freed)
// while its process lives on is still the tree's at the next pick. The runner's launch record names it alive, and the handout
// (`builder_tree/launched.rs` of the `task_tree` crate) passes the tree over, so that no second builder works beside it. The runner's sweep
// ends it at once, its report written, without the usual grace; the tree is then free to hand out.

use std::path::Path;
use std::time::Duration;

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_core::record::repo::utc_now;
use karo_lane_facts::launched;
use karo_text::builder_pool;
use serde_json::json;

use super::{World, DEVELOP, FEATURE, STAGING};
use crate::dispatch::run::{next, outlived, DISPATCHED, WITHDRAWN};
use crate::dispatch::PROGRAM;

#[test]
fn a_withdrawn_builder_still_alive_at_the_next_pick_is_passed_over_then_reaped_at_once() {
    let w = World::new("flow-withdrawn");
    let stub = w.root.join("stub");
    karo_gate_core::write_executable(&stub, "#!/bin/sh\nsleep 30\n");
    let program = stub.to_string_lossy().into_owned();
    let env = |k: &str| (k == PROGRAM).then(|| program.clone());
    let names = vec![("900 T01".to_owned(), None)];
    karo_lane::pool_hold::run::set(
        &w.common,
        &names,
        ("the GM's run", "2026-12-17T03:00:00Z"),
        (false, 2, 10),
    )
    .unwrap();
    let report = w.common.join("karo-reports/900-T01.md");
    let cmd = format!(
        "printf 'BUILDER-BRIEF 900 T01 KIND=fix JOBS=1 TREE={}\\nREPORT to {}\\n'",
        w.tree.display(),
        report.display()
    );
    let made = next(
        &w.common,
        &env,
        &utc_now(),
        Some(("900 T01".to_owned(), cmd)),
    );
    assert_eq!(
        made.last().map(|l| l["move"].clone()),
        Some(DISPATCHED.into()),
        "{made:?}"
    );
    let pid = u32::try_from(made.last().unwrap()["pid"].as_u64().unwrap()).unwrap();
    // the group of the builder the test itself started is killed whatever the asserts say, a failing one too
    let _killed = Killed(pid);
    // its builder withdraws the task: the pool's line, the tree freed, its report written
    let pool = w.common.join(karo_text::names::POOL_LOG);
    let was = std::fs::read_to_string(&pool).unwrap_or_default();
    let line = json!({"utc": utc_now(), "event": "withdrawn", "tree": w.tree.to_string_lossy(), "detail": "900 T01", "commit": "abc"});
    std::fs::write(&pool, format!("{was}{line}\n")).unwrap();
    let mut trees = builder_pool::read_all(&w.common);
    trees
        .iter_mut()
        .filter(|t| t.tree == w.tree)
        .for_each(|t| t.tasks.clear());
    builder_pool::write(&w.common, &trees).unwrap();
    std::fs::create_dir_all(report.parent().unwrap()).unwrap();
    std::fs::write(&report, "STATE: stopped before building: already built\n").unwrap();
    // the next pick: the tree is free, but its launched builder still works there
    let file = launched::path(&w.common);
    let proc = Path::new("/proc");
    assert!(builder_pool::read(&w.common)
        .iter()
        .any(|t| t.tree == w.tree && t.free()));
    // its marker is in its environment once its program has started, which on a loaded machine it may not have done yet: the shell forked
    // and not yet exec'd still reads as the test's own
    let started = (0..500).any(|_| {
        std::thread::sleep(Duration::from_millis(10));
        launched::working(&file, proc, &w.tree).is_some()
    });
    assert!(started);
    assert_eq!(
        launched::working(&file, proc, &w.tree).map(|l| l.pid),
        Some(u64::from(pid))
    );
    // the runner's sweep ends it at once (its clock in whole seconds: one past the report's write)
    let after = std::time::UNIX_EPOCH.elapsed().unwrap().as_secs() + 2;
    let now = karo_os::iso::utc(after);
    let reaped = outlived(&w.common, &now, proc, crate::dispatch::reap::REAP_S);
    let ended = (0..250).any(|_| {
        std::thread::sleep(Duration::from_millis(20));
        launched::working(&file, proc, &w.tree).is_none()
    });
    assert_eq!(reaped.len(), 1, "{reaped:?}");
    assert_eq!(reaped[0]["why"], WITHDRAWN);
    assert!(ended);
}

// The started builder's process group `0`, killed when the test ends however it ends.
struct Killed(u32);

impl Drop for Killed {
    fn drop(&mut self) {
        karo_os::signal::send(
            karo_os::signal::Target::Group(self.0),
            karo_os::signal::SIGKILL,
        );
    }
}

// A TASK BUILT BY A COMMIT THAT LEFT ITS BOX OPEN, on `staging` and `develop` already, then dispatched again (501 T49): its builder's
// `make builder-done ALREADY_BUILT=` closes the box on `staging`, naming the commit, and the next promotion takes it to `develop`.
#[test]
fn a_task_whose_own_commit_was_promoted_is_closed_as_built_and_its_tick_promoted() {
    let w = World::new("flow-built-by-hand");
    let c = &w.coordinator;
    put(c, "notes/by-hand.md", "the first task's work\n");
    git(c, &["add", "-A"]);
    git(c, &["commit", "-qm", "900 T01 and another: built by hand"]);
    let built = git(c, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &built]);
    assert!(w.promote());
    assert!(!w.ticked_at(DEVELOP, "T01"));
    let args = ["T01".to_owned(), FEATURE.to_owned()];
    let var = |name: &str| match name {
        "ALREADY_BUILT" => "the coordinator built it".to_owned(),
        _ => String::new(),
    };
    let said = karo_gate_land::hand_in_with(&args, &w.tree, &var);
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let named = format!("(its code: {})", &built[..10]);
    let closed = |rev: &str| {
        let tasks = w.tasks_at(rev);
        let line = tasks.lines().find(|l| l.contains(" T01 ")).unwrap_or("");
        line.starts_with("- [x] T01 ") && line.ends_with(&named)
    };
    assert!(closed(STAGING), "{}", w.tasks_at(STAGING));
    assert!(w.promote());
    assert!(closed(DEVELOP), "{}", w.tasks_at(DEVELOP));
}

// A TASK ANOTHER HAND-IN TICKED while its own builder was at work (527 T77): the builder's `ALREADY_BUILT=` leaves `staging` where it
// stands and frees the tree, where a refusal would leave it held.
#[test]
fn a_task_ticked_under_its_builder_ends_with_its_tree_freed() {
    let w = World::new("flow-ticked-under");
    let c = &w.coordinator;
    karo_gate_core::ci::fixtures::tick(c, super::SPEC, &["T01"]);
    git(c, &["add", "-A"]);
    git(c, &["commit", "-qm", "900 T02: builds T01 too"]);
    let at = git(c, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &at]);
    let args = ["T01".to_owned(), FEATURE.to_owned()];
    let var = |name: &str| match name {
        "ALREADY_BUILT" => "T02's hand-in".to_owned(),
        _ => String::new(),
    };
    let said = karo_gate_land::hand_in_with(&args, &w.tree, &var);
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    assert!(said.stdout.contains(" freed - nothing owed"));
    assert_eq!(git(&w.root, &["rev-parse", STAGING]), at);
    assert_eq!(builder_pool::holding(&w.common, FEATURE, "T01"), None);
}

// A FIND FILED IN THE TREE OF A TASK FOUND ALREADY BUILT (S2577): the builder's `ALREADY_BUILT=` files it onto `staging`, then withdraws
// the task, and the next promotion takes both to `develop`. Refused, the find was left for the session to file by hand.
#[test]
fn a_find_filed_beside_a_task_already_built_is_filed_and_promoted_with_its_withdrawal() {
    let w = World::new("flow-built-filed");
    let find = karo_gate_core::ci::fixtures::task_file(super::SPEC, "T09");
    karo_gate_core::ci::fixtures::tasks(&w.tree, super::SPEC, &["T09 a find"]);
    let args = ["T01".to_owned(), FEATURE.to_owned()];
    let var = |name: &str| match name {
        "ALREADY_BUILT" => "it stands".to_owned(),
        _ => String::new(),
    };
    let said = karo_gate_land::hand_in_with(&args, &w.tree, &var);
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    assert_eq!(builder_pool::holding(&w.common, FEATURE, "T01"), None);
    let holds = |rev: &str| git(&w.root, &["ls-tree", "--name-only", rev, "--", &find]) == find;
    assert!(holds(STAGING) && w.ticked_at(STAGING, "T01"));
    assert!(w.promote());
    assert!(holds(DEVELOP) && w.ticked_at(DEVELOP, "T01"));
}
