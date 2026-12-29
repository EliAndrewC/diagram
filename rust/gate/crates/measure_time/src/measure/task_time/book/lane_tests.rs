// The lane's batch runs, read from its log, their tree's lines tagged and booked on the landings' side.

use serde_json::json;

use super::super::super::events::{get, or_s, ts, Event};
use super::lane::{book, key_of, of, own_rows, read, tag, union, LaneRun, LANE_GATE, TAG};
use super::tier::{is_tier, Attempt, Batch};
use super::Ledger;

fn t(hms: &str) -> f64 {
    ts(&format!("2026-11-29T{hms}Z")).unwrap()
}

fn phase(tree: &str, t0: &str, t1: &str) -> Event {
    json!({"ev": "Phase", "src": "rust", "step": "test", "t0": format!("2026-11-29T{t0}Z"), "t1": format!("2026-11-29T{t1}Z"),
        "make": "done", "clone": format!("/c/{tree}")})
    .as_object()
    .unwrap()
    .clone()
    .into()
}

fn run(batch: &str, n: u64, t0: &str, t1: &str) -> LaneRun {
    LaneRun {
        tree: "c-land".to_owned(),
        batch: batch.to_owned(),
        n,
        t0: t(t0),
        t1: t(t1),
    }
}

fn batch(tasks: &[&str], t0: &str) -> Batch {
    Batch {
        feature: "461-x".to_owned(),
        tasks: tasks.iter().map(|s| (*s).to_owned()).collect(),
        attempts: vec![Attempt {
            t0: t(t0),
            ..Attempt::default()
        }],
        carried: Vec::new(),
    }
}

#[test]
fn a_lane_logs_run_lines_are_read_their_span_back_from_their_end() {
    let text = [
        json!({"utc": "2026-11-29T09:12:10Z", "event": "run", "batch": "lane-13", "n": 1, "minutes": 13.1}).to_string(),
        // not a batch's run: the correctness tier's, a line with no minutes, and another event
        json!({"utc": "2026-11-29T09:12:10Z", "event": "run", "tier": "check", "minutes": 1.0}).to_string(),
        json!({"utc": "2026-11-29T09:12:10Z", "event": "run", "batch": "lane-13"}).to_string(),
        json!({"utc": "2026-11-29T09:12:10Z", "event": "landed", "batch": "lane-13", "minutes": 1.0}).to_string(),
        "{torn".to_owned(),
    ]
    .join("\n");
    let got = read(text.as_bytes(), "c-land");
    assert_eq!(got.len(), 1);
    assert_eq!((got[0].batch.as_str(), got[0].n), ("lane-13", 1));
    assert!((got[0].t1 - got[0].t0 - 786.0).abs() < 1e-6);
    // read from a clone's git directory, its tree `<clone>-land`; a base with no lane log reads none
    let d = std::env::temp_dir().join(format!("t100-lane-{}", std::process::id()));
    let clone = d.join("clone");
    std::fs::create_dir_all(clone.join(".git/karo-lane")).unwrap();
    std::fs::create_dir_all(d.join("other/.git")).unwrap();
    std::fs::write(clone.join(".git/karo-lane/lane.jsonl"), &text).unwrap();
    let runs = of(&[clone, d.join("other")]);
    std::fs::remove_dir_all(&d).unwrap();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].tree, "clone-land");
}

// In the worktree layout the lane's tree is `.worktrees/land`, and the lines from it are its runs'.
#[test]
fn the_lanes_tree_is_the_layouts_and_its_lines_are_tagged() {
    let d = crate::checks::scratch("t89-lane");
    let root = d.join("karo");
    std::fs::create_dir_all(root.join(".git/karo-lane")).unwrap();
    crate::layout_world::coordinator_of(&root);
    let line = json!({"utc": "2026-11-29T09:10:00Z", "event": "run", "batch": "lane-13", "n": 1, "minutes": 10.0});
    std::fs::write(root.join(".git/karo-lane/lane.jsonl"), line.to_string()).unwrap();
    let runs = of(&[root]);
    assert_eq!(runs[0].tree, "land");
    let mut aside = [phase("land", "09:01:00", "09:02:00")];
    tag(&mut aside, &runs);
    assert_eq!(get(&aside[0], TAG), json!("lane-13 1"));
}

