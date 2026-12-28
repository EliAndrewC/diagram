// The status line's faults against what was asked for: each said once past its bound, never before it, and again only where it
// ended and came back; and the record that carries how long each has stood from one watchdog to the next.

use l7r_gate_task_tree::told;
use serde_json::{json, Value};

use super::{
    found, live::Wait, noted, unexplained, Asked, Bounds, Record, Shown, Tree, Waiting, EMPTY,
    FALL_S, FILE, GAP_S, LINE_KNOB, LINE_S, OVER, PRIORITY, PRIORITY_S, STAGE,
};
use crate::watchdog::Finding;

const B: Bounds = Bounds {
    line_s: LINE_S,
    fall_s: FALL_S,
    priority_s: PRIORITY_S,
};

// A quiet line and what it is compared with: six builders of six.
fn quiet() -> (Shown, Asked) {
    let shown = Shown {
        builders: 6,
        ..Shown::default()
    };
    let asked = Asked {
        count: 6,
        lights: 10,
        ..Asked::default()
    };
    (shown, asked)
}

// The findings of the checks a minute apart after `from` up to `to`, each said as a wake said it.
fn checks(
    (shown, asked): (&Shown, &Asked),
    r: &mut Record,
    log: &mut Vec<Value>,
    (from, to): (f64, f64),
) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut now = from;
    while now <= to {
        let got = found((shown, asked), r, log, now, &B);
        if !got.is_empty() {
            let said: Vec<Value> = got
                .iter()
                .map(|f| json!({"kind": f.kind, "evidence": f.evidence}))
                .collect();
            log.push(json!({"event": "wake", "t": now, "found": said}));
        }
        out.extend(got);
        now += 60.0;
    }
    out
}

fn kinds(f: &[Finding]) -> Vec<&str> {
    f.iter().map(|f| f.kind).collect()
}

fn waiting(name: &str, moved: Option<f64>) -> Waiting {
    Waiting {
        name: name.to_owned(),
        moved,
        words: None,
        held: None,
    }
}

// Every fault in one evening: 14 builders on a count of nine, two trees empty, validation shown at its fix-up while switched off,
// promotion shown checking with no process of it alive, and a task the GM had called a high priority not
// started.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_evening_of_2026_12_22_is_said_fault_by_fault_and_once() {
    let empty = |n: &str| Tree {
        path: format!("/w/{n}"),
        holder: "505 T80".to_owned(),
        since: "2026-12-23T03:00:00Z".to_owned(),
    };
    let shown = Shown {
        builders: 14,
        light: 3,
        waiting: vec!["b9".to_owned()],
        asking: Vec::new(),
        empty: vec!["light4".to_owned(), "light6".to_owned()],
        promoting: Some("checking".to_owned()),
        validating: Some("fix-up".to_owned()),
    };
    let asked = Asked {
        count: 9,
        lights: 10,
        empty: vec![empty("light4"), empty("light6")],
        off: Some("make lane-hold, until they work through it".to_owned()),
        idle: vec![("promotion", "checking".to_owned())],
        priorities: vec![Waiting {
            words: Some("I thought that was a high priority".to_owned()),
            ..waiting("502 T44", None)
        }],
        ..Asked::default()
    };
    let (mut r, mut log) = (Record::default(), Vec::new());
    assert_eq!(checks((&shown, &asked), &mut r, &mut log, (0.0, 540.0)), []);
    let said = checks((&shown, &asked), &mut r, &mut log, (600.0, 7200.0));
    assert_eq!(kinds(&said), [OVER, EMPTY, EMPTY, STAGE, STAGE, PRIORITY]);
    let has = |i: usize, words: &str| assert!(said[i].line.contains(words), "{}", said[i].line);
    has(
        0,
        "14 builders have run past the count of 9 (make tiers) for 10 minutes",
    );
    has(
        1,
        "has called /w/light4 empty for 10 minutes, held by 505 T80",
    );
    has(2, "/w/light6");
    has(3, "validation is off (make lane-hold, until they work through it), and the status line has shown it at work (fix-up)");
    has(
        4,
        "shows promotion at work (checking), and no process of it has been alive for 10 minutes",
    );
    has(5, "502 T44, a priority of the GM's (\"I thought that was a high priority\"), has neither landed nor moved for 60 minutes - make builder-next");
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_quiet_line_says_nothing_and_a_fault_that_ends_and_returns_is_said_again() {
    let (mut shown, asked) = quiet();
    let (mut r, mut log) = (Record::default(), Vec::new());
    assert_eq!(
        checks((&shown, &asked), &mut r, &mut log, (0.0, 3600.0)),
        []
    );
    // past the count nine minutes, then back under it: never said
    shown.builders = 7;
    assert_eq!(
        checks((&shown, &asked), &mut r, &mut log, (3660.0, 4200.0)),
        []
    );
    shown.builders = 6;
    assert_eq!(
        checks((&shown, &asked), &mut r, &mut log, (4260.0, 4260.0)),
        []
    );
    shown.builders = 7;
    assert_eq!(
        checks((&shown, &asked), &mut r, &mut log, (4320.0, 4860.0)),
        []
    );
    assert_eq!(
        kinds(&checks(
            (&shown, &asked),
            &mut r,
            &mut log,
            (4920.0, 9000.0)
        )),
        [OVER]
    );
    shown.builders = 6;
    assert_eq!(
        checks((&shown, &asked), &mut r, &mut log, (9060.0, 9060.0)),
        []
    );
    // the light builders are held to their own count, and a second standing of a fault is another
    shown.builders = 7;
    shown.light = 11;
    let again = checks((&shown, &asked), &mut r, &mut log, (9120.0, 9720.0));
    assert_eq!(kinds(&again), [OVER, OVER]);
    let light = &again[1].line;
    assert!(light.contains("11 light builders have run past the count of 10"));
}

