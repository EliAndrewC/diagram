use serde_json::{json, Value};

use super::{by_word, cli, concurrency, counts, lines, pieces, read, render, tally, Logs};
use crate::measure::events::ts;

fn at(s: &str) -> f64 {
    ts(s).unwrap()
}

fn jl(rows: &[Value]) -> String {
    rows.iter().map(|r| format!("{r}\n")).collect()
}

const A: &str = "aaaa";
const B: &str = "bbbb";
const C: &str = "cccc";
const H: &str = "hhhh";

/// A day: origin until 02:00, staged after; one origin hand-in (C) landed by lane-1; two staged hand-ins (A landed through develop
/// and main, B moved to develop, not yet on main); a held change H whose hold ended two batches and was landed later.
fn day() -> Logs {
    let lane = jl(&[
        json!({"utc":"2026-11-29T00:30:00Z","event":"batch","batch":"lane-1","changes":[C]}),
        json!({"utc":"2026-11-29T00:40:00Z","event":"push","batch":"lane-1","set":["cc"],"code":2,"failed":true}),
        json!({"utc":"2026-11-29T00:50:00Z","event":"push","batch":"lane-1","set":["cc"],"code":0}),
        json!({"utc":"2026-11-29T01:00:00Z","event":"eject","batch":"lane-1","why":"conflict"}),
        json!({"utc":"2026-11-29T01:10:00Z","event":"eject","batch":"lane-1","why":"red"}),
        json!({"utc":"2026-11-29T02:00:00Z","event":"knob","knob":"hand-in-base","from":"origin","to":"staged"}),
        json!({"utc":"2026-11-29T02:20:00Z","event":"snapshot","tier":"check","id":"check-1","changes":[A]}),
        json!({"utc":"2026-11-29T02:25:00Z","event":"moved","tier":"check","id":"check-1"}),
        json!({"utc":"2026-11-29T02:30:00Z","event":"snapshot","tier":"check","id":"check-2","changes":[A, B]}),
        json!({"utc":"2026-11-29T02:40:00Z","event":"moved","tier":"check","id":"check-2"}),
        json!({"utc":"2026-11-29T02:45:00Z","event":"batch","batch":"snap-1","mode":"snapshot","changes":[A]}),
        json!({"utc":"2026-11-29T02:55:00Z","event":"push","batch":"snap-1","code":0}),
        json!({"utc":"2026-11-29T03:00:00Z","event":"eject","batch":"snap-1","why":"with"}),
        json!({"utc":"2026-11-29T03:05:00Z","event":"built-on-refused","tree":"t1","became":"a conflict"}),
        json!({"utc":"2026-11-29T03:10:00Z","event":"landed","batch":"snap-2","landed":[],"hold":{"rows":["r"],"held":[H]}}),
        json!({"utc":"2026-11-29T03:11:00Z","event":"owed","batch":"snap-2","line":"held"}),
        json!({"utc":"2026-11-29T03:20:00Z","event":"landed","batch":"snap-3","landed":[],"hold":{"rows":["r"],"held":[H]}}),
        json!({"utc":"2026-11-29T03:30:00Z","event":"batch","batch":"snap-4","mode":"snapshot","changes":[H]}),
        json!({"utc":"2026-11-29T03:41:00Z","event":"push","batch":"snap-4","code":0}),
    ]);
    let pool = jl(&[
        json!({"utc":"2026-11-29T00:00:00Z","event":"take","tree":"/c/t1","detail":"464 T01"}),
        json!({"utc":"2026-11-29T00:20:00Z","event":"done","tree":"/c/t1","detail":"464 T01","commit":C,"handed_in":true,"base":"origin"}),
        json!({"utc":"2026-11-29T00:21:00Z","event":"done","tree":"/c/t1","detail":"464 T01","commit":"half","handed_in":true,"base":"start"}),
        json!({"utc":"2026-11-29T00:22:00Z","event":"done","tree":"/c/t1","detail":"464 T01","commit":"old","handed_in":true}),
        json!({"utc":"2026-11-29T01:00:00Z","event":"release","tree":"/c/t1","detail":"464 T01"}),
        json!({"utc":"2026-11-29T01:30:00Z","event":"hand-in-conflict","tree":"/c/t2","detail":"464 T02"}),
        json!({"utc":"2026-11-29T02:10:00Z","event":"done","tree":"/c/t1","detail":"464 T03","commit":A,"handed_in":true,"base":"staged"}),
        json!({"utc":"2026-11-29T02:15:00Z","event":"done","tree":"/c/t1","detail":"464 T05","commit":B,"handed_in":true,"base":"staged"}),
        json!({"utc":"2026-11-29T02:16:00Z","event":"done","tree":"/c/t1","detail":"464 T06","commit":"unhanded"}),
    ]);
    let repairs = jl(&[
        json!({"utc":"2026-11-29T03:00:00Z","repair":"r1","kind":"integrate","why":"main"}),
        json!({"utc":"2026-11-29T01:00:00Z","repair":"r0","kind":"integrate","why":"main"}),
    ]);
    Logs {
        lane: lines(&lane),
        pool: lines(&pool),
        pool_text: pool,
        repairs: lines(&repairs),
        load: vec![
            (at("2026-11-29T00:10:00Z"), 1.0),
            (at("2026-11-29T00:20:00Z"), 3.0),
            (at("2026-11-29T02:30:00Z"), 5.0),
        ],
    }
}

