// 499 T66 (r673, 2026-12-20): a red ejection JOINED to an open repair (468 T200) whose change is a lane repair's hand-in (`main
// r674`, the done line's feature `main`, its key empty) named that change's task `:r674`, a feature-less member `make
// builder-brief` refused; `REPAIR=r673` takes no other spelling, so the run list's head was never briefed. Such a change gives the
// entry its own repair entry's tasks - none where it names none - and never `:r<n>`.

use super::{ids, put, world};
use crate::builder_queue::repairs::open;

// r673 as the lane filed it, the `develop` repair r674 whose hand-in a later snapshot ejected and joined to it, and r675, a lane
// repair naming tasks of two features.
const ENTRIES: &str = concat!(
    r#"{"utc":"2026-12-20T23:39:55Z","repair":"r673","feature":"497-lane-builder-followups-6","tasks":["T26"],"kind":"fix","ejected":["c1"],"batch":"check-3429","why":"red","units":["rust-changed"],"attempt":"/a.log"}"#,
    "\n",
    r#"{"utc":"2026-12-20T23:59:43Z","repair":"r674","feature":"489-lane-builder-followups-2","tasks":[],"kind":"integrate","ejected":[],"batch":"whole-lane-628","why":"develop","units":[],"attempt":"/b.log"}"#,
    "\n",
    r#"{"utc":"2026-12-21T00:00:00Z","repair":"r675","feature":"497-lane-builder-followups-6","tasks":["T7","490:T9"],"kind":"integrate","ejected":[],"batch":"whole-lane-629","why":"develop","units":[],"attempt":"/c.log"}"#,
    "\n",
);

// r673's eject lines: its own change, then the joined ones (a `main` repair's hand-in among them, and one no entry is).
const LANE: &str = concat!(
    r#"{"utc":"2026-12-20T23:39:55Z","event":"eject","batch":"check-3429","change":"c1","repair":"r673","why":"red"}"#,
    "\n",
    r#"{"utc":"2026-12-20T23:50:00Z","event":"eject","batch":"check-3430","change":"c2","repair":"r673","why":"red"}"#,
    "\n",
    r#"{"utc":"2026-12-21T00:27:55Z","event":"eject","batch":"check-3432","change":"c3","repair":"r673","why":"red"}"#,
    "\n",
    r#"{"utc":"2026-12-21T00:28:00Z","event":"eject","batch":"check-3433","change":"c4","repair":"r673","why":"red"}"#,
    "\n",
    r#"{"utc":"2026-12-21T00:29:00Z","event":"eject","batch":"check-3434","change":"c5","repair":"r673","why":"red"}"#,
    "\n",
    r#"{"utc":"2026-12-21T00:30:00Z","event":"eject","batch":"check-3435","change":"c6","repair":"r673","why":"red"}"#,
    "\n",
);

// The ejected changes' hand-ins, as the pool logged them.
const DONES: &str = concat!(
    r#"{"utc":"2026-12-20T23:00:00Z","event":"done","detail":"497 T26","commit":"c1","handed_in":true}"#,
    "\n",
    r#"{"utc":"2026-12-20T23:10:00Z","event":"done","detail":"490 T49","commit":"c2","handed_in":true}"#,
    "\n",
    r#"{"utc":"2026-12-21T00:12:49Z","event":"done","tree":"/diagram/.worktrees/b6","detail":"main r674","commit":"c3","repair_of":"r674","base":"staged"}"#,
    "\n",
    r#"{"utc":"2026-12-21T00:13:00Z","event":"done","detail":"499 T55","commit":"c4","handed_in":true}"#,
    "\n",
    r#"{"utc":"2026-12-21T00:14:00Z","event":"done","detail":"main r675","commit":"c5","repair_of":"r675","base":"staged"}"#,
    "\n",
    r#"{"utc":"2026-12-21T00:15:00Z","event":"done","detail":"main r999","commit":"c6","repair_of":"r999","base":"staged"}"#,
    "\n",
);

#[test]
fn a_joined_lane_repair_s_hand_in_gives_its_own_entry_s_tasks_never_a_feature_less_member() {
    let (_dir, common) = world("joined-lane");
    put(&common.join("l7r-lane/repairs.jsonl"), ENTRIES);
    put(&common.join("l7r-lane/lane.jsonl"), LANE);
    put(&common.join("builder-pool.log"), DONES);
    let all = open(&common);
    let r = all.iter().find(|r| r.id == "r673").expect("r673 open");
    // r674 names no task: it gives none; r675 gives its bare T7 and its other feature's 490:T9; r999, no entry, gives none
    assert_eq!(r.tasks, ["T26", "490:T49", "499:T55", "T7", "490:T9"]);
    assert_eq!(r.key, "497");
    assert!(r.tasks.iter().all(|t| !t.starts_with(':')));
    // its builder's one hand-in of every member answers it whole
    let answer = r#"{"utc":"2026-12-21T01:00:00Z","event":"done","detail":"497 T26,490:T49,499:T55,T7,490:T9","commit":"f1","repair_of":"r673","handed_in":true}"#;
    put(
        &common.join("builder-pool.log"),
        &format!("{DONES}{answer}\n"),
    );
    assert!(!ids(&open(&common)).contains(&"r673"));
}
