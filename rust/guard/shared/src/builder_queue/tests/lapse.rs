// 477 T240: a `SCHED_OK`'s pass lapses after its bound (`crate::sched_pass::LAPSE_SECS`) though its pick reads the same, and the
// lapsed pass is dropped from the record at the ranking; a fresh one stands.
// GUARD_EDIT_OK: feature 477 T240 - a test of a SCHED_OK's pass lapsing after its bound at the ranking

use super::{policy, put, world, POOL};

// RED FIRST (477 T240; 477 T193, T197 and T206 set aside at 15:07Z, 16:03Z and 18:12Z on 2026-12-08 sat passed over until the
// session cleared them by hand ~03:30Z): a pass kept past its bound at the pick's own state passes it over no more.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_pass_older_than_its_bound_lapses_at_the_ranking_and_a_fresh_one_stands() {
    let (_dir, clone) = world("sched-lapse", "T3 fix files=a\nT6 fix files=b\n", POOL);
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 open\n- [ ] T6 open\n",
    );
    let common = clone.join(".git");
    let r = policy::ranked(&clone, "");
    let state = |name: &str| {
        r.work
            .iter()
            .find(|w| w.work.name() == name)
            .map(|w| w.work.command.clone())
            .unwrap()
    };
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds"
    )]
    let now = crate::checks::now() as u64;
    let old = crate::handover::utc(now - crate::sched_pass::LAPSE_SECS - 60);
    let fresh = crate::handover::utc(now - 60);
    crate::sched_pass::record(
        &common,
        &[("451 T3".to_owned(), state("451 T3"))],
        "T3 waits",
        &old,
    )
    .unwrap();
    crate::sched_pass::record(
        &common,
        &[("451 T6".to_owned(), state("451 T6"))],
        "T6 waits",
        &fresh,
    )
    .unwrap();
    let r = policy::ranked(&clone, "");
    let passed: Vec<&str> = r.passed.iter().map(|p| p.name.as_str()).collect();
    assert!(!passed.contains(&"451 T3"), "{passed:?}");
    assert!(passed.contains(&"451 T6"), "{passed:?}");
    let kept: Vec<String> = crate::sched_pass::read(&common)
        .into_iter()
        .map(|p| p.name)
        .collect();
    assert_eq!(kept, ["451 T6"]);
}
