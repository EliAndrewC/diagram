// 477 T539: A TASK THAT IS A TICK OF OTHER TASKS IS THE SESSION'S. On 2026-12-14 the run list handed 486 T13 ("the owed ticks of
// hand-ins made before T05 ... ticked by make tick") to a builder, which a pool tree may not make since 486 T03 (`make tick` is
// refused there): its builder ticked them inside its hand-in by `ALSO=` instead. A tick-only task - a `[tick]` tag, an opening
// verb `tick`, or `owed ticks` in its line ([`l7r_lane::builder_brief::tick_only`]) - is offered with the session's `make tick`, never
// a `make builder-brief`, so the lane's runner (which takes a `make builder-brief` alone) leaves it to the session's offer.

use super::*;

const FAITHFUL: &str =
    "**Status**: Open\n\n## Review history\n\n- 2026-12-14, round 1: FAITHFUL.\n";

// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_tick_only_task_is_offered_with_the_session_s_make_tick_never_a_brief() {
    let (_dir, clone) = world("tick-only", "");
    answered(&clone);
    put(&clone.join("specs/9201-ticks/spec.md"), FAITHFUL);
    put(
        &clone.join("specs/9201-ticks/tasks.md"),
        "- [ ] T1 [kind: local/tooling] (waits: none) the owed ticks of hand-ins made before T05, ticked by make tick\n\
         - [ ] T2 [tick] 477 T421, its work on origin/main\n\
         - [ ] T3 tick 9201 T9 once its rest closes\n\
         - [ ] T4 plain work that names make tick in passing\n",
    );
    let r = ranked(&clone, "");
    let command = |name: &str| {
        r.work
            .iter()
            .find(|w| w.work.name() == name)
            .map(|w| w.work.command.clone())
            .unwrap_or_default()
    };
    for id in ["T1", "T2", "T3"] {
        assert_eq!(
            command(&format!("9201 {id}")),
            format!(
                "make tick F=9201 T={id} NOTE=\"{}\"",
                super::super::TICK_NOTE
            ),
            "{id}"
        );
    }
    assert_eq!(
        command("9201 T4"),
        "make builder-brief T=T4 F=9201 KIND=fix"
    );
}

// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_queue_entry_of_tick_only_tasks_is_offered_with_the_session_s_make_tick() {
    let (_dir, clone) = world("tick-entry", "");
    answered(&clone);
    put(
        &clone.join("specs/462-efficiency-backlog/tasks.md"),
        "- [ ] T13 [perf] the owed ticks of the hand-ins before T05\n- [ ] T14 [perf] time six\n",
    );
    put(
        &clone.join("specs/462-efficiency-backlog/queue.txt"),
        "T13 fix crates=- files=a\nT14 fix crates=- files=b\n",
    );
    let r = ranked(&clone, "");
    let command = |name: &str| {
        r.work
            .iter()
            .find(|w| w.work.name() == name)
            .map(|w| w.work.command.clone())
            .unwrap_or_default()
    };
    assert_eq!(
        command("462 T13"),
        format!("make tick F=462 T=T13 NOTE=\"{}\"", super::super::TICK_NOTE)
    );
    assert!(
        command("462 T14").starts_with("make builder-brief "),
        "{}",
        command("462 T14")
    );
}

// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn the_tick_only_reading_of_a_line() {
    use l7r_lane::builder_brief::tick_only;
    assert!(tick_only("- [ ] T1 [tick] 477 T421"));
    assert!(tick_only("- [ ] T1 [TICK] 477 T421"));
    assert!(tick_only(
        "- [ ] T1 [kind: local] (waits: T2) Tick 477 T421 once T459 closes"
    ));
    assert!(tick_only(
        "- [ ] T13 [kind: local/tooling] the owed ticks of hand-ins"
    ));
    assert!(!tick_only(
        "- [ ] T1 make tick takes a task whose work is on main"
    ));
    assert!(!tick_only("- [ ] T1 ticket the ticks"));
    assert!(!tick_only("- [ ] T1 [kind: local"));
    assert!(!tick_only("T1"));
}

// The idle offer's kind of an unlisted pick: its `make tick` names no `KIND=`, so it is said `tick`, not the command's `make`.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn an_unlisted_pick_s_kind_is_read_off_its_command() {
    use crate::builder_queue::idle::kind_of;
    assert_eq!(kind_of("make builder-brief T=T3 F=9201 KIND=fix"), "fix");
    assert_eq!(
        kind_of("make builder-brief T=T6 F=451 KIND=measurement MEASURES=1"),
        "measurement"
    );
    assert_eq!(kind_of("make tick F=9201 T=T1 NOTE=\"x\""), "tick");
    assert_eq!(kind_of("make builder-brief T=T3 F=9201 KIND="), "");
}