// A finding made while the session was at work is said by no wake, so it holds until one says it.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_fault_no_wake_has_said_is_still_found() {
    let (mut shown, asked) = quiet();
    shown.builders = 9;
    let mut r = Record::default();
    for now in [0.0, 300.0, 600.0, 660.0] {
        let got = found((&shown, &asked), &mut r, &[], now, &B);
        assert_eq!(got.len(), usize::from(now >= 600.0), "{now}");
    }
}

// Would catch builders called a fault for a count lowered under them, as on 2026-12-26 at 08:10:19Z: 9 past 8, all taken under 12.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_count_lowered_under_builders_is_said_only_once_none_has_finished_for_an_hour() {
    let (mut shown, mut asked) = quiet();
    (shown.builders, shown.light) = (10, 6);
    (asked.count, asked.count_then) = (8, Some(12));
    (asked.lights, asked.lights_then) = (5, Some(6));
    let (mut r, mut log) = (Record::default(), Vec::new());
    let mut at = |shown: &Shown, asked: &Asked, span: (f64, f64)| {
        checks((shown, asked), &mut r, &mut log, span)
    };
    assert_eq!(at(&shown, &asked, (0.0, 3540.0)), []);
    // one compiling builder done, and its place not filled: an hour more for those left, and none for the light ones
    shown.builders = 9;
    let said = at(&shown, &asked, (3600.0, 7140.0));
    assert_eq!(kinds(&said), [OVER]);
    let light = "watchdog: 6 light builders still run past the count of 5";
    assert!(said[0].line.starts_with(light));
    // one of an idle tree back at work is no builder done: the hour goes on
    shown.builders = 10;
    let said = at(&shown, &asked, (7200.0, 9000.0));
    assert_eq!(kinds(&said), [OVER]);
    assert_eq!(said[0].line, "watchdog: 10 builders still run past the count of 8 (make tiers), lowered while they were at work, and none has finished for 60 minutes, repairs not counted - see what holds each (make lane)");
    // the count lowered again is another fault, with its own hour
    asked.count = 7;
    assert_eq!(at(&shown, &asked, (9060.0, 12600.0)), []);
    assert_eq!(kinds(&at(&shown, &asked, (12660.0, 12660.0))), [OVER]);
}

// Would catch a builder started past the count passed over because the count was lowered before it: 9 past 8 on 2026-12-24 at 20:46Z, the
// newest taken under 8.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_builder_started_past_the_count_then_in_force_is_said_after_ten_minutes() {
    let (mut shown, mut asked) = quiet();
    shown.builders = 9;
    (asked.count, asked.count_then) = (8, Some(12));
    let (mut r, mut log) = (Record::default(), Vec::new());
    let mut at = |shown: &Shown, asked: &Asked, span: (f64, f64)| {
        checks((shown, asked), &mut r, &mut log, span)
    };
    assert_eq!(at(&shown, &asked, (0.0, 1200.0)), []);
    (shown.builders, asked.count_then) = (10, Some(8));
    assert_eq!(at(&shown, &asked, (1260.0, 1800.0)), []);
    let said = at(&shown, &asked, (1860.0, 9000.0));
    assert_eq!(kinds(&said), [OVER]);
    let past = "10 builders have run past the count of 8 (make tiers) for 10 minutes";
    assert!(said[0].line.contains(past));
}

