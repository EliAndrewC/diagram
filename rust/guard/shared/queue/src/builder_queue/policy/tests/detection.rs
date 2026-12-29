// A task that closes a gap the session found by hand - its box tagged `[detection]` (make task-add DETECTION=1) - ranks first
// after an owed repair, above `[blocking]` and every class the record names, `class none` too; the record cannot name it. Ranked
// lower, it would wait behind the very stall it is meant to detect.

use super::*;
use crate::testkit::OPEN_SPEC;

// No record line may name the class.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn the_record_names_no_detection_class() {
    let why = parse(&format!("class detection{WORDS}\n")).unwrap_err();
    assert!(why.contains("class detection is no record line"), "{why}");
}

// Detection tasks filed with no class beside the tag stand after the owed repair alone - above a [blocking] box, a [perf] one and
// a plain one, under the default record and under `class none`.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn a_detection_task_ranks_first_after_an_owed_repair_above_blocking() {
    let detected = |task: &str| Work {
        detection: true,
        ..work("477", task, Source::Unlisted(5), false, false)
    };
    let w = || {
        vec![
            work("461", "T3", Source::Unlisted(1), false, false),
            work("451", "T1", Source::Unlisted(1), true, false),
            Work {
                blocking: true,
                ..work("464", "T113", Source::Unlisted(0), false, true)
            },
            detected("T597"),
            work("461", "T2", Source::Repair("r1".to_owned()), false, false),
            detected("T606"),
        ]
    };
    let want = vec![
        "461 T2", "477 T597", "477 T606", "464 T113", "451 T1", "461 T3",
    ];
    let r = rank(&Policy::default(), w(), &[], "");
    assert_eq!(names(&r), want);
    assert_eq!(r[1].class, Some(Class::Detection));
    assert_eq!(r[1].why, "class detection first, then feature 477 (share)");
    assert_eq!(r[1].short, "class detection first, then share");
    let none = policy(&format!("class none{WORDS}\n461 all{WORDS}\n"));
    assert_eq!(names(&rank(&none, w(), &[], ""))[..4], want[..4]);
}

// The GM's own priority (make prioritize) stands before a detection task, which stands before the rest.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn a_priority_the_gm_set_stands_before_a_detection_task() {
    let w = vec![
        work("461", "T3", Source::Unlisted(1), false, false),
        Work {
            detection: true,
            ..work("477", "T611", Source::Unlisted(5), false, false)
        },
        work("462", "T9", Source::Unlisted(2), false, false),
    ];
    let mut r = rank(&Policy::default(), w, &[], "");
    crate::builder_queue::policy::run::prioritized(&mut r, &["462 T9".to_owned()]);
    assert_eq!(names(&r), vec!["462 T9", "477 T611", "461 T3"]);
}

// Would catch: what the GM put first holding up the mend of what has stopped all work. A name of his that is itself blocking goes before
// the rest of the blocking work, and an owed repair before all of it.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn blocking_work_stands_before_the_priority_s_names() {
    let blocks = |task: &str| Work {
        blocking: true,
        ..work("464", task, Source::Unlisted(0), false, true)
    };
    let w = vec![
        work("462", "T9", Source::Unlisted(2), false, false),
        blocks("T1"),
        blocks("T2"),
        Work {
            detection: true,
            ..work("477", "T611", Source::Unlisted(5), false, false)
        },
        work("461", "T2", Source::Repair("r1".to_owned()), false, false),
    ];
    let mut r = rank(&Policy::default(), w, &[], "");
    let first = ["462 T9".to_owned(), "464 T2".to_owned()];
    crate::builder_queue::policy::run::prioritized(&mut r, &first);
    let want = ["461 T2", "464 T2", "464 T1", "462 T9", "477 T611"];
    assert_eq!(names(&r), want);
}

// Would catch: a showstopper on a run list left behind the names put at its head, or a list with no such names worked out of its order.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn a_run_list_s_blocking_work_stands_before_its_prioritized_names() {
    let blocks = |task: &str| Work {
        blocking: true,
        ..work("464", task, Source::Unlisted(0), false, true)
    };
    let w = || {
        let work = vec![
            work("462", "T9", Source::Unlisted(2), false, false),
            blocks("T2"),
            blocks("T1"),
            work("477", "T5", Source::Unlisted(5), false, false),
            work("461", "T2", Source::Repair("r1".to_owned()), false, false),
        ];
        rank(&Policy::default(), work, &[], "")
    };
    let mut run = karo_lane::pool_hold::run::Run {
        tasks: ["462 T9", "477 T5", "464 T1", "464 T2"]
            .map(str::to_owned)
            .to_vec(),
        ..Default::default()
    };
    let ordered = |run: &karo_lane::pool_hold::run::Run| {
        let mut r = w();
        crate::builder_queue::policy::run::order(&mut r, run);
        names(&r)
    };
    assert_eq!(
        ordered(&run),
        ["461 T2", "462 T9", "477 T5", "464 T1", "464 T2"]
    );
    run.priority = vec!["462 T9".to_owned()];
    assert_eq!(
        ordered(&run),
        ["461 T2", "464 T1", "464 T2", "462 T9", "477 T5"]
    );
}

// The one reader takes the tag from the box: an unlisted [detection] task is the pick,
// before the world's [bugfix] and [perf] work.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn the_one_reader_puts_an_unlisted_detection_box_first() {
    let (_dir, clone) = world("detection", "");
    answered(&clone);
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/477-lane-builder-followups"),
        "- [ ] T613 [detection] [kind: local/tooling] the pool-idle Stop misses a run list done\n",
    );
    put(
        &clone.join("specs/open/features/477-lane-builder-followups/spec.md"),
        OPEN_SPEC,
    );
    let r = ranked(&clone, "");
    let first = &r.work[0];
    assert_eq!(first.work.name(), "477 T613");
    assert_eq!(first.class, Some(Class::Detection));
    let asked = asked(&clone, "477", &["T613".to_owned()], &BTreeMap::new());
    assert!(asked.detection);
}

// A listed task whose build half is in goes ahead of the listed ones not begun, under the priority and under a run list alike: it was put
// first, and tasks put first since would hold the rest of it back for as long as they came.
// Asserts BUILDER_SCHEDULING_POLICY.closing_half_ahead.
#[test]
fn a_listed_task_s_closing_half_is_ranked_ahead_of_the_listed_tasks_not_begun() {
    let of = |id: &str, kind: &str| Work {
        command: format!("make builder-brief T={id} F=462 KIND={kind}"),
        ..work("462", id, Source::Unlisted(0), false, false)
    };
    let first = ["462 T1".to_owned(), "462 T2".to_owned()];
    let run = karo_lane::pool_hold::run::Run {
        tasks: first.to_vec(),
        ..Default::default()
    };
    let all = || {
        let w = vec![
            of("T3", "closing-half"),
            of("T1", "fix"),
            of("T2", "closing-half"),
        ];
        rank(&Policy::default(), w, &[], "")
    };
    let (mut priority, mut listed) = (all(), all());
    crate::builder_queue::policy::run::prioritized(&mut priority, &first);
    crate::builder_queue::policy::run::order(&mut listed, &run);
    for ranked in [priority, listed] {
        let ids: Vec<&str> = ranked.iter().map(|r| r.work.tasks[0].as_str()).collect();
        assert_eq!(ids, ["T2", "T1", "T3"]);
        assert!(
            ranked[0]
                .why
                .ends_with(crate::builder_queue::policy::half::AHEAD),
            "{}",
            ranked[0].why
        );
        assert!(!ranked[1].why.contains("closing half"), "{}", ranked[1].why);
    }
}
