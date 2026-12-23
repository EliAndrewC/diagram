// 461 T200: THE PICK IS NEVER A COMMAND THE BRIEF'S SIZING REFUSES. On 2026-11-29 461 T162 stood first 14:16Z-16:23Z while its
// brief was refused by the sizing rule, and 22 briefs passed it over on `SCHED_OK`. A READY entry whose own command the brief's
// sizing turns away - a measurement past `MEASURES_MAX` or with no count, JOBS past three - is set aside with the refusal's reason,
// never ranked; an entry the brief takes ranks as before, and a `fix` whose line names a new mechanism stays READY, flagged by
// 451 T412 (its test misreads lines, so it has an escape).

use super::*;

// Asserts BUILDER_BRIEF_FROM_TOOLING.sized_first.
#[test]
fn an_entry_whose_brief_the_sizing_refuses_is_set_aside_with_why_and_never_the_pick() {
    let (_dir, clone) = world("sized", "");
    answered(&clone);
    put(
        &clone.join("specs/462-efficiency-backlog/tasks.md"),
        "- [ ] T533 [perf] time every crate\n- [ ] T301 [perf] a new guard refuses a hand dispatch\n- [ ] T534 [perf] time six\n",
    );
    put(
        &clone.join("specs/462-efficiency-backlog/queue.txt"),
        "T533 measurement measures=8 crates=- files=a\nT301 fix crates=- files=b\nT534 measurement measures=6 crates=- files=c\n",
    );
    let r = ranked(&clone, "");
    let named = names(&r.work);
    assert!(!named.contains(&"462 T533".to_owned()), "{named:?}");
    assert!(named.contains(&"462 T301".to_owned()), "{named:?}");
    // 477 T649: the measurement the brief takes ranks first, the default ranking class measurement ahead of class perf
    assert_eq!(named.first().map(String::as_str), Some("462 T534"));
    let set: Vec<(String, String)> = r
        .oversized
        .iter()
        .map(|u| (u.name.clone(), u.why.clone()))
        .collect();
    assert_eq!(
        set,
        vec![(
            "462 T533".to_owned(),
            "MEASURES=8: a measurement brief measures at most 6 things".to_owned()
        ),]
    );
    assert_eq!(
        r.oversized[0].command,
        "make builder-brief T=T533 F=462 KIND=measurement MEASURES=8 ENTRY=1"
    );
    // so no brief departs from it: T534, ranked after T301 by the queue's own order, is no departure
    assert_eq!(departs(&r, &clone, "462", &["T534".to_owned()]), None);
}

// Asserts BUILDER_BRIEF_FROM_TOOLING.sized_first.
#[test]
fn the_brief_s_sizing_of_its_own_words_is_one_rule() {
    use l7r_lane::builder_brief::{oversize, Oversize};
    assert_eq!(oversize("fix", 1, ""), None);
    assert_eq!(oversize("fix", 3, ""), None);
    assert_eq!(oversize("fix", 0, ""), Some(Oversize::Jobs(0)));
    assert_eq!(oversize("build-half", 4, ""), Some(Oversize::Jobs(4)));
    assert_eq!(oversize("measurement", 1, ""), Some(Oversize::Unmeasured));
    assert_eq!(oversize("measurement", 1, "x"), Some(Oversize::Unmeasured));
    assert_eq!(oversize("measurement", 1, "6"), None);
    // a bundle of measurements is no build: never refused for its jobs (470 T10)
    assert_eq!(oversize("measurement", 2, "2"), None);
    assert_eq!(oversize("measurement", 3, "3"), None);
    assert_eq!(oversize("measurement", 1, "7"), Some(Oversize::Measures(7)));
    // a kind that is not a measurement is never sized by MEASURES
    assert_eq!(oversize("fix", 1, "9"), None);
    assert_eq!(
        Oversize::Jobs(4).said(),
        "JOBS=4: a brief holds at most 3 jobs"
    );
    assert_eq!(Oversize::Jobs(0).said(), "JOBS is a count from 1 to 3");
    assert_eq!(
        Oversize::Unmeasured.said(),
        "a measurement names MEASURES=<the things measured>"
    );
}

// 499 T17: an unlisted task's own brief is sized as an entry's is. On 2026-12-20 from 15:36Z the run list's 494 T98, its line read as
// seven things measured, was refused about once a minute and each task below it as a departure from that pick.
// Asserts BUILDER_BRIEF_FROM_TOOLING.sized_first.
#[test]
fn an_unlisted_task_whose_brief_the_sizing_refuses_is_set_aside_and_the_next_is_the_pick() {
    let (_dir, clone) = world("sized-unlisted", "");
    answered(&clone);
    let asks = "which, what, how, whether";
    put(
        &clone.join("specs/462-efficiency-backlog/tasks.md"),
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
