// 461 T248: a process bugfix against small performance work. On 2026-11-30 ~12:25Z the policy ranked 462 T614, a `[perf]` task
// of `[benefit: 0.5 min/day, ...]`, above 464 T143, a `[bugfix]` that refused every landing, so 464 T143's brief was refused as a
// departure and escaped with `SCHED_OK`. A `[perf]` task whose estimate is under [`super::super::benefit::PERF_OVER_BUGFIX_MIN`]
// now ranks after the bugfix class; a `[bugfix]` whose line names a stopped lane, runner or landing ranks as `[blocking]`.

use super::*;

const T614: &str = "- [ ] T614 [perf] [benefit: 0.5 min/day, its line's 2026-11-29 tails (apply 8-13 s, keep 5-16 s, 2 of 136 hand-in lines, 462 T604)] read a day of the hand-in's apply:<part> and keep:<part> lines\n";
const T143: &str = "- [ ] T143 [bugfix] the no-branch guard's nine refusal messages (464 T52/T54/T70/T125/T128) fail message-check, all nine on BREVITY and six on FIDELITY (lane-42, 2026-11-30 ~12:10Z)\n";

// The 2026-11-30 case: 464 T143 is the pick over 462 T614, its brief no departure, and 462 T614's brief departs from it.
#[test]
fn the_2026_11_30_case_a_bugfix_outranks_a_perf_task_of_half_a_minute_a_day() {
    let (_dir, clone) = world("bugfix-rank", "");
    answered(&clone);
    put(
        &clone.join("specs/462-efficiency-backlog/tasks.md"),
        &format!("- [ ] T533 disk\n{T614}"),
    );
    put(
        &clone.join("specs/464-develop-to-main-tier/tasks.md"),
        &format!("- [x] T01 landed\n{T143}"),
    );
    put(
        &clone.join("specs/464-develop-to-main-tier/queue.txt"),
        "T01 fix crates=- files=-\n",
    );
    let r = ranked(&clone, "");
    let order: Vec<String> = r.work.iter().map(|w| w.work.name()).collect();
    let at = |n: &str| order.iter().position(|o| o == n).unwrap();
    assert!(at("464 T143") < at("462 T614"), "{order:?}");
    assert!(at("461 T82") < at("462 T614"), "{order:?}");
    let small = r.work.iter().find(|w| w.work.name() == "462 T614").unwrap();
    assert_eq!(small.class, Some(Class::Perf));
    assert_eq!(
        small.short,
        "class perf, benefit 0.5 min/day under the 5 min/day line, after class bugfix first, then share"
    );
    let asked = |k: &str, t: &str| {
        departs(&r, &clone, k, &[t.to_owned()]).map(|(p, me)| (p.work.name(), me.work.name()))
    };
    assert_eq!(r.work[0].class, Some(Class::Bugfix));
    assert_eq!(asked("464", "T143"), None);
    assert_eq!(
        asked("462", "T614").map(|(_, me)| me),
        Some("462 T614".to_owned())
    );
}

// In the pure ranking: at or over the line a perf task stays first; under it, after every bugfix and before work of no class;
// unestimated it stays in its class (the line reads an estimate, never its absence); a small perf task that is a bugfix too ranks
// as a bugfix; a record that puts bugfix first, or names no bugfix class, ranks as T220 did (benefit, then unestimated).
#[test]
fn a_perf_task_under_the_line_ranks_after_the_bugfix_class_and_above_no_class() {
    let with = |task: &str, b: Option<u64>, perf: bool, bugfix: bool| Work {
        benefit: b.map(|m| {
            (
                m,
                format!("{} min/day", f64::from(u32::try_from(m).unwrap()) / 1000.0),
            )
        }),
        ..work("462", task, Source::Entry(1), perf, bugfix)
    };
    let w = || {
        vec![
            with("T1", Some(500), true, false),
            with("T2", None, false, false),
            with("T3", None, false, true),
            with("T4", Some(5_000), true, false),
            with("T5", None, true, false),
            with("T6", Some(200), true, true),
            with("T7", Some(100), true, false),
        ]
    };
    let r = rank(&Policy::default(), w(), &[], "");
    assert_eq!(
        names(&r),
        ["462 T4", "462 T5", "462 T3", "462 T6", "462 T1", "462 T7", "462 T2"]
    );
    assert_eq!(r[3].class, Some(Class::Bugfix));
    assert_eq!(
        r[4].why,
        "class perf, benefit 0.5 min/day under the 5 min/day line, after class bugfix first, then feature 462 (share)"
    );
    let first = parse(&format!("class bugfix{WORDS}\nclass perf{WORDS}\n")).unwrap();
    assert_eq!(
        names(&rank(&first, w(), &[], "")),
        ["462 T3", "462 T6", "462 T4", "462 T1", "462 T7", "462 T5", "462 T2"]
    );
    let alone = parse(&format!("class perf{WORDS}\n")).unwrap();
    assert_eq!(
        names(&rank(&alone, w(), &[], "")),
        ["462 T4", "462 T1", "462 T6", "462 T7", "462 T5", "462 T2", "462 T3"]
    );
}

