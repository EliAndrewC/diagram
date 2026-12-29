// A repair whose entry names no feature, and whose one ejected change was a hand-in of a `main` repair, so that no feature can be read
// from it either. With an empty key the brief's command would carry an empty `F=`, which `make builder-brief` refuses, and the pick's
// name would open with the key's space, so that no `SCHED_OK` line could name it. Such a repair is held under `main`
// with its own id its task, and briefed by `REPAIR=` alone.

use super::{put, world};
use crate::builder_queue::remember::named;
use crate::builder_queue::repairs::open;

// r329's entry as the lane filed it.
const R329: &str = r#"{"utc":"2026-12-07T14:05:26Z","repair":"r329","feature":"","tasks":[],"kind":"integrate","ejected":["5b145f35a14ddbf4bf7ee90d95a6830fdc89565c"],"batch":"lane-267","why":"with","units":["rust/gate/crates/rustc/src/rustc/kept/stood.rs (added or deleted by one side)"],"attempt":"reverted with c95a7d6971 (repair r328) and carried back onto refs/heads/staging 4875283ab0, it stops - it rests on that change's lines"}"#;
// Its `eject` line of the lane's log.
const EJECT: &str = r#"{"utc":"2026-12-07T14:05:26Z","event":"eject","batch":"lane-267","change":"5b145f35a14ddbf4bf7ee90d95a6830fdc89565c","repair":"r329","why":"with","with":"r328"}"#;
// The ejected change's done line: the `main` repair r326's hand-in.
const DONE: &str = r#"{"utc":"2026-12-07T14:02:11Z","event":"done","tree":"/karo/.worktrees/b4","detail":"main r326","commit":"5b145f35a14ddbf4bf7ee90d95a6830fdc89565c","repair_of":"r326","base":"staged"}"#;

#[test]
fn a_feature_less_repair_is_held_under_main_and_briefed_by_repair_alone() {
    let (_dir, common) = world("featureless");
    put(
        &common.join("karo-lane/repairs.jsonl"),
        &format!("{R329}\n"),
    );
    put(&common.join("karo-lane/lane.jsonl"), &format!("{EJECT}\n"));
    put(&common.join("builder-pool.log"), &format!("{DONE}\n"));
    let all = open(&common);
    let r = all.iter().find(|r| r.id == "r329").expect("r329 open");
    assert_eq!(
        (r.key.as_str(), r.tasks.clone()),
        ("main", vec!["r329".to_owned()])
    );
    assert_eq!(r.command(), "make builder-brief REPAIR=r329");
    assert_eq!(r.name(), "main r329 (repair r329)");
    // a `SCHED_OK` line that copies the pick's name passes that pick over
    let work = format!("{} {}", r.key, r.tasks.join(","));
    assert!(named(
        &format!("{} waits on the lane's runner", r.name()),
        &work
    ));
    // its builder's hand-in (`T=r329 F=main`, as the brief takes it) answers it
    let answer = r#"{"utc":"2026-12-07T16:00:00Z","event":"done","detail":"main r329","commit":"abc","repair_of":"r329","base":"staged"}"#;
    put(
        &common.join("builder-pool.log"),
        &format!("{DONE}\n{answer}\n"),
    );
    assert!(open(&common).iter().all(|r| r.id != "r329"));
}
