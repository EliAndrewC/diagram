//! 461 T220: performance work ranks by its expected benefit (the GM 2026-11-30: "you are appropriately prioritizing these efficiency /
//! performance tasks according to how important they are, i.e. how much benefit they are expected to grant?") - a `[benefit: <n>
//! min/day, <source>]` or `[benefit: <n> turns/day, <source>]` field on the task's line, the larger first, an unestimated task after
//! every estimated one, then the order the ranking had before.

use super::*;

/// The 2026-11-29/30 case in small: a cheap pass filed first, a lane stall's fix filed later; the stall's fix is the pick.
#[test]
fn performance_work_ranks_by_its_benefit_and_an_unestimated_task_after_every_estimated_one() {
    let (_dir, clone) = world("benefit", "");
    put(
        &clone.join("specs/462-efficiency-backlog/tasks.md"),
        "- [ ] T533 disk\n- [ ] T550 [perf] faster, no estimate\n- [ ] T551 [perf] [benefit: 0.5 min/day, GUESS] a claims-walk pass\n- [ ] T552 [perf] [benefit: 30 turns/day, docs/records/measurements/x.md] the session's turns\n- [ ] T553 [perf] [benefit: 45 min/day, docs/records/measurements/y.md] a lane stall\n- [ ] T554 [perf] [benefit: <n> min/day, <source>] a title that only quotes the form\n",
    );
    let r = ranked(&clone, "");
    let perf: Vec<String> = r
        .work
        .iter()
        .filter(|w| w.class == Some(Class::Perf))
        .map(|w| w.work.name())
        .collect();
    // T551's 0.5 min/day is under the bugfix line (461 T248, `PERF_OVER_BUGFIX_MIN`): it ranks after the bugfix class, so after
    // the unestimated tasks still in the class; above the line the order is T220's
    assert_eq!(
        perf,
        ["462 T553", "462 T552", "462 T550", "462 T554", "462 T551"]
    );
}

/// The field read: both units, a turn at `MINUTES_PER_TURN`; each malformed form, and `unknown`, is no estimate.
#[test]
fn the_field_is_read_in_both_units_and_anything_else_is_unestimated() {
    use super::super::benefit::{of, tagged, value, MINUTES_PER_TURN, UNKNOWN};
    let b = of("[perf] [benefit: 45 min/day, docs/records/measurements/y.md] a stall").unwrap();
    assert_eq!(
        (b.n, b.turns, b.source.as_str(), b.said()),
        (
            45.0,
            false,
            "docs/records/measurements/y.md",
            "45 min/day".to_owned()
        )
    );
    assert_eq!(b.milli(), 45_000);
    let t = of("[perf] [benefit: 4 turns/day, GUESS] turns").unwrap();
    assert_eq!(
        (t.minutes(), t.said()),
        (4.0 * MINUTES_PER_TURN, "4 turns/day".to_owned())
    );
    for title in [
        "[perf] none",
        "[benefit: 3 min/day] no source",
        "[benefit: 3 min/day, ] empty",
        "[benefit: lots, GUESS]",
        "[benefit: x min/day, GUESS]",
        "[benefit: -1 min/day, GUESS]",
        "[benefit: 3 hours/day, GUESS]",
        "[benefit: 3 min/day, GUESS",
        &format!("[benefit: {UNKNOWN}]"),
    ] {
        assert!(of(title).is_none(), "{title}");
    }
    for (inside, why) in [
        ("lots, GUESS", "no unit"),
        ("3 min/day", "no `, <source>`"),
        ("3 min/day,  ", "source is empty"),
        ("x min/day, G", "no number"),
        ("3 hours/day, G", "neither min/day"),
    ] {
        assert!(value(inside).unwrap_err().contains(why), "{inside}");
    }
    // written after the leading tags, or first; a title with a field kept as it is
    assert_eq!(
        tagged("[perf] [bugfix] a cut", "2 min/day, GUESS"),
        "[perf] [bugfix] [benefit: 2 min/day, GUESS] a cut"
    );
    assert_eq!(
        tagged("a cut [perf]", "2 min/day, GUESS"),
        "[benefit: 2 min/day, GUESS] a cut [perf]"
    );
    assert_eq!(
        tagged("[perf]", "2 min/day, GUESS"),
        "[perf] [benefit: 2 min/day, GUESS]"
    );
    assert_eq!(
        tagged("[perf]x a cut", "2 min/day, GUESS"),
        "[benefit: 2 min/day, GUESS] [perf]x a cut"
    );
    assert_eq!(
        tagged(
            "[perf] [benefit: 1 min/day, GUESS] a cut",
            "2 min/day, GUESS"
        ),
        "[perf] [benefit: 1 min/day, GUESS] a cut"
    );
}

/// In the pure ranking: the larger benefit first within the perf class, said in its why; a benefit outside the class ranks nothing;
/// a brief for the lesser estimate while the greater stands departs from the policy.
#[test]
fn the_rank_says_the_benefit_and_a_lesser_estimate_departs() {
    let with = |task: &str, b: Option<u64>, perf: bool| Work {
        benefit: b.map(|m| (m, format!("{} min/day", m / 1000))),
        ..work("462", task, Source::Entry(1), perf, false)
    };
    let r = rank(
        &Policy::default(),
        vec![
            with("T1", Some(5_000), true),
            with("T2", None, true),
            with("T3", Some(30_000), true),
            with("T4", Some(90_000), false),
        ],
        &[],
        "",
    );
    assert_eq!(names(&r), ["462 T3", "462 T1", "462 T2", "462 T4"]);
    assert_eq!(
        r[0].why,
        "class perf, benefit 30 min/day first, then feature 462 (share)"
    );
    assert_eq!(
        r[0].short,
        "class perf, benefit 30 min/day first, then share"
    );
    assert_eq!(r[3].why, "feature 462 (share)");
    // the departure test, from the clone's boxes
    let (_dir, clone) = world("benefit-departs", "");
    answered(&clone);
    put(
        &clone.join("specs/462-efficiency-backlog/tasks.md"),
        "- [ ] T560 [perf] [benefit: 1 min/day, GUESS] a pass\n- [ ] T561 [perf] [benefit: 40 min/day, GUESS] a stall\n- [ ] T562 [perf] unestimated\n",
    );
    let ranking = ranked(&clone, "");
    assert_eq!(ranking.work[0].work.name(), "462 T561");
    let asked = |t: &str| {
        departs(&ranking, &clone, "462", &[t.to_owned()])
            .map(|(p, me)| (p.work.name(), me.work.name()))
    };
    assert_eq!(asked("T561"), None);
    assert_eq!(
        asked("T560"),
        Some(("462 T561".to_owned(), "462 T560".to_owned()))
    );
    assert_eq!(
        asked("T562"),
        Some(("462 T561".to_owned(), "462 T562".to_owned()))
    );
}

/// 464 T155: a work's benefit is its titles' largest, with its words; none where no title carries one.
#[test]
fn a_work_s_benefit_is_the_largest_of_its_titles() {
    let (small, large) = (
        "[benefit: 0.5 min/day, GUESS] a pass",
        "[benefit: 45 min/day, GUESS] a stall",
    );
    let got = super::super::benefit_of(&mut ["no estimate", small, large].into_iter());
    let want = super::super::benefit::of(large).unwrap();
    assert_eq!(got, Some((want.milli(), want.said())));
    assert_eq!(
        super::super::benefit_of(&mut std::iter::once("no estimate")),
        None
    );
}
