// 491 T01 (plan D12; the GM 2026-12-16: "making our tests faster is going to yield such enormous speed up on all of our ability to
// iterate on everything, that that should be our primary focus at the moment"): the feature form `<key> first` - every task of the
// feature ranks after the showstoppers (an owed lane repair, [detection], [blocking]) and ahead of class perf, class bugfix and
// every other feature's form, its own tasks in class perf's order (benefit, the larger first, an unestimated one last), whatever
// PERF_OVER_BUGFIX_MIN says. Before it no record line could: `491 all` ranked after every other feature's [perf] and [bugfix] task.
// The measurement class (477 T649) is not yet ranked, so the form stands right after [blocking] (SC-006's "until then").

use super::*;

fn with(key: &str, task: &str, b: Option<u64>, perf: bool, bugfix: bool) -> Work {
    Work {
        benefit: b.map(|m| (m, format!("{m} milli-min/day"))),
        ..work(key, task, Source::Unlisted(1), perf, bugfix)
    }
}

fn record() -> Policy {
    parse(&format!(
        "class perf{WORDS}\nclass bugfix{WORDS}\n491 first{WORDS}\n461 all{WORDS}\n"
    ))
    .unwrap()
}

// The task line's case: 491's task of 1 min/day (under the 5 min/day line) ranks above another feature's 50 min/day [perf] task
// and its [bugfix] task, an `all` feature's task and 491's own plain task too, and below a [blocking] task, a [detection] task and
// an owed repair; within 491, its larger benefit first and its unestimated task last.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn a_first_feature_s_small_task_ranks_above_larger_perf_and_bugfix_below_the_showstoppers() {
    let w = vec![
        with("477", "T600", Some(50_000), true, false),
        with("477", "T601", None, false, true),
        with("461", "T2", None, false, false),
        with("491", "T09", None, false, false),
        with("491", "T05", Some(1_000), true, false),
        with("491", "T06", Some(3_000), true, false),
        Work {
            blocking: true,
            ..with("464", "T113", None, false, true)
        },
        Work {
            detection: true,
            ..with("477", "T613", None, false, false)
        },
        work("462", "T1", Source::Repair("r1".to_owned()), false, false),
    ];
    let r = rank(&record(), w, &[], "477");
    assert_eq!(
        names(&r),
        [
            "462 T1", "477 T613", "464 T113", "491 T06", "491 T05", "491 T09", "477 T600",
            "477 T601", "461 T2"
        ]
    );
    let small = r.iter().find(|w| w.work.name() == "491 T05").unwrap();
    assert_eq!(
        (small.class, small.form, small.short.as_str()),
        (
            Some(Class::First),
            Form::First,
            "first: ahead of every class, benefit 1000 milli-min/day"
        )
    );
    assert_eq!(
        r[5].why,
        "feature 491 first: after the showstoppers, ahead of every class and form"
    );
}

// The record's line is read, a malformed one names the form among the others, and a first feature's plain task is class work -
// the Stop's start-the-next picks the first classed work (`set_down_hooks::first_class`).
// Asserts BUILDER_SCHEDULING_POLICY.policy_record.
#[test]
fn the_first_form_is_a_record_line_and_its_plain_task_is_class_work() {
    assert_eq!(record().form("491"), Form::First);
    let why = parse(&format!("491 first now{WORDS}\n")).unwrap_err();
    assert!(
        why.contains("is no form (all, first, floor <n>, share)"),
        "{why}"
    );
    // the policy's pick for the Stop's start-the-next is its first classed work: a plain 491 task is classed
    let r = rank(
        &record(),
        vec![with("491", "T09", None, false, false)],
        &[],
        "",
    );
    assert!(r[0].class.is_some());
    // the class's word: a `first` task's own why names its form, never this word, so it is asserted here
    assert_eq!(Class::First.word(), "first");
}
