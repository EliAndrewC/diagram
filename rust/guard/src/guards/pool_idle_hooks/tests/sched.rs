//! RED FIRST (470 T151): a `SCHED_OK` passes ONE Stop, never a standing hold. At 2026-12-05T23:33:41Z the pool-idle Stop wrote
//! 468 T228 and 470 T136 into `pool-hold.json` with the `SCHED_OK` line's text as the reason (468 T163's remembered `SCHED_OK`),
//! and the scheduling policy passed them over as "held for the GM's go" until the session lifted them by hand at ~00:30Z. A hold is
//! only `make pool-hold`'s; the line passes over the picks it names at the Stop that carries it, and the next Stop names them again.
// GUARD_EDIT_OK: feature 470 T151 - a SCHED_OK writes no hold: its tests (468 T163's remembered SCHED_OK retired)

use super::{put, stop, world};
use crate::guards::pool_idle_hooks::{judge, Said};

#[test]
fn a_sched_ok_naming_two_picks_leaves_the_pool_hold_unchanged() {
    let (_dir, clone) = world(
        "sched-once",
        "T3 fix crates=rust/guard files=-\nT4 fix crates=rust/gate files=-\nT6 fix crates=rust/guard/x files=-\n",
    );
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 open\n- [ ] T4 open\n- [ ] T6 open\n",
    );
    let file = clone.join(".git/pool-hold.json");
    let at = |message: &str| judge(&stop(message), Some(&clone), 3);
    // no hold stands: the line writes none
    assert!(
        matches!(&at("SCHED_OK: 451 T3 and 451 T4 wait on the GM's word"), Said::Held(i) if i.tasks == "451 T6")
    );
    assert!(!file.exists());
    // a hold of make pool-hold's stands: the line leaves its file as it was, byte for byte
    let held =
        "{\"tasks\": [{\"name\": \"451 T6\", \"reason\": \"the GM's go\", \"utc\": \"u\"}]}\n";
    put(&file, held);
    assert_eq!(
        at("SCHED_OK: 451 T3 and 451 T4 wait on the GM's word"),
        Said::Quiet
    );
    assert_eq!(std::fs::read_to_string(&file).unwrap(), held);
    // the next Stop with no line names the first pick again: the line passed its own Stop only
    assert!(matches!(&at("done"), Said::Held(i) if i.tasks == "451 T3"));
}