// The hour goes on from one watchdog to the next, and so do the fewest builders seen: 9 at work again after 8 is no fall.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_fewest_builders_seen_go_from_one_watchdog_to_the_next() {
    let t = told::dir("line-low");
    std::fs::create_dir_all(l7r_text::names::lane_dir(t.path())).unwrap();
    let (mut shown, mut asked) = quiet();
    (shown.builders, asked.count_then) = (8, Some(12));
    let (mut r, mut log) = (Record::default(), Vec::new());
    let span = |to: f64| (to - 3540.0, to);
    assert_eq!(checks((&shown, &asked), &mut r, &mut log, span(3540.0)), []);
    r.write(t.path());
    let mut next = Record::read(t.path());
    assert_eq!(next, r);
    shown.builders = 9;
    let said = found((&shown, &asked), &mut next, &[], 3600.0, &B);
    assert_eq!(kinds(&said), [OVER]);
    // the read one falls below what the first saw: afresh
    shown.builders = 7;
    let mut next = Record::read(t.path());
    assert_eq!(found((&shown, &asked), &mut next, &[], 3600.0, &B), []);
}

// Time with no watchdog is not time the fault was seen to stand: a gap counts for GAP_S at most.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn an_hour_unwatched_counts_as_one_gap() {
    let (mut shown, asked) = quiet();
    shown.builders = 9;
    let mut r = Record::default();
    assert_eq!(found((&shown, &asked), &mut r, &[], 0.0, &B), []);
    assert_eq!(found((&shown, &asked), &mut r, &[], 3600.0, &B), []);
    assert_eq!(
        found((&shown, &asked), &mut r, &[], 3600.0 + GAP_S, &B).len(),
        1
    );
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_priority_s_clock_starts_at_its_last_move_and_a_held_one_names_its_hold() {
    let (shown, mut asked) = quiet();
    let (mut r, mut log) = (Record::default(), Vec::new());
    asked.priorities = vec![waiting("502 T44", Some(1800.0))];
    assert_eq!(
        checks((&shown, &asked), &mut r, &mut log, (0.0, 5340.0)),
        []
    );
    let said = checks((&shown, &asked), &mut r, &mut log, (5400.0, 9000.0));
    assert_eq!(kinds(&said), [PRIORITY]);
    // it moved, then stood still again: another fault
    asked.priorities = vec![Waiting {
        held: Some("the GM is deciding".to_owned()),
        ..waiting("502 T44", Some(9000.0))
    }];
    let said = checks((&shown, &asked), &mut r, &mut log, (9060.0, 12600.0));
    assert_eq!(kinds(&said), [PRIORITY]);
    let hold = "make pool-hold holds it (the GM is deciding); lift it (make pool-hold CLEAR=1 TASKS=\"502 T44\")";
    assert!(said[0].line.contains(hold), "{}", said[0].line);
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_record_goes_from_one_watchdog_to_the_next_and_a_bad_one_reads_as_none() {
    let t = told::dir("line-record");
    let dir = l7r_text::names::lane_dir(t.path());
    std::fs::create_dir_all(&dir).unwrap();
    let (mut shown, asked) = quiet();
    shown.builders = 9;
    let mut r = Record::read(t.path());
    assert_eq!(r, Record::default());
    assert_eq!(found((&shown, &asked), &mut r, &[], 0.0, &B), []);
    assert_eq!(found((&shown, &asked), &mut r, &[], 300.0, &B), []);
    r.write(t.path());
    let mut next = Record::read(t.path());
    assert_eq!(next, r);
    // one written while the queue's counts were kept in it reads the same
    let text = std::fs::read_to_string(dir.join(FILE)).unwrap();
    let mut old: Value = serde_json::from_str(&text).unwrap();
    old["queued"] = json!([[0.0, 60]]);
    std::fs::write(dir.join(FILE), old.to_string()).unwrap();
    assert_eq!(Record::read(t.path()), r);
    assert_eq!(
        kinds(&found((&shown, &asked), &mut next, &[], 600.0, &B)),
        [OVER]
    );
    let bad = json!({"stood": {"over:builders": {"since": 1.0}}});
    std::fs::write(dir.join(FILE), bad.to_string()).unwrap();
    assert_eq!(Record::read(t.path()), Record::default());
}

#[test]
fn a_bound_is_its_knob_s_or_its_default() {
    assert_eq!(Bounds::of(&|_| None), Ok(B));
    let env = |n: &str| (n == LINE_KNOB).then(|| "30".to_owned());
    assert_eq!(Bounds::of(&env).unwrap().line_s, 30.0);
}

// The four times the GM found research places empty by eye: said once past ten minutes watched, with the command, and again only after the
// places were filled between.
// Asserts COORDINATOR_KEPT_AWAKE.research_idle.
#[test]
fn a_research_place_empty_with_work_waiting_is_said_once_with_the_command_that_fills_it() {
    use crate::research::{Look, Work};
    let (shown, mut asked) = quiet();
    let mut look = Look {
        live: 4,
        count: 9,
        work: vec![
            Work::Unfiled("/w/pages4".into()),
            Work::Task("507 T09".to_owned()),
        ],
        waiter: None,
    };
    asked.clone = "/w/coordinator".into();
    asked.research = Some(look.clone());
    let (mut r, mut log) = (Record::default(), Vec::new());
    assert_eq!(checks((&shown, &asked), &mut r, &mut log, (0.0, 540.0)), []);
    let said = checks((&shown, &asked), &mut r, &mut log, (600.0, 7200.0));
    assert_eq!(kinds(&said), [crate::watchdog::research::KIND]);
    assert_eq!(
        said[0].line,
        "watchdog: 4 of 9 research places (make tiers, research-trees) are filled, and work has waited for the rest for 10 minutes: \
         /w/pages4 holds finished work staging lacks, and nobody is in it (and 1 more) - start it: make page-session \
         BRIEF=/w/coordinator/docs/instructions/research-any.md TREE=pages4 TASKS='none: the finished work in pages4 that staging lacks' BLOCKS='none'"
    );
    // filled, then empty again with a task alone
    asked.research = None;
    checks((&shown, &asked), &mut r, &mut log, (7260.0, 7260.0));
    look.work.remove(0);
    look.waiter = Some("507 T10".to_owned());
    asked.research = Some(look);
    let said = checks((&shown, &asked), &mut r, &mut log, (7320.0, 9000.0));
    assert_eq!(said.len(), 1);
    let end = "507 T09, an open research task, can start - start it: make page-session BRIEF=/w/coordinator/docs/instructions/research-any.md TASKS='507 T09' BLOCKS='507 T10'";
    assert!(said[0].line.ends_with(end), "{}", said[0].line);
}

// A wait that something explained is asked again after another whole bound, counted from the explanation.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn an_explained_priority_s_clock_starts_again() {
    let shown = Shown::default();
    let asked = Asked {
        priorities: vec![Waiting {
            name: "498 T23".to_owned(),
            moved: Some(0.0),
            words: None,
            held: None,
        }],
        ..Asked::default()
    };
    let mut record = Record::default();
    let said = |now: f64, record: &mut Record| {
        found((&shown, &asked), record, &[], now, &B)
            .iter()
            .filter(|f| f.kind == PRIORITY)
            .count()
    };
    assert_eq!(said(0.0, &mut record), 0);
    assert_eq!(said(PRIORITY_S, &mut record), 1);
    let one = |record: &mut Record| found((&shown, &asked), record, &[], PRIORITY_S, &B);
    let left = |task: &str, record: &mut Record| {
        let all = one(record);
        unexplained(all, record, PRIORITY_S, &[(task.to_owned(), Wait::Moving)]).len()
    };
    assert_eq!(left("498 T24", &mut record), 1);
    assert_eq!(left("498 T23", &mut record), 0);
    record.explained("no such task", PRIORITY_S);
    assert_eq!(said(2.0 * PRIORITY_S - 1.0, &mut record), 0);
    assert_eq!(said(2.0 * PRIORITY_S, &mut record), 1);
}

