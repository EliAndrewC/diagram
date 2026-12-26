// THE PICK IS NEVER A COMMAND THE BRIEF'S SIZING REFUSES: such a pick would stand first with every other brief a departure from it.
// A task whose own command the brief's sizing turns away - a measurement past `MEASURES_MAX` or with no count, JOBS past
// three - is set aside with the refusal's reason, never ranked. A `fix` whose line names a new mechanism is offered all the
// same, since that test misreads some lines.

use super::*;

// Asserts BUILDER_BRIEF_FROM_TOOLING.sized_first.
#[test]
fn the_brief_s_sizing_of_its_own_words_is_one_rule() {
    use l7r_lane_facts::{builder_brief::oversize, builder_brief::Oversize};
    assert_eq!(oversize("fix", 1, "", 3), None);
    assert_eq!(oversize("fix", 3, "", 3), None);
    assert_eq!(oversize("fix", 0, "", 3), Some(Oversize::Jobs(0, 3)));
    assert_eq!(oversize("build-half", 4, "", 3), Some(Oversize::Jobs(4, 3)));
    assert_eq!(
        oversize("measurement", 1, "", 3),
        Some(Oversize::Unmeasured)
    );
    assert_eq!(
        oversize("measurement", 1, "x", 3),
        Some(Oversize::Unmeasured)
    );
    assert_eq!(oversize("measurement", 1, "6", 3), None);
    // a bundle of measurements is no build: never refused for its jobs
    assert_eq!(oversize("measurement", 2, "2", 3), None);
    assert_eq!(oversize("measurement", 3, "3", 3), None);
    assert_eq!(
        oversize("measurement", 1, "7", 3),
        Some(Oversize::Measures(7))
    );
    // a kind that is not a measurement is never sized by MEASURES
    assert_eq!(oversize("fix", 1, "9", 3), None);
    assert_eq!(
        Oversize::Jobs(4, 3).said(),
        "JOBS=4: a brief holds at most 3 jobs"
    );
    assert_eq!(Oversize::Jobs(0, 3).said(), "JOBS is a count from 1 to 3");
    // the setting `brief-jobs` at 4: four jobs are taken, five refused in its figure
    assert_eq!(oversize("fix", 4, "", 4), None);
    let five = oversize("fix", 5, "", 4).map(Oversize::said);
    assert_eq!(
        five.as_deref(),
        Some("JOBS=5: a brief holds at most 4 jobs")
    );
    assert_eq!(
        Oversize::Unmeasured.said(),
        "a measurement names MEASURES=<the things measured>"
    );
}

// An unlisted task's own brief is sized as an entry's is: here a line read as seven things measured.
// Asserts BUILDER_BRIEF_FROM_TOOLING.sized_first.
// Asserts POOL_TREES_KEPT_BUSY.oversized_set_aside.
#[test]
fn an_unlisted_task_whose_brief_the_sizing_refuses_is_set_aside_and_the_next_is_the_pick() {
    let (_dir, clone) = world("sized-unlisted", "");
    answered(&clone);
    let asks = "which, what, how, whether";
    put(
        &clone.join("specs/open/features/462-efficiency-backlog/tasks.md"),
        &format!("- [ ] T98 [measure] {asks}, which, what, how\n- [ ] T99 the next\n- [ ] T100 [measure] {asks}\n- [ ] T101 [tick] the owed ticks\n"),
    );
    let list = ["T98", "T99", "T100", "T101"].map(|t| (format!("462 {t}"), None));
    let set = ("the run", "2026-12-20T15:36:00Z");
    l7r_lane::pool_hold::run::set(&clone.join(".git"), &list, set, (false, 2, 10)).unwrap();
    let r = ranked(&clone, "");
    assert_eq!(names(&r.work), ["462 T99", "462 T100", "462 T101"]);
    assert_eq!(departs(&r, &clone, "462", &["T99".to_owned()]), None);
    let why = "MEASURES=7: a measurement brief measures at most 6 things";
    let aside = Unsized {
        name: "462 T98".to_owned(),
        command: "make builder-brief T=T98 F=462 KIND=measurement MEASURES=7".to_owned(),
        why: why.to_owned(),
    };
    assert_eq!(r.oversized, [aside]);
    // and it is named above the pick with its reason
    let over = super::super::run::passed_over(&r, Some(&r.work[0].work));
    let said: Vec<String> = over.into_iter().map(|(_, p)| p.why).collect();
    let want = format!("its own brief is refused by the sizing rule: {why}");
    assert_eq!(said, [want]);
}