fn window() -> (f64, f64) {
    (at("2026-11-29T00:00:00Z"), at("2026-11-29T04:00:00Z"))
}

#[test]
fn the_window_is_cut_at_each_knob_line_and_its_first_piece_is_what_the_first_knob_moved_from() {
    let l = day();
    let p = pieces(&l.lane, window());
    assert_eq!(p.len(), 2);
    assert_eq!(
        (p[0].0.as_str(), p[0].2),
        ("origin", at("2026-11-29T02:00:00Z"))
    );
    assert_eq!(
        (p[1].0.as_str(), p[1].1),
        ("staged", at("2026-11-29T02:00:00Z"))
    );
    // a window after the knob is the setting it set; a log with no knob is origin's
    assert_eq!(
        pieces(
            &l.lane,
            (at("2026-11-29T03:00:00Z"), at("2026-11-29T04:00:00Z"))
        )[0]
        .0,
        "staged"
    );
    assert_eq!(pieces(&[], window())[0].0, "origin");
    // a knob at the window's very start cuts no empty piece
    assert_eq!(
        pieces(
            &l.lane,
            (at("2026-11-29T02:00:00Z"), at("2026-11-29T03:00:00Z"))
        )
        .len(),
        1
    );
}

#[test]
fn the_staged_counts_read_the_hand_ins_through_develop_to_main() {
    let l = day();
    let staged = [(at("2026-11-29T02:00:00Z"), at("2026-11-29T04:00:00Z"))];
    let c = counts(&l, "staged", &staged);
    // A: 02:10 -> moved 02:25 (check-1 holds it) -> pushed 02:55; B: 02:15 -> moved 02:40, not landed
    assert_eq!(c.to_develop.minutes, vec![15.0, 25.0]);
    assert_eq!((c.to_main.minutes.clone(), c.to_main.open), (vec![30.0], 1));
    assert_eq!(
        (c.hand_in_to_main.minutes.clone(), c.hand_in_to_main.open),
        (vec![45.0], 1)
    );
    assert_eq!(
        c.returned,
        vec!["with".to_owned(), "integrate main".to_owned()]
    );
    assert_eq!(c.built_on, vec!["a conflict".to_owned()]);
    // the hold's first batch alone: its owed line 03:11 to the held change's push 03:41
    assert_eq!(c.hold.minutes, vec![30.0]);
    assert!(c.conflicts_in.is_empty());
}

#[test]
fn the_origin_counts_read_its_own_hand_ins_and_returned_conflicts() {
    let l = day();
    let origin = [(at("2026-11-29T00:00:00Z"), at("2026-11-29T02:00:00Z"))];
    let c = counts(&l, "origin", &origin);
    // C pushed at 00:50 (the failed push passed over); a build half's left out; one with no base is origin's, not landed
    assert_eq!(
        (c.hand_in_to_main.minutes.clone(), c.hand_in_to_main.open),
        (vec![30.0], 1)
    );
    assert!(c.to_develop.minutes.is_empty() && c.to_main.minutes.is_empty());
    assert_eq!(c.returned, vec!["conflict".to_owned()]);
    assert_eq!(c.conflicts_in, vec!["464 T02".to_owned()]);
    assert_eq!(c.hold.said(), "0");
}

#[test]
fn a_hold_with_no_owed_line_and_an_integrate_entry_ends_there() {
    let mut l = day();
    l.lane
        .retain(|(_, v)| v["event"] != "owed" && v["batch"] != "snap-4");
    l.repairs.push((
        at("2026-11-29T03:30:00Z"),
        json!({"kind":"integrate","why":"hold","held":[H]}),
    ));
    let c = counts(&l, "staged", &[window()]);
    assert_eq!(c.hold.minutes, vec![20.0]);
    // a hold landed with no held change is no count
    l.lane.push((
        at("2026-11-29T03:50:00Z"),
        json!({"event":"landed","batch":"x","hold":{"held":[]}}),
    ));
    assert_eq!(counts(&l, "staged", &[window()]).hold.minutes.len(), 1);
}

