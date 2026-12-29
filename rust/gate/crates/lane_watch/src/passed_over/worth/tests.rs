use super::{rows, stated, Known, Weight};
use serde_json::json;

const DAY: f64 = 86_400.0;

fn a_day(title: &str) -> Option<f64> {
    stated(title).map(|(n, _)| (n * 10.0).round() / 10.0)
}

// Catches a title's minutes laid over the wrong days, or a stretch or a limit read as a cost: the tasks of the complaint had no benefit, and
// their titles alone gave their minutes.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_title_s_minutes_are_laid_over_the_days_it_names() {
    for (title, want) in [
        ("it took builders 531 minutes on 2026-12-26 and 122 on 2026-12-27, mostly queuing", Some(326.5)),
        ("of 572 reviews over 2026-12-26 and 27, 470 were waited on, 790 minutes of make wait-reply in all; more", Some(395.0)),
        ("though the GM's order of 2026-12-23 is to build on: of 572 reviews over 2026-12-26 and 27, 790 minutes in all", Some(395.0)),
        ("from 2026-12-20 to 23 it cost 2 hours in all", Some(30.0)),
        ("13.3 min over 928 runs in two days", Some(6.7)),
        ("33 minutes in the last 12 hours", Some(66.0)),
        ("up to 29 minutes a day over every builder", Some(29.0)),
        ("1,410 minutes on 2026-12-25", Some(1410.0)),
        // no days said, in that sentence or at all
        ("40.8 min; asked on 2026-12-26", None),
        ("a red took 16 minutes", None),
        // one happening's length, on a day it names
        ("check-4456 (2026-12-28) held 48 changes 100 minutes more", None),
        ("on 2026-12-27 it said a command had stood still 46 minutes (b3)", None),
        ("records spanning 2.5 h on 2026-12-15", None),
        // a stretch, a limit
        ("a look every 20 minutes since 2026-12-25", None),
        ("builds over 5 min on 2026-12-24", None),
        ("tasks of 20 min/day or more", None),
        ("a stop at 30 minutes or more on 2026-12-24", None),
    ] {
        assert_eq!(a_day(title), want, "{title}");
    }
}

// Catches a step that its reader adopted counted for the task that built it, and a task named twice in one row counted twice.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_refused_step_s_minutes_are_the_tasks_that_its_row_names() {
    let step = |verdict: &str, task: &str, approved: &str, n: f64| json!({"task": task, "approved": approved, "minutes_day": n, "judged": {"verdict": verdict}});
    let text = json!({"steps": [
        step("refuse", "S1", "S1 takes it out", 30.0),
        step("refuse", "", "F503.T2 and S1 take it out", 12.0),
        step("adopt", "S3", "S1", 400.0),
    ]});
    let read = rows(&text.to_string());
    assert_eq!(read.get("S1"), Some(&42.0));
    assert_eq!(read.get("F503.T2"), Some(&12.0));
    assert_eq!(read.len(), 2);
    assert!(rows("no json").is_empty());
}

// Catches a weight read from one text alone, a call of the GM's that outlives its week, and one that outweighs what blocks others.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_task_weighs_the_most_that_any_text_of_it_tells() {
    let at = karo_os::iso::epoch("2026-12-28T12:00:00Z");
    let mut k = Known::default();
    assert_eq!(k.at(at), Weight::Untold);
    assert_eq!(k.said(k.at(at)), "worth untold");
    k.read("[benefit: 12 min/day, GUESS] a");
    k.read("took 90 minutes on 2026-12-26\n      research: rendering");
    k.step(40.0);
    assert_eq!(k.at(at), Weight::Minutes(90.0));
    assert_eq!(
        k.said(k.at(at)),
        "90 min/day (its title: 90 min over 1.0 days)"
    );
    k.read("the GM, 2026-12-27: 'do it'");
    assert_eq!(k.at(at), Weight::Called);
    assert_eq!(k.at(at + 9.0 * DAY), Weight::Minutes(90.0));
    assert_eq!(k.said(Weight::Called), "the GM called it out");
    k.read("[detection] a");
    assert_eq!(k.at(at), Weight::Called);
    assert_eq!(k.at(at + 9.0 * DAY), Weight::Detection);
    assert_eq!(k.said(Weight::Detection), "it closes a gap found by hand");
    assert!(Weight::Detection.is_urgent() && !Weight::Called.is_urgent());
    k.read("[blocking] a");
    assert_eq!(k.at(at), Weight::First);
    assert_eq!(k.said(Weight::First), "it blocks other work");
}

// Catches work that the queue puts first whatever its minutes taken for the lesser: a gap found by hand and a bug that names a stopped lane, with no
// `[blocking]` on them. Catches too a bug whose harm nothing tells left uncounted, or one told of by its place counted.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn work_that_goes_first_and_bugs_of_untold_harm_are_known_by_their_marks() {
    let at = karo_os::iso::epoch("2026-12-28T12:00:00Z");
    for (line, weight, untold, measures) in [
        (
            "[detection] a stall nobody saw",
            Weight::Detection,
            false,
            false,
        ),
        (
            "[bugfix] the lane stopped on a red",
            Weight::First,
            false,
            false,
        ),
        ("the lane stopped on a red", Weight::Untold, false, false),
        ("[bugfix] two names are lost", Weight::Untold, true, false),
        (
            "[bugfix] it cost 90 minutes on 2026-12-26",
            Weight::Minutes(90.0),
            true,
            false,
        ),
        (
            "[bugfix] the GM, 2026-12-27: 'mend it'",
            Weight::Called,
            false,
            false,
        ),
        ("[measurement] a count", Weight::Untold, false, true),
    ] {
        let mut k = Known::default();
        k.read(line);
        let got = (k.at(at), k.harm_untold(at), k.measures);
        assert_eq!(got, (weight, untold, measures), "{line}");
    }
}

// Catches a small difference taken for a weightier task, and one that blocks others or that the GM named taken for the lesser.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn only_a_task_well_ahead_outweighs_the_started_one() {
    use Weight::{Called, Detection, First, Minutes, Untold};
    for (waiting, started, want) in [
        (Minutes(20.0), Untold, true),
        (Minutes(19.0), Untold, false),
        (Minutes(40.0), Minutes(20.0), true),
        (Minutes(39.0), Minutes(20.0), false),
        (Untold, Untold, false),
        (Called, Minutes(500.0), true),
        (First, Minutes(500.0), true),
        (First, Called, false),
        // the queue's order: what the GM named goes before a gap found by hand, which goes before minutes
        (Called, Detection, true),
        (Detection, Called, false),
        (Detection, Minutes(500.0), true),
        (Minutes(900.0), Detection, false),
        (First, Detection, false),
        (Called, First, false),
        (Minutes(900.0), Called, false),
    ] {
        assert_eq!(waiting.outweighs(started), want, "{waiting:?} {started:?}");
    }
}