// A priority landed with its box open is still said, as owed its tick and with the command.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_priority_owed_its_tick_is_said_as_that() {
    let finding = Finding {
        kind: PRIORITY,
        line: "watchdog: start it".to_owned(),
        evidence: json!({"task": "516 T51"}),
    };
    let why = [(
        "516 T51".to_owned(),
        Wait::Tick("0123456789abcdef".to_owned()),
    )];
    assert_eq!(noted(&why), Vec::<String>::new());
    let left = unexplained(vec![finding], &mut Record::default(), 0.0, &why);
    assert_eq!(left[0].line, "watchdog: 516 T51, a priority of the GM's, is built and landed (0123456789), and its box is still open: only its tick is owed - make tick F=516 T=T51 NOTE=\"<what was verified>\"");
}

// Would catch a priority that waits on an open task told as a wake, as 498 T36 was on 2026-12-25 while 498 T13 stood open, or not at all.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn a_wait_on_an_open_task_is_noted_and_one_in_motion_is_not() {
    let on = vec!["498 T13".to_owned(), "498 T14".to_owned()];
    let why = [
        ("498 T36".to_owned(), Wait::Open(on)),
        ("498 T14".to_owned(), Wait::Moving),
    ];
    let want = "lane: 498 T36, a priority of the GM's, waits on 498 T13, 498 T14, still open";
    assert_eq!(noted(&why), [want]);
}
