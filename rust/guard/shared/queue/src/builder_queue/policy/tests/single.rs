// The handout names ONE task (494 T43): the standing bundle of small related tasks (461 T225) is retired, 489 T93's replay having
// it cost more tokens than it saved.

use super::*;

#[test]
fn small_tasks_of_one_crate_are_offered_one_at_a_time() {
    let (_dir, clone) = world("single", "");
    answered(&clone);
    put(
        &clone.join("specs/461-landing-lane/tasks.md"),
        "- [ ] T1 [perf] [benefit: 9 min/day, GUESS] a cut in rust/guard/shared/queue/src/builder_queue/policy.rs\n\
         - [ ] T2 [perf] [benefit: 8 min/day, GUESS] a constant of rust/guard/shared/base/src/builder_pool.rs\n",
    );
    let r = ranked(&clone, "");
    let all: Vec<&Ranked> = r.work.iter().collect();
    let (above, pick) = handout(&all);
    assert_eq!(
        pick.unwrap().work.command,
        "make builder-brief T=T1 F=461 KIND=fix"
    );
    // the second is named in the rest, a brief of its own
    assert_eq!(
        above[0].work.command,
        "make builder-brief T=T2 F=461 KIND=fix"
    );
}
