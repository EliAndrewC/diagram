// 477 T649 (the GM 2026-12-16, 489 request.md 'measurement tasks rank right after showstoppers': "I would want measurement tasks
// to happen as the next priority down, even in advance of other bug fixes or tooling tasks or process improvements"): the record's
// `class measurement` line ranks every measurement - a box tagged `[measurement]` or `[measure]`, a line read as a measurement
// (`l7r_lane::builder_brief::measurement`), a queue entry briefed KIND=measurement - right after the showstoppers (an owed lane repair,
// [detection], [blocking]) and a feature `first` (501 T23, the GM 2026-12-21, 501 request.md 'the default order of the builders'
// work': first "things that I have said I want to come first"), ahead of class perf and class bugfix.

use super::*;

// The one reader: an unlisted [measurement] box of a `share` feature no form puts forward is offered first, KIND=measurement, above
// the world's [bugfix] and [perf] work.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn the_one_reader_puts_an_unlisted_measurement_box_first() {
    let record = format!("class measurement{WORDS}\nclass perf{WORDS}\nclass bugfix{WORDS}\n");
    assert!(parse(&record).is_ok(), "{:?}", parse(&record));
    let (_dir, clone) = world("measurement", &record);
    answered(&clone);
    put(
        &clone.join("specs/461-landing-lane/tasks.md"),
        "- [ ] T82 [bugfix] phase 3, a defect\n- [ ] T84 [measurement] the runs a day, by kind\n",
    );
    let r = ranked(&clone, "");
    let first = &r.work[0];
    assert_eq!(first.work.name(), "461 T84");
    assert_eq!(
        first.work.command,
        "make builder-brief T=T84 F=461 KIND=measurement MEASURES=1"
    );
    assert_eq!(first.short, "class measurement first, then share");
}

// The reading: either tag among the leading tags, or a line the brief reads as a measurement; never a tag the prose only names.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn a_measurement_is_its_tag_or_a_line_read_as_one() {
    assert!(measurement(
        "[measurement] [kind: speed/tooling] the runs a day"
    ));
    assert!(measurement("[perf] [measure] the hit rate: which binaries"));
    assert!(measurement("measure which tier runs hold the crate"));
    assert!(!measurement("names a [measurement] tag in its prose"));
    assert!(!measurement("[bugfix] the runner stops"));
}

// The record's line: the first class line or none, and the record's classes keep their order behind it.
// Asserts BUILDER_SCHEDULING_POLICY.policy_record.
#[test]
fn class_measurement_is_the_record_s_first_class_line() {
    let p = parse(&format!("class measurement{WORDS}\nclass perf{WORDS}\n")).unwrap();
    assert_eq!(p.classes, [Class::Measurement, Class::Perf]);
    let why = parse(&format!("class perf{WORDS}\nclass measurement{WORDS}\n")).unwrap_err();
    assert!(
        why.contains("class measurement is the first class line"),
        "{why}"
    );
    let why = parse(&format!("class nothing{WORDS}\n")).unwrap_err();
    assert!(
        why.contains("is no class (measurement, perf, bugfix, none)"),
        "{why}"
    );
}

fn measured(key: &str, task: &str) -> Work {
    Work {
        measurement: true,
        ..work(key, task, Source::Unlisted(2), false, false)
    }
}

