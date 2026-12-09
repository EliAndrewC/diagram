//! `make builder-next`'s lines past the pick: the lane's runners' builders said outside the count (468 T219), and (477 T240) the
//! `SCHED_OK` set-asides kept over an hour, whatever its pick, so one outliving its reason is seen before its bound (477 T193, T197
//! and T206 sat passed over ~12 hours, unnamed while other picks were named).

use l7r_gate_core::ci::fixtures::put;

use super::{common_of, queued, run, words};
use crate::builder_tree;

/// RED FIRST (477 T240): a pass kept two hours is listed with its age, its line and the command that ends it; one kept a minute is not.
#[test]
fn builder_next_lists_the_set_asides_kept_over_an_hour() {
    let (_dir, root, _e, _tree) = queued("queue-next-stale");
    let common = common_of(&root);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds"
    )]
    let now = l7r_shared::checks::now() as u64;
    let two = l7r_shared::handover::utc(now - 7200);
    let fresh = l7r_shared::handover::utc(now - 60);
    l7r_shared::sched_pass::record(
        &common,
        &[("9001 T05".to_owned(), "s".to_owned())],
        "T05 waits on b9",
        &two,
    )
    .unwrap();
    l7r_shared::sched_pass::record(
        &common,
        &[("9001 T06".to_owned(), "s".to_owned())],
        "T06 waits",
        &fresh,
    )
    .unwrap();
    let said = run("builder-next", &words(&["9001"]), &root, "", 1).stdout;
    let want = format!("builder-next: set aside by a SCHED_OK over an hour, 9001 T05 since {two} (2 h) - T05 waits on b9; make pool-hold CLEAR=1 TASKS=\"9001 T05\" ends it, or it lapses at its bound\n");
    assert!(said.contains(&want), "{said}");
    assert!(!said.contains("9001 T06"), "{said}");
}

#[test]
fn the_lane_s_runners_builders_are_said_outside_the_count() {
    // 468 T219: a tree the runner's fix-up builder holds is no place of the count's, said apart
    let (_dir, root, e, _tree) = queued("queue-next-runner");
    l7r_shared::tiers::set(
        &root,
        l7r_shared::tiers::LANE_DISPATCH,
        "runner",
        l7r_shared::tiers::By {
            why: "468 T219's test",
            who: "test",
            utc: "2026-12-05T12:00:00Z",
        },
    )
    .unwrap();
    put(&common_of(&root), "l7r-lane/repairs.jsonl", "{\"utc\": \"2026-12-05T12:00:00Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T07\"], \"kind\": \"fix\", \"ejected\": [\"0123456789abcdef0123456789abcdef01234561\"], \"batch\": \"lane-1\", \"why\": \"red\", \"units\": [], \"attempt\": \"/a.log\"}\n");
    put(&common_of(&root), "l7r-lane/lane.jsonl", "{\"utc\": \"2026-12-05T12:00:00Z\", \"event\": \"eject\", \"batch\": \"lane-1\", \"change\": \"0123456789abcdef0123456789abcdef01234561\", \"repair\": \"r1\", \"why\": \"red\"}\n{\"utc\": \"2026-12-05T12:00:01Z\", \"event\": \"owed\", \"batch\": \"lane-1\", \"repair\": \"r1\", \"line\": \"lane: ...\", \"moved\": true}\n");
    let took = builder_tree::run(&words(&["take", "T07", "9001"]), &root, &e);
    assert_eq!(took.code, 0, "{}", took.stderr);
    let said = run("builder-next", &words(&["9001"]), &root, "", 1).stdout;
    assert!(said.contains("builder-next: 1 of 1 builders in flight (L7R_BUILDERS) (+1 the lane's runners started, outside the count), 0 pool tree(s) free\nbuilder-next: at the count - 1 builders' tree(s) held, the count 1"), "{said}");
}