// Red if a long run were missed behind shorter ones that ended before it, if the log's first run did not win where two hold a line, or
// if a line between two runs or after the last were tagged.
#[test]
fn a_line_is_the_first_run_s_of_the_log_that_holds_it() {
    let runs = [
        run("lane-3", 1, "09:40:00", "09:50:00"),
        run("lane-1", 1, "09:00:00", "09:45:00"),
        run("lane-2", 1, "09:10:00", "09:12:00"),
        run("lane-4", 1, "10:30:00", "10:31:00"),
    ];
    let tagged = |t0: &str| {
        let mut aside = [phase("c-land", t0, "11:00:00")];
        tag(&mut aside, &runs);
        or_s(&aside[0], TAG)
    };
    assert_eq!(tagged("09:05:00"), "lane-1 1");
    // held by two: the log's first, whichever ended first
    assert_eq!(tagged("09:11:00"), "lane-1 1");
    assert_eq!(tagged("09:42:00"), "lane-3 1");
    // between two runs, and after the last
    assert_eq!(tagged("10:00:00"), "");
    assert_eq!(tagged("10:40:00"), "");
}

#[test]
fn the_lanes_lines_are_tagged_by_tree_and_span_and_booked_as_minutes_of_their_batch() {
    let runs = [
        // a batch whose first attempt was a `make done`, then a `make land` re-run whose end line is a landing's
        run("lane-13", 1, "09:00:00", "09:10:00"),
        run("lane-13", 2, "09:20:00", "09:30:00"),
        // a batch no landing line names
        run("lane-21", 1, "10:00:00", "10:05:00"),
    ];
    let mut aside = vec![
        phase("c-land", "09:00:03", "09:05:00"),
        // nested: counted once
        phase("c-land", "09:01:00", "09:02:00"),
        // started a few seconds before its run's rounded start: still its
        phase("c-land", "08:59:57", "09:00:30"),
        phase("c-land", "09:20:00", "09:24:00"),
        phase("c-land", "10:00:00", "10:20:00"),
        // another tree's, and the lane tree's outside every run
        phase("c-t269", "09:01:00", "09:02:00"),
        phase("c-land", "09:15:00", "09:16:00"),
        json!({"ev": "Phase", "clone": "/c/c-land", "t0": "no time"})
            .as_object()
            .unwrap()
            .clone()
            .into(),
        json!({"ev": "BgEnd", "clone": "/c/c-land", "t0": "2026-11-29T09:01:00Z"})
            .as_object()
            .unwrap()
            .clone()
            .into(),
    ];
    tag(&mut aside, &runs);
    let tags: Vec<String> = aside.iter().map(|e| or_s(e, TAG)).collect();
    assert_eq!(
        tags,
        [
            "lane-13 1",
            "lane-13 1",
            "lane-13 1",
            "lane-13 2",
            "lane-21 1",
            "",
            "",
            "",
            ""
        ]
    );
    let landing = batch(&["T05", "T13"], "09:20:01");
    let batches = vec![landing.clone()];
    // the `make done` run takes its lane batch's landing; a batch with none its own key
    assert_eq!(key_of(&runs[0], &runs, &batches), landing.key());
    assert_eq!(key_of(&runs[1], &runs, &batches), landing.key());
    let own = key_of(&runs[2], &runs, &batches);
    assert_eq!(own, ("-".to_owned(), "second tier: lane-21".to_owned()));
    assert!(is_tier(&own));
    let mut l = Ledger::default();
    book(
        &mut l,
        &aside,
        &runs,
        &batches,
        (t("09:00:00"), t("10:10:00")),
    );
    let cell = |k: &(String, String)| l.cells[&(k.clone(), LANE_GATE.to_owned(), String::new())];
    // 09:00:00 (clipped) to 09:05:00, and 09:20 to 09:24
    assert!((cell(&landing.key()).min - 540.0).abs() < 1e-6);
    assert!(cell(&landing.key()).block.abs() < f64::EPSILON);
    // cut at the window's end
    assert!((cell(&own).min - 600.0).abs() < 1e-6);
    let rows = own_rows(&l);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, "lane-21");
    // a window holding no line books nothing
    let mut none = Ledger::default();
    book(
        &mut none,
        &aside,
        &runs,
        &batches,
        (t("11:00:00"), t("12:00:00")),
    );
    assert!(none.cells.is_empty());
}

#[test]
fn own_rows_sum_a_batchs_cells_and_leave_a_landings_key_and_other_keys_alone() {
    let mut l = Ledger::default();
    let mut put = |k: (&str, &str), cat: &str, min: f64| {
        l.cells.insert(
            (
                (k.0.to_owned(), k.1.to_owned()),
                cat.to_owned(),
                String::new(),
            ),
            super::Cell {
                min,
                block: 1.0,
                ..super::Cell::default()
            },
        );
    };
    put(("-", "second tier: lane-9"), LANE_GATE, 60.0);
    put(("-", "second tier: lane-9"), "tests", 30.0);
    put(("-", "second tier: lane-2"), LANE_GATE, 6.0);
    put(("461-x", "second tier: T05"), LANE_GATE, 6.0);
    put(("-", "-"), "tests", 6.0);
    let rows = own_rows(&l);
    let names: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
    assert_eq!(names, ["lane-2", "lane-9"]);
    assert!((rows[1].1.min - 90.0).abs() < 1e-6);
    assert!((rows[1].1.block - 2.0).abs() < 1e-6);
    assert!((union(vec![(5.0, 1.0), (0.0, 2.0), (1.0, 3.0), (4.0, 5.0)]) - 4.0).abs() < 1e-6);
}