#[test]
fn each_column_is_headed_by_its_trees_held_and_its_median_load() {
    let l = day();
    let (h, trees, load, n) = concurrency(
        &l,
        &[(at("2026-11-29T00:00:00Z"), at("2026-11-29T02:00:00Z"))],
    );
    assert!((h - 2.0).abs() < 1e-9);
    // t1 held 00:00 to 01:00 of two hours
    assert!((trees - 0.5).abs() < 1e-9);
    assert_eq!((load, n), (Some(2.0), 2));
    assert_eq!(concurrency(&l, &[]).2, None);
    let one = concurrency(
        &l,
        &[(at("2026-11-29T02:00:00Z"), at("2026-11-29T03:00:00Z"))],
    );
    assert_eq!(one.2, Some(5.0));
}

/// Every line of `want` is in `text`: a missing one names itself and the report.
fn has(text: &str, want: &[&str]) {
    let missing: Vec<&&str> = want.iter().filter(|w| !text.contains(**w)).collect();
    assert_eq!(missing, Vec::<&&str>::new(), "{text}");
}

#[test]
fn the_report_prints_a_column_a_setting_and_names_what_other_commands_count() {
    has(
        &render(&day(), window()),
        &[
            "| count | staged: 2.0 h, 0.00 trees held, median load 5.00 (1 samples) | origin: 2.0 h, 0.50 trees held",
            "| hand-in to develop | 2, median 20.0 min, total 40.0 min | - |",
            "| develop to main | 1, median 30.0 min, total 30.0 min (1 open) | - |",
            "UNTIL=2026-11-29T02:00:00Z`'s cross-blocking row",
            "| conflicts met at hand-in | 0 | 1 (464 T02) |",
            "| conflicts returned later | 2 (with 1, integrate main 1) | 1 (conflict 1) |",
            "| 1 (a conflict 1) | 0 (none by construction",
            "make tier-findings",
        ],
    );
    // a setting with no piece of the window: no hours, no samples, its cross-blocking cell "-"
    let late = (at("2026-11-29T03:00:00Z"), at("2026-11-29T04:00:00Z"));
    has(
        &render(&day(), late),
        &[
            "origin: 0.0 h, 0.00 trees held, median load - (no samples)",
            "| - |",
        ],
    );
}

#[test]
fn the_helpers_name_their_parts() {
    assert_eq!(tally(0, &[]), "0");
    assert_eq!(
        by_word(&["a".into(), "b".into(), "a".into()]),
        vec!["a 2", "b 1"]
    );
    let mut s = super::Span::default();
    assert_eq!(s.said(), "0");
    s.open = 2;
    assert_eq!(s.said(), "0 (2 open)");
    s.minutes = vec![3.0, 1.0, 2.0];
    assert_eq!(s.said(), "3, median 2.0 min, total 6.0 min (2 open)");
}

#[test]
fn the_command_reads_the_common_directory_and_refuses_a_bad_window() {
    let dir = crate::checks::scratch("tier-counts");
    std::fs::create_dir_all(dir.join("l7r-lane")).unwrap();
    std::fs::create_dir_all(dir.join(crate::measure::sampler::DIR)).unwrap();
    std::fs::write(
        dir.join("l7r-lane/lane.jsonl"),
        "torn\n{\"utc\":\"2026-11-29T00:00:00Z\",\"event\":\"x\"}\n",
    )
    .unwrap();
    std::fs::write(
        dir.join(crate::measure::sampler::DIR)
            .join(crate::measure::sampler::FILE),
        "{\"utc\":\"2026-11-29T00:10:00Z\",\"load1\":4.0}\n{\"utc\":\"2026-11-29T00:11:00Z\"}\n",
    )
    .unwrap();
    assert_eq!(read(&dir).load.len(), 1);
    assert_eq!(read(&dir).lane.len(), 1);
    let there = dir.display().to_string();
    let now = at("2026-11-29T01:00:00Z");
    let ask = |words: &[&str]| {
        cli(
            &words.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(),
            &dir,
            now,
        )
    };
    let r = ask(&["--common", &there, "--since", "2h"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.contains("median load 4.00"), "{}", r.stdout);
    assert_eq!(
        ask(&[
            "--common",
            &there,
            "--since",
            "2026-11-29T00:00:00Z",
            "--until",
            "2026-11-29T00:30:00Z"
        ])
        .code,
        0
    );
    assert_eq!(
        ask(&[
            "--common",
            &there,
            "--since",
            "1h",
            "--until",
            "2026-11-28T00:00:00Z"
        ])
        .code,
        1
    );
    assert_eq!(ask(&["--common", &there, "--since", "xh"]).code, 1);
    assert_eq!(ask(&["--nope"]).code, 2);
    // with no --common the tree's own git directory is read: a scratch tree has none, so an empty report
    assert_eq!(ask(&["--since", "1h"]).code, 0);
}
