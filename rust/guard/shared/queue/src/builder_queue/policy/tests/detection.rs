// 477 T626 (the GM 2026-12-16, 477 request.md 'a gap found by hand'): a task that closes a gap the session found by hand - its box
// tagged `[detection]` (make task-add DETECTION=1) - ranks first after an owed repair, above `[blocking]` and every class the
// record names, `class none` too; the record cannot name it. On 2026-12-16 477 T597, T606, T611, T613, T614, T617 and T625 were
// each put first by hand, several held as filed or ranked behind the stall they detect.

use super::*;

// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn the_detection_tag_is_read_among_the_leading_tags_alone() {
    assert!(detection(
        "[detection] [kind: local/tooling] the lane-wait misses a stall"
    ));
    assert!(detection("[blocking] [detection] after another tag"));
    assert!(!detection("names a [detection] tag in its prose"));
    assert!(!detection("[blocking] only"));
    let why = parse(&format!("class detection{WORDS}\n")).unwrap_err();
    assert!(why.contains("class detection is no record line"), "{why}");
}

// The 2026-12-16 case: today's detection tasks, filed with no class beside the tag, stand after the owed repair alone - above a
// [blocking] box, a [perf] one and a plain one, under the default record and under `class none`.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn a_detection_task_ranks_first_after_an_owed_repair_above_blocking() {
    let detected = |task: &str| Work {
        detection: true,
        ..work("477", task, Source::Unlisted(5), false, false)
    };
    let w = || {
        vec![
            work("461", "T3", Source::Entry(1), false, false),
            work("451", "T1", Source::Entry(1), true, false),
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
    let none = parse(&format!("class none{WORDS}\n461 all{WORDS}\n")).unwrap();
    assert_eq!(names(&rank(&none, w(), &[], ""))[..4], want[..4]);
}

// The GM's own priority (make prioritize) stands before a detection task, which stands before the rest.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn a_priority_the_gm_set_stands_before_a_detection_task() {
    let w = vec![
        work("461", "T3", Source::Entry(1), false, false),
        Work {
            detection: true,
            ..work("477", "T611", Source::Unlisted(5), false, false)
        },
        work("462", "T9", Source::Entry(2), false, false),
    ];
    let mut r = rank(&Policy::default(), w, &[], "");
    crate::builder_queue::policy::run::prioritized(&mut r, &["462 T9".to_owned()]);
    assert_eq!(names(&r), vec!["462 T9", "477 T611", "461 T3"]);
}

// The one reader takes the tag from the box: an unlisted [detection] task of a feature with no queue is the pick, before the
// world's [bugfix] and [perf] work.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn the_one_reader_puts_an_unlisted_detection_box_first() {
    let (_dir, clone) = world("detection", "");
    answered(&clone);
    put(
        &clone.join("specs/477-lane-builder-followups/tasks.md"),
        "- [ ] T613 [detection] [kind: local/tooling] the pool-idle Stop misses a run list done\n",
    );
    put(
        &clone.join("specs/477-lane-builder-followups/queue.txt"),
        "# no entry: its feature put forward by no form\n",
    );
    let r = ranked(&clone, "");
    let first = &r.work[0];
    assert_eq!(first.work.name(), "477 T613");
    assert_eq!(first.class, Some(Class::Detection));
    let asked = asked(&clone, "477", &["T613".to_owned()], &BTreeMap::new());
    assert!(asked.detection);
}