#[test]
fn a_run_no_line_is_tagged_for_and_a_line_of_another_tree_book_nothing() {
    // a run whose tag no line carries is passed over, and a line that carries a run's tag from another tree is still not that
    // run's
    let runs = [
        run("lane-21", 1, "10:00:00", "10:05:00"),
        run("lane-22", 1, "11:00:00", "11:05:00"),
    ];
    let mut stray = phase("c-t269", "10:00:00", "10:04:00");
    stray.insert(TAG, &json!("lane-21 1"));
    let mut l = Ledger::default();
    book(&mut l, &[stray], &runs, &[], (t("09:00:00"), t("12:00:00")));
    assert!(l.cells.is_empty());
}

// The runner's `move` lines, read from a lane log and counted by move inside the window; with none inside, no line.
#[test]
fn the_lane_s_own_moves_are_counted_by_move_inside_the_window() {
    use super::lane::{moves_in, moves_line, moves_of};
    let text = [
        json!({"utc": "2026-11-29T10:00:00Z", "event": "move", "move": "moot", "repair": "r1"}),
        json!({"utc": "2026-11-29T11:00:00Z", "event": "move", "move": "moot", "repair": "r2"}),
        json!({"utc": "2026-11-29T11:30:00Z", "event": "move", "move": "brief"}),
        json!({"utc": "2026-11-29T12:00:00Z", "event": "run", "batch": "lane-1", "minutes": 1.0}),
        json!({"utc": "2026-11-29T23:00:00Z", "event": "move", "move": "moot"}),
        json!({"event": "move", "move": "moot"}),
    ]
    .iter()
    .fold(String::new(), |t, l| t + &l.to_string() + "\n");
    let moves = moves_in(text.as_bytes());
    assert_eq!(moves.len(), 4);
    let mut out = String::new();
    moves_line(&mut out, &moves, (t("09:00:00"), t("12:00:00")));
    assert_eq!(
        out,
        "\nThe lane's own moves, made by its runner in place of waking the session (468 T77): 3 - 1 brief, 2 moot.\n"
    );
    let mut none = String::new();
    moves_line(&mut none, &moves, (t("13:00:00"), t("14:00:00")));
    assert!(none.is_empty());
    // read from each git directory once, a base with no lane log none
    let dir = karo_os::tempdir::TempDir::new("t77-moves");
    let git = dir.path().join(".git");
    std::fs::create_dir_all(git.join("karo-lane")).unwrap();
    std::fs::write(git.join("karo-lane/lane.jsonl"), &text).unwrap();
    let bare = karo_os::tempdir::TempDir::new("t77-none");
    let bases = [
        dir.path().to_path_buf(),
        dir.path().to_path_buf(),
        bare.path().to_path_buf(),
    ];
    assert_eq!(moves_of(&bases).len(), 4);
}

#[test]
fn a_lane_runs_slot_waits_are_booked_as_waiting_on_a_build_slot_the_rest_its_gate() {
    use super::super::super::where_time::columns::SLOT_WAIT;
    // a wait inside the gate's span is the slot's, not the gate's, as a session's own run books it
    let runs = [run("lane-21", 1, "10:00:00", "10:05:00")];
    let mut lines = vec![
        phase("c-land", "10:00:00", "10:04:00"),
        phase("c-land", "10:01:00", "10:02:00"),
    ];
    lines[1].insert("step", &json!("slot-wait"));
    for p in &mut lines {
        p.insert(TAG, &json!("lane-21 1"));
    }
    let mut l = Ledger::default();
    book(&mut l, &lines, &runs, &[], (t("09:00:00"), t("12:00:00")));
    let key = ("-".to_owned(), "second tier: lane-21".to_owned());
    let gate = l.cells[&(key.clone(), LANE_GATE.to_owned(), String::new())];
    let waits = l.cells[&(key, SLOT_WAIT.to_owned(), String::new())];
    assert!((gate.min - 180.0).abs() < 1e-6, "{}", gate.min);
    assert!((waits.min - 60.0).abs() < 1e-6, "{}", waits.min);
    assert!(is_tier(&(
        "-".to_owned(),
        "second tier: lane-21".to_owned()
    )));
}