// The task line's case: a measurement ranks above a [perf] task of a large benefit and a [bugfix] task, and below a feature
// `first`'s task (501 T23: 477 T649 ranked it above), a [blocking] task, a [detection] task and an owed repair; without the record's
// line it is plain work.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn a_measurement_ranks_above_perf_and_bugfix_and_below_first_and_blocking() {
    let w = || {
        vec![
            Work {
                benefit: Some((50_000, "50 min/day".to_owned())),
                ..work("477", "T600", Source::Unlisted(1), true, false)
            },
            work("477", "T601", Source::Unlisted(1), false, true),
            work("491", "T05", Source::Unlisted(1), true, false),
            measured("461", "T84"),
            Work {
                blocking: true,
                ..work("464", "T113", Source::Unlisted(0), false, true)
            },
            Work {
                detection: true,
                ..work("477", "T613", Source::Unlisted(0), false, false)
            },
            work("462", "T1", Source::Repair("r1".to_owned()), false, false),
        ]
    };
    let record = |head: &str| {
        parse(&format!(
            "{head}class perf{WORDS}\nclass bugfix{WORDS}\n491 first{WORDS}\n"
        ))
        .unwrap()
    };
    let r = rank(
        &record(&format!("class measurement{WORDS}\n")),
        w(),
        &[],
        "",
    );
    assert_eq!(
        names(&r),
        ["462 T1", "477 T613", "464 T113", "491 T05", "461 T84", "477 T600", "477 T601"]
    );
    assert_eq!(r[3].class, Some(Class::First));
    assert_eq!(r[4].class, Some(Class::Measurement));
    assert_eq!(
        r[4].why,
        "class measurement first, then feature 461 (share)"
    );
    // the default (the record absent or malformed) ranks the class as the line does (the plan review, 2026-12-17); it names no
    // feature `first`, so 491 T05 is perf work below it
    let r = rank(&Policy::default(), w(), &[], "");
    assert_eq!(
        names(&r)[..4],
        ["462 T1", "477 T613", "464 T113", "461 T84"]
    );
    // no line among the record's class lines: no class, so it stands after every classed task
    let r = rank(&record(""), w(), &[], "");
    assert_eq!(names(&r).last().map(String::as_str), Some("461 T84"));
    assert_eq!(r.last().unwrap().class, None);
}

// A queue entry briefed KIND=measurement is in the class by its kind, whatever its line says.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn a_queue_entry_briefed_kind_measurement_is_a_measurement() {
    let (_dir, clone) = world(
        "measurement-entry",
        &format!("class measurement{WORDS}\nclass perf{WORDS}\nclass bugfix{WORDS}\n"),
    );
    answered(&clone);
    put(
        &clone.join("specs/462-efficiency-backlog/queue.txt"),
        "T533 fix crates=- files=a\nT301 measurement crates=- files=b measures=2\n",
    );
    let r = ranked(&clone, "");
    let first = &r.work[0];
    assert_eq!(first.work.name(), "462 T301");
    assert_eq!(first.class, Some(Class::Measurement));
    // its brief asks the same rank: no departure from the pick
    assert!(departs(&r, &clone, "462", &["T301".to_owned()]).is_none());
}

// 490 T66 (490 T02's process-drift): a brief for one KIND=measurement entry while another is the pick asks the same class, so it is
// no departure; read from its task's line alone, which reads no measurement here, the member was refused.
// Asserts BUILDER_SCHEDULING_POLICY.departure_refused.
#[test]
fn a_kind_measurement_entry_below_another_is_no_departure() {
    let (_dir, clone) = world(
        "measurement-entries",
        &format!("class measurement{WORDS}\nclass perf{WORDS}\nclass bugfix{WORDS}\n"),
    );
    answered(&clone);
    put(
        &clone.join("specs/462-efficiency-backlog/queue.txt"),
        "T301 measurement crates=- files=b measures=2\nT533 measurement crates=- files=a measures=1\n",
    );
    let r = ranked(&clone, "");
    assert_eq!(r.work[0].work.name(), "462 T301");
    assert!(departs(&r, &clone, "462", &["T533".to_owned()]).is_none());
    // a task on no such entry is read from its line alone: 461 T82, a bugfix, ranks below the measurement and departs
    assert!(departs(&r, &clone, "461", &["T82".to_owned()]).is_some());
}

// 501 T23: a measurement of a feature `first` ranks among that feature's tasks, not behind them in class measurement.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn a_first_feature_s_measurement_ranks_as_first() {
    let p = parse(&format!(
        "class measurement{WORDS}\nclass perf{WORDS}\n500 first{WORDS}\n"
    ))
    .unwrap();
    let r = rank(
        &p,
        vec![measured("461", "T84"), measured("500", "T15")],
        &[],
        "",
    );
    assert_eq!(names(&r), ["500 T15", "461 T84"]);
    assert_eq!(r[0].class, Some(Class::First));
}