// The stop reading: a stop word within a few words of a lane, a runner or a landing; never a command's name or a stop elsewhere.
#[test]
fn a_bugfix_line_naming_a_stopped_lane_runner_or_landing_ranks_as_blocking() {
    use super::super::stopped::names_a_stop;
    for title in [
        "[bugfix] the lane's runner stops idle while a batch awaits its review",
        "[bugfix] lane-36 stopped its runner on make land's first-pass row",
        "[bugfix] a red review that blocks every landing",
        "[bugfix] make lane reports a dead lane runner as running",
        "[bugfix] the lane stalled for 45 min",
        "[bugfix] a batch that left a held change waiting stops the runner",
    ] {
        assert!(names_a_stop(title), "{title}");
        assert!(ranks_blocking(title), "{title}");
    }
    for title in [
        "[bugfix] make lane-stop NOW=1 leaves a message unread",
        "[bugfix] the guard stops a builder's edit; the lane runs on",
        "[bugfix] a landing's message fails message-check",
        "[bugfix] the lane halves on a landing refusal",
    ] {
        assert!(!names_a_stop(title), "{title}");
        assert!(!ranks_blocking(title), "{title}");
    }
    // the tag is still read alone where it is the tag that is asked (the direct route); the rank reads the line
    let stalled = "[bugfix] the lane's runner stops on a red review";
    assert!(!blocking(stalled));
    assert!(!ranks_blocking("the lane's runner stops, no bugfix tag"));
    assert!(ranks_blocking("[blocking] any words"));
    // from the clone's boxes: the pick, classed blocking, over perf work of any benefit
    let (_dir, clone) = world("bugfix-stopped", "");
    answered(&clone);
    put(
        &clone.join("specs/462-efficiency-backlog/tasks.md"),
        "- [ ] T533 disk\n- [ ] T561 [perf] [benefit: 40 min/day, GUESS] a stall\n",
    );
    put(
        &clone.join("specs/464-develop-to-main-tier/tasks.md"),
        &format!("- [x] T01 landed\n- [ ] T150 {stalled}\n"),
    );
    put(
        &clone.join("specs/464-develop-to-main-tier/queue.txt"),
        "T01 fix crates=- files=-\n",
    );
    let r = ranked(&clone, "");
    assert_eq!(
        (r.work[0].work.name(), r.work[0].class),
        ("464 T150".to_owned(), Some(Class::Blocking))
    );
    assert!(asked(&clone, "464", &["T150".to_owned()], &BTreeMap::new()).blocking);
}

// 489 T05: a moved task's line keeps its old reference right after its id, before its tags (`(moved from 477 T241)`, or an
// earlier move's `(470 T86)`): the tags after it are still its tags. A parenthesis that is no reference ends the scan as before.
#[test]
fn a_moved_line_s_old_reference_does_not_hide_its_tags() {
    assert!(blocking(
        "(moved from 477 T241) [kind: local/tooling] [blocking] the lane stops"
    ));
    assert!(bugfix("(470 T86) [bugfix] a refusal"));
    assert!(!blocking("(see 477 T241) [blocking] quoted"));
    assert!(!blocking("(moved from 477 T241 [blocking]"));
}
