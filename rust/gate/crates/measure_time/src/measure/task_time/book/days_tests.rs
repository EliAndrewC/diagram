use std::collections::{BTreeMap, HashMap};

use serde_json::json;

use super::super::super::super::events::{ts, Writing};
use super::super::super::super::where_time::columns::{self, Window};
use super::super::tests::{at, day, line, pre};
use super::super::{Batch, Cell, Key};
use super::*;

// The worked day of `tests.rs` with a headless session beside it, the builder resumed after its stop, and the soft cap's stop.
fn stream() -> (Vec<Event>, Vec<Event>, HashMap<Word, Word>) {
    let (mut stream, mut aside, mut commands) = day();
    let none = json!({});
    let own = |mut e: Event| {
        e.insert("sid", &json!("h"));
        e.insert("task", &json!("T9"));
        e.insert(super::super::super::headless::MARK, &json!(true));
        e
    };
    stream.extend([
        own(pre("00:30", "Read", "h1", "", &none)),
        own(super::super::tests::post("03:30", "Read", "h1", "", &none)),
        own(pre("05:30", "Edit", "h2", "", &none)),
        // its wait loop in the background
        pre("02:05", "Bash", "b5", "B", &none),
        super::super::tests::post("02:06", "Bash", "b5", "B", &json!({"bg": "x5"})),
        // the builder, stopped at 6:00, is resumed
        line(&json!({"t": at("06:20"), "sid": "s", "ev": "SubagentStart", "aid": "B", "agent": "general-purpose"})),
        line(&json!({"t": at("06:45"), "sid": "s", "ev": "SubagentStop", "aid": "B", "agent": "general-purpose"})),
        line(&json!({"t": at("06:55"), "ev": "Phase", "src": "soft-cap", "step": "stop", "sid": "s", "cap": 50})),
        line(&json!({"t": at("07:30"), "sid": "s", "ev": "UserPromptSubmit"})),
    ]);
    aside.push(line(
        &json!({"t": at("05:00"), "sid": "s", "ev": "BgEnd", "id": "b5"}),
    ));
    commands.insert("b5".into(), "until [ -s /tmp/y ]; do sleep 5; done".into());
    stream.sort_by_key(|e| or_s(e, "t"));
    (stream, aside, commands)
}

// `then` given the world of [`stream`], its lines in a list, then in a file.
fn with(then: &dyn Fn(&World)) {
    let (stream, aside, commands) = stream();
    let none = HashMap::new();
    let end = ts(&at("08:00")).unwrap();
    let w = Window {
        end,
        enqueued: &none,
        stopped: &HashMap::new(),
        queued: &none,
        goal: "help",
    };
    let runs = columns::runs(&stream, &aside, &[], &w).unwrap();
    let agents: Vec<Event> = stream
        .iter()
        .filter(|e| is(e, "ev", "SubagentStart") || is(e, "ev", "SubagentStop"))
        .cloned()
        .collect();
    let agents = columns::flight(&runs, &agents, &stream, end)
        .unwrap()
        .agents;
    let batches: [Batch; 0] = [];
    let mut file = Writing::new().unwrap();
    file.put(&stream).unwrap();
    let file = file.done().unwrap();
    for lines in [Lines::from(&stream), Lines::from(&file)] {
        then(&World {
            stream: lines,
            runs: &runs,
            commands: &commands,
            agents: &agents,
            pages: &[],
            window: (ts(&at("00:00")).unwrap(), end),
            batches: &batches,
            carried: &HashMap::new(),
            lanes: &[],
        });
    }
    file.whole().unwrap();
}

type Said = BTreeMap<String, (i64, i64, i64)>;

fn ms(x: f64) -> i64 {
    #[expect(clippy::cast_possible_truncation, reason = "a test day's milliseconds")]
    let ms = (x * 1000.0).round() as i64;
    ms
}

// Everything a ledger holds, by name, its seconds as whole milliseconds and what holds none left out.
fn said(l: &Ledger) -> Said {
    let mut out = Said::new();
    let mut put = |name: String, v: (i64, i64, i64)| {
        if v != (0, 0, 0) {
            assert!(out.insert(name, v).is_none());
        }
    };
    let whole = |n: usize| i64::try_from(n).unwrap();
    for (k, c) in &l.cells {
        put(format!("cell {k:?}"), (ms(c.min), ms(c.block), ms(c.fg)));
    }
    for (k, n) in &l.runs {
        put(format!("runs {k:?}"), (whole(*n), 0, 0));
    }
    for (k, r) in &l.ran {
        put(format!("ran {k:?}"), (whole(r.len()), 0, 0));
    }
    for (k, s) in &l.free {
        put(format!("free {k}"), (ms(*s), 0, 0));
    }
    for (i, s) in l.at_once.iter().enumerate() {
        put(format!("at once {i}"), (ms(*s), 0, 0));
    }
    for (k, (s, n)) in &l.builders {
        put(format!("builders {k:?}"), (ms(*s), whole(*n), 0));
    }
    for (name, map) in [("own", &l.own), ("stopped", &l.stopped)] {
        for (k, s) in map {
            put(format!("{name} {k:?}"), (ms(*s), 0, 0));
        }
    }
    for (id, r) in &l.loops {
        for (k, s) in &r.blocked {
            put(format!("loop {id} {k:?}"), (ms(*s), 0, 0));
        }
        put(format!("loop {id} leftover"), (ms(r.leftover), 0, 0));
    }
    out
}

