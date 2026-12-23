// A `SCHED_OK`'s pass lapses after its bound (`crate::sched_pass::LAPSE_SECS`) though its pick reads the same, and the
// lapsed pass is dropped from the record at the ranking; a fresh one stands.

use super::{policy, put, world, POOL};

// Without the bound a pass whose reason has ended would keep its pick passed over until someone cleared it by hand.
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
    let now = l7r_base::iso::now() as u64;
    let old = l7r_base::iso::utc(now - crate::sched_pass::LAPSE_SECS - 60);
    let fresh = l7r_base::iso::utc(now - 60);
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
