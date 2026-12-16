// RED FIRST (470 T157): at 2026-12-06 ~01:35Z the pool-idle Stop held the coordinator's Stops naming 468 T247, T245 and T243 while
// `make builder-tree` refused every handout with "the lane's owed repair main r266 holds no tree yet ... memory in use 3.91 of 10.00
// GiB" - the yield to a repair the lane's runner owes (470 T28), which the Stop did not read, since the policy passes that repair
// over as the runner's. The Stop now asks the handout's own decision (`shared::handout`), so the yield passes it, quoted.
// GUARD_EDIT_OK: feature 470 T157 - the pool-idle Stop asks the handout's own refusal: its yield tests

use std::path::Path;

use super::full::memory;
use super::{put, stop, world};
use crate::guards::pool_idle_hooks::{judge, refusal, Said};
use crate::shared::tiers::{self, By, LANE_DISPATCH};

// The lane's repair r266 of 451 T9 ejected from lane-1 and open, holding no tree; `runner` its `owed` line written moved at
// `lane-dispatch` `runner` (the runner owns it, so the policy passes it over), else the session's to brief.
pub(super) fn owe(clone: &Path, runner: bool) {
    let lane = clone.join(".git/l7r-lane");
    put(
        &lane.join("repairs.jsonl"),
        "{\"utc\": \"2026-12-06T01:20:00Z\", \"repair\": \"r266\", \"feature\": \"451-x\", \"tasks\": [\"T9\"], \"kind\": \"fix\", \"ejected\": [\"0123456789abcdef0123456789abcdef01234566\"], \"batch\": \"lane-1\", \"why\": \"red\", \"units\": [\"rust/gate lint\"], \"attempt\": \"/c/.git/l7r-lane/attempts/lane-1-1.log\"}\n",
    );
    let mut log = "{\"utc\": \"2026-12-06T01:20:00Z\", \"event\": \"eject\", \"batch\": \"lane-1\", \"change\": \"0123456789abcdef0123456789abcdef01234566\", \"repair\": \"r266\", \"why\": \"red\"}\n".to_owned();
    if runner {
        let by = By {
            why: "470 T157's test",
            who: "test",
            utc: "2026-12-06T01:20:00Z",
        };
        tiers::set(clone, LANE_DISPATCH, "runner", by).unwrap();
        log.push_str("{\"utc\": \"2026-12-06T01:20:01Z\", \"event\": \"owed\", \"batch\": \"lane-1\", \"repair\": \"r266\", \"line\": \"lane: ...\", \"moved\": true}\n");
    }
    put(&lane.join("lane.jsonl"), &log);
}

// RED FIRST, the yield: within a compile's 2.54 GiB of the line (5.19 GiB, both runners reserved whole) an ordinary handout yields
// to the runner's owed repair, so every pick the Stop could name is refused - the old code held it over 451 T3 (1 of 1).
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn an_owed_repair_holding_no_tree_refuses_every_ordinary_pick_and_the_stop_passes_quoting_it() {
    let (_dir, clone) = world("yield", "T3 fix crates=rust/guard files=-\n");
    memory(&clone, 3.91);
    // no repair owed: the pick is held as ever
    assert!(matches!(
        judge(&stop("done"), Some(&clone), 3),
        Said::Held(_)
    ));
    owe(&clone, true);
    let said = judge(&stop("done"), Some(&clone), 3);
    assert_eq!(refusal(&said), None, "{said:?}");
    assert!(
        matches!(&said, Said::Refused(why) if why.contains("the lane's owed repair 451 T9 (repair r266) holds no tree yet") && why.contains("3.91 of 10.00 GiB")),
        "{said:?}"
    );
    // more than a compile under the line: no yield, the pick held
    memory(&clone, 2.5);
    assert!(matches!(
        judge(&stop("done"), Some(&clone), 3),
        Said::Held(_)
    ));
}

// The repair's own handout never yields to itself: where the session briefs it, the policy ranks it the pick, and the Stop holds it.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn the_owed_repair_ranked_the_pick_is_held_within_a_compile_of_the_line() {
    let (_dir, clone) = world("yield-own", "T3 fix crates=rust/guard files=-\n");
    memory(&clone, 3.91);
    owe(&clone, false);
    let said = judge(&stop("done"), Some(&clone), 3);
    assert!(
        matches!(&said, Said::Held(i) if i.tasks.contains("repair r266")),
        "{said:?}"
    );
}