// The seconds the day is cut at: each that a line, a phase of a run or the window's start falls on, and one between each two. A gap between
// two neighbors is one stretch to the booking, so a cut anywhere in it is the cut in its middle (S2308: all 479 seconds took 9 s).
fn cuts_of(w: &World) -> Vec<f64> {
    let (lo, hi) = w.window;
    let mut on = vec![lo, lo + 40.0, hi];
    on.extend(w.stream.each().map(|e| t_of(&e).unwrap()));
    on.sort_by(f64::total_cmp);
    on.dedup();
    let between = on
        .windows(2)
        .map(|p| p[0].midpoint(p[1]))
        .collect::<Vec<f64>>();
    on.extend(between);
    on.retain(|t| lo < *t && *t < hi);
    on
}

// Red if a second were lost, booked twice or booked elsewhere at a cut, or a run or a builder counted once a day: the day booked in one
// piece is the day booked with a cut at any of [`cuts_of`], and at every seventh second.
#[test]
fn a_window_cut_anywhere_adds_up_to_the_window_booked_whole() {
    with(&|w| {
        let (lo, hi) = w.window;
        let whole = said(&booked(w, lo, &[(lo, hi)]).unwrap().1);
        for name in [
            "cell", "runs", "ran", "at once", "builders", "own", "stopped", "loop",
        ] {
            assert!(whole.keys().any(|k| k.starts_with(name)), "{name}");
        }
        assert!(whole.keys().any(|k| k.contains("the soft cap")));
        assert!(whole.keys().any(|k| k.contains("T9")));
        for at in cuts_of(w) {
            let cut = booked(w, lo, &[(lo, at), (at, hi)]).unwrap().1;
            assert_eq!(said(&cut), whole, "cut at {}", at - lo);
        }
        let mut ends = vec![lo];
        ends.extend((1..480).step_by(7).map(|s| lo + f64::from(s)));
        ends.push(hi);
        let pieces: Vec<(f64, f64)> = ends.windows(2).map(|w| (w[0], w[1])).collect();
        assert_eq!(said(&booked(w, lo, &pieces).unwrap().1), whole);
    });
}

// Red if the window's own ledger held time or runs of the hours read back before it, or lost those of a run open at its start.
#[test]
fn the_window_and_what_was_read_back_come_of_one_walk() {
    with(&|w| {
        let (lo, hi) = w.window;
        let from = lo + 200.0;
        let (inside, whole) = book_from(w, from).unwrap();
        let alone = booked(w, from, &[(from, hi)]).unwrap().0;
        assert_eq!(said(&inside), said(&alone));
        assert_eq!(said(&whole), said(&super::super::book(w).unwrap()));
        let secs = |l: &Ledger| ms(l.at_once.iter().sum());
        assert_eq!((secs(&inside), secs(&whole)), (280_000, 480_000));
    });
}

// Red if a loop's time in two pieces were listed twice, or a task it blocked in the second alone were lost.
#[test]
fn a_loop_of_two_pieces_is_one_row() {
    let key = |t: &str| -> Key { ("451-x".to_owned(), t.to_owned()) };
    let of = |blocked: Vec<(Key, f64)>, leftover| super::super::Loop {
        blocked,
        leftover,
        ..super::super::Loop::default()
    };
    let mut a = Ledger::default();
    let mut b = Ledger::default();
    a.loops
        .insert("x".to_owned(), of(vec![(key("T1"), 1.0)], 0.0));
    b.loops.insert(
        "x".to_owned(),
        of(vec![(key("T1"), 2.0), (key("T2"), 4.0)], 8.0),
    );
    b.free.insert("tests".to_owned(), 3.0);
    b.add(&key("T1"), "tests", "", Cell::default());
    a.add_time(&b);
    a.add_time(&b);
    let row = &a.loops["x"];
    assert_eq!(row.blocked, [(key("T1"), 5.0), (key("T2"), 8.0)]);
    assert!((row.leftover - 16.0).abs() < 1e-9 && (a.free["tests"] - 6.0).abs() < 1e-9);
}

// Red if a day's end were missed, a cut made twice, or an empty window left with no piece.
#[test]
fn a_window_is_cut_at_each_midnight_and_where_it_begins() {
    let day = DAY_S;
    assert_eq!(
        cuts((0.5 * day, 0.75 * day), 0.0),
        [(0.5 * day, 0.75 * day)]
    );
    assert_eq!(
        cuts((0.5 * day, 3.0 * day), 1.5 * day),
        [
            (0.5 * day, day),
            (day, 1.5 * day),
            (1.5 * day, 2.0 * day),
            (2.0 * day, 3.0 * day)
        ]
    );
    assert_eq!(cuts((day, 1.5 * day), day), [(day, 1.5 * day)]);
    assert_eq!(cuts((day, day), day), [(day, day)]);
}
