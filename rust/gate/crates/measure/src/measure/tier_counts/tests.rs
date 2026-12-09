use std::fmt::Write as _;

use serde_json::{json, Value};

use super::{by_word, cli, concurrency, counts, lines, pieces, reached, read, render, tally, Logs};
use crate::measure::events::ts;
use crate::measure::task_time::cross::Cross;

fn at(s: &str) -> f64 {
    ts(s).unwrap()
}

fn jl(rows: &[Value]) -> String {
    rows.iter().fold(String::new(), |mut out, r| {
        let _ = writeln!(out, "{r}");
        out
    })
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
        main: std::collections::BTreeMap::new(),
        // the cross-blocking figure of each piece (464 T14): origin 00:00 to 02:00, staged 02:00 to 04:00
        waited: vec![
            (
                at("2026-11-29T00:00:00Z"),
                at("2026-11-29T02:00:00Z"),
                // the count each ran at (461 T189): the origin piece's logged, the staged piece's the knob's
                Cross {
                    ran: vec![(3, true, 7200.0)],
                    ..cross(300.0, 120.0, 1)
                },
            ),
            (
                at("2026-11-29T02:00:00Z"),
                at("2026-11-29T04:00:00Z"),
                Cross {
                    ran: vec![(4, false, 7200.0)],
                    ..cross(90.0, 0.0, 0)
                },
            ),
        ],
        waited_why: String::new(),
        load: vec![
            (at("2026-11-29T00:10:00Z"), 1.0),
            (at("2026-11-29T00:20:00Z"), 3.0),
            (at("2026-11-29T02:30:00Z"), 5.0),
        ],
    }
}

/// A cross-blocking figure: its free-tree and refused-handout seconds, the larger counted once a second.
fn cross(idle: f64, refused: f64, n_refused: usize) -> Cross {
    Cross {
        idle,
        refused,
        n_refused,
        both: idle.max(refused),
        ..Cross::default()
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
    // a hand-in line naming no task is no hand-in the lane's state reads: only a batch's push could land it, and none holds it
    let mut l = day();
    let bare = json!({"utc":"2026-11-29T00:25:00Z","event":"done","commit":"dddd","handed_in":true,"base":"origin"});
    l.pool.push((at("2026-11-29T00:25:00Z"), bare));
    let c = counts(&l, "origin", &origin);
    assert_eq!(
        (c.hand_in_to_main.minutes.clone(), c.hand_in_to_main.open),
        (vec![30.0], 2)
    );
}

/// Origin hand-ins landed outside a batch's green push (464 T13): D by a `landed` line after a push that exited 2; E superseded by
/// E2 (a later hand-in of its task), which reached main by hand; F reached main and was ejected; G superseded by an open G2.
fn off_the_lane() -> Logs {
    let lane = jl(&[
        json!({"utc":"2026-11-29T00:20:00Z","event":"batch","batch":"lane-2","changes":["dddddddd"]}),
        json!({"utc":"2026-11-29T00:40:00Z","event":"push","batch":"lane-2","set":["dddddddd"],"code":2}),
        json!({"utc":"2026-11-29T00:45:00Z","event":"landed","batch":"lane-2","landed":["dddddddd"],"ejected":[]}),
        json!({"utc":"2026-11-29T00:50:00Z","event":"eject","batch":"lane-3","change":"ffffffff","why":"red"}),
    ]);
    let done = |utc: &str, task: &str, sha: &str| json!({"utc":utc,"event":"done","tree":"/c/t1","detail":format!("464 {task}"),"commit":sha,"handed_in":true,"base":"origin"});
    let pool = jl(&[
        done("2026-11-29T00:05:00Z", "T07", "dddddddd"),
        done("2026-11-29T00:10:00Z", "T08", "eeeeeeee"),
        done("2026-11-29T00:12:00Z", "T09", "ffffffff"),
        done("2026-11-29T00:14:00Z", "T10", "gggggggg"),
        done("2026-11-29T00:15:00Z", "T08,T11", "e2e2e2e2"),
        done("2026-11-29T00:16:00Z", "T10", "g2g2g2g2"),
    ]);
    Logs {
        lane: lines(&lane),
        pool: lines(&pool),
        pool_text: pool,
        ..Logs::default()
    }
}

#[test]
fn a_hand_in_landed_by_a_landed_line_or_superseded_reads_landed() {
    let l = off_the_lane();
    let c = counts(&l, "origin", &[window()]);
    // D: 00:05 -> its landed line 00:45 (the push exited 2); E, F, E2, G, G2 open with nothing on main
    assert_eq!(
        (c.hand_in_to_main.minutes.clone(), c.hand_in_to_main.open),
        (vec![40.0], 5)
    );
}

#[test]
fn a_hand_in_on_main_by_hand_reads_landed_and_its_superseded_one_with_it_but_an_ejected_one_does_not(
) {
    let mut l = off_the_lane();
    l.main.insert("e2e2e2e2".into(), at("2026-11-29T00:35:00Z"));
    l.main.insert("ffffffff".into(), at("2026-11-29T00:30:00Z"));
    let c = counts(&l, "origin", &[window()]);
    // D 40; E 00:10 -> E2's hand landing 00:35, 25; E2 00:15 -> 20; F ejected after main held it, open; G and G2 open
    let mut m = c.hand_in_to_main.minutes.clone();
    m.sort_by(f64::total_cmp);
    assert_eq!((m, c.hand_in_to_main.open), (vec![20.0, 25.0, 40.0], 3));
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
            // the cross-blocking figure computed, not a command named (464 T14)
            "| tasks that waited on a landing | 1.5 min (a free tree during a landing 1.5 min; a handout refused uncarried 0.0 min, 0 refused; \
             builder places 4 unlogged for 120.0 min) | 5.0 min (a free tree during a landing 5.0 min; a handout refused uncarried 2.0 min, \
             1 refused; builder places 3 for 120.0 min) |",
            "| conflicts met at hand-in | 0 | 1 (464 T02) |",
            "| conflicts returned later | 2 (with 1, integrate main 1) | 1 (conflict 1) |",
            "| 1 (a conflict 1) | 0 (none by construction",
            "make tier-findings",
        ],
    );
    // a figure not read says why, and a piece with no figure is named
    let mut torn = day();
    torn.waited_why = "a torn line".to_owned();
    has(
        &render(&torn, window()),
        &["| not read (a torn line) | not read (a torn line) |"],
    );
    torn.waited_why.clear();
    torn.waited.pop();
    has(
        &render(&torn, window()),
        &["| not read (no figure for 2026-11-29T02:00:00Z to 2026-11-29T04:00:00Z) | 5.0 min"],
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
            &dir.join("home"),
            now,
        )
    };
    let r = ask(&["--common", &there, "--since", "2h"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.contains("median load 4.00"), "{}", r.stdout);
    // no event log, no transcript: the figure read, and nothing waited
    assert!(
        r.stdout
            .contains("| tasks that waited on a landing | - | 0.0 min ("),
        "{}",
        r.stdout
    );
    assert_eq!(ask(&["--common", &there, "--back", "2d"]).code, 1);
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
    // an event log the reader cannot read: the cross-blocking cell says why, and the report still prints
    std::fs::create_dir_all(dir.join(".git/l7r-events/unreadable.jsonl")).unwrap();
    crate::layout_world::coordinator_of(&dir);
    let r = ask(&["--common", &there, "--since", "2h"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let why = "| tasks that waited on a landing | - | not read (";
    assert!(r.stdout.contains(why), "{}", r.stdout);
}

/// `git -C dir <args>` at the time `when` (its author, committer and reflog time), its stdout.
fn git_at(dir: &std::path::Path, when: &str, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=a",
            "-c",
            "user.email=a@b",
            "-c",
            "core.logAllRefUpdates=always",
        ])
        .args(args)
        .env("GIT_AUTHOR_DATE", when)
        .env("GIT_COMMITTER_DATE", when)
        .output()
        .unwrap();
    assert!(out.status.success(), "{args:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

#[test]
fn origin_mains_reflog_says_when_it_first_held_each_hand_in() {
    let dir = crate::checks::scratch("tier-counts-reached");
    let run_git = |when: &str, args: &[&str]| git_at(&dir, when, args);
    run_git("2026-11-28T23:00:00Z", &["init", "-q", "-b", "main"]);
    let commit = |when: &str, msg: &str| {
        run_git(when, &["commit", "-q", "--allow-empty", "-m", msg]);
        run_git(when, &["rev-parse", "HEAD"])
    };
    let base = commit("2026-11-28T23:00:00Z", "base");
    run_git(
        "2026-11-28T23:01:00Z",
        &["update-ref", "refs/remotes/origin/main", &base],
    );
    let a = commit("2026-11-29T00:05:00Z", "a");
    let b = commit("2026-11-29T00:06:00Z", "b");
    // the session's carry of d: a cherry-pick keeps its author time and subject, not its sha
    run_git(
        "2026-11-29T00:07:00Z",
        &["checkout", "-q", "-b", "side", &base],
    );
    let d = commit("2026-11-29T00:07:00Z", "d");
    let c = commit("2026-11-29T00:08:00Z", "c, never on main");
    run_git("2026-11-29T00:09:00Z", &["checkout", "-q", "main"]);
    run_git(
        "2026-11-29T00:20:00Z",
        &["update-ref", "refs/remotes/origin/main", &a],
    );
    run_git(
        "2026-11-29T00:30:00Z",
        &["update-ref", "refs/remotes/origin/main", &b],
    );
    run_git(
        "2026-11-29T00:40:00Z",
        &["cherry-pick", "--allow-empty", &d],
    );
    let carried = run_git("2026-11-29T00:40:00Z", &["rev-parse", "HEAD"]);
    run_git(
        "2026-11-29T00:50:00Z",
        &["update-ref", "refs/remotes/origin/main", &carried],
    );
    // a later move of main, once every hand-in is found, is never read
    let later = commit("2026-11-29T01:00:00Z", "e");
    run_git(
        "2026-11-29T01:00:00Z",
        &["update-ref", "refs/remotes/origin/main", &later],
    );
    let done = |utc: &str, sha: &str| json!({"utc":utc,"event":"done","detail":"464 T01","commit":sha,"handed_in":true});
    let pool = lines(&jl(&[
        done("2026-11-28T23:30:00Z", &base),
        done("2026-11-29T00:10:00Z", &a[..10]),
        done("2026-11-29T00:10:00Z", &b),
        done("2026-11-29T00:10:00Z", &c),
        done("2026-11-29T00:10:00Z", &d),
        json!({"utc":"2026-11-29T00:11:00Z","event":"done","commit":"not handed in"}),
    ]));
    let git_dir = dir.join(".git");
    let got = reached(&git_dir, &pool, at("2026-11-29T00:00:00Z"));
    let want: std::collections::BTreeMap<String, f64> = [
        (a[..10].to_owned(), at("2026-11-29T00:20:00Z")),
        (b, at("2026-11-29T00:30:00Z")),
        (d, at("2026-11-29T00:50:00Z")),
    ]
    .into_iter()
    .collect();
    assert_eq!(got, want);
    // a reflog that starts inside the window reads its first entry's whole history; no hand-in in the window, nothing asked
    let early = reached(&git_dir, &pool, at("2026-11-28T22:00:00Z"));
    assert_eq!(early.get(&base), Some(&at("2026-11-28T23:01:00Z")));
    assert!(reached(&git_dir, &pool, at("2026-11-30T00:00:00Z")).is_empty());
}

#[test]
fn the_handouts_main_merge_refusals_are_counted_as_episodes_from_the_first_refusal_to_the_handout_past_it(
) {
    // 468 T221: two refusals then a handout past them (one episode, 30 min, origin); a lone end with no refusal before it is no
    // episode; a refusal with no end yet is open, read in the column its first refusal falls in (staged)
    let pool = jl(&[
        json!({"utc":"2026-11-29T00:05:00Z","event":"base-cleared","tree":"/c/t1","detail":"468 T01"}),
        json!({"utc":"2026-11-29T00:10:00Z","event":"base-refused","tree":"/c/t1","detail":"468 T01","stops":"Makefile"}),
        json!({"utc":"2026-11-29T00:20:00Z","event":"base-refused","tree":"/c/t1","detail":"468 T02","stops":"Makefile"}),
        json!({"utc":"2026-11-29T00:40:00Z","event":"base-cleared","tree":"/c/t1","detail":"468 T02"}),
        json!({"utc":"2026-11-29T02:30:00Z","event":"base-refused","tree":"/c/t1","detail":"468 T03","stops":"a.md"}),
    ]);
    let logs = Logs {
        lane: day().lane,
        pool: lines(&pool),
        pool_text: pool,
        ..Logs::default()
    };
    let origin = counts(
        &logs,
        "origin",
        &[(at("2026-11-29T00:00:00Z"), at("2026-11-29T02:00:00Z"))],
    );
    assert_eq!(
        (
            origin.main_blocked.minutes.clone(),
            origin.main_blocked.open,
            origin.main_refusals
        ),
        (vec![30.0], 0, 2)
    );
    let staged = counts(
        &logs,
        "staged",
        &[(at("2026-11-29T02:00:00Z"), at("2026-11-29T04:00:00Z"))],
    );
    assert_eq!(
        (
            staged.main_blocked.minutes.clone(),
            staged.main_blocked.open,
            staged.main_refusals
        ),
        (vec![], 1, 1)
    );
    let text = render(&logs, window());
    has(
        &text,
        &["| handouts refused on main not merging onto develop (episodes) | 0 (1 open); 1 refusal(s) | 1, median 30.0 min, total 30.0 min; 2 refusal(s) |"],
    );
}

/// 477 T297: a column reads the lane's log about once, not once a hand-in. Over 2026-12-02T12Z to 12-09T12Z its 939 staged hand-ins
/// each read the 19,930-line log again and again - the correctness tier's `moved` line and the snapshots holding it, the batch and its
/// push, the `landed` lines - 42 s of the report's 90 s once the tie was mended. Here 100 hand-ins each moved, batched and pushed: the
/// same figures, read in at most four lines' reads a lane line.
#[test]
fn a_column_reads_the_lane_about_once() {
    let when = |i: usize, s: u32| format!("2026-11-29T{:02}:{:02}:{s:02}Z", 2 + i / 60, i % 60);
    let sha = |i: usize| format!("{i:08x}");
    let mut lane = Vec::new();
    let mut pool = Vec::new();
    for i in 0..100 {
        pool.push(json!({"utc":when(i, 0),"event":"done","tree":"/c/t1","detail":format!("464 T{i}"),"commit":sha(i),
            "handed_in":true,"base":"staged"}));
        lane.push(json!({"utc":when(i, 10),"event":"snapshot","tier":"check","id":format!("check-{i}"),"changes":[sha(i)]}));
        lane.push(
            json!({"utc":when(i, 20),"event":"moved","tier":"check","id":format!("check-{i}")}),
        );
        lane.push(json!({"utc":when(i, 30),"event":"batch","batch":format!("snap-{i}"),"changes":[sha(i)]}));
        lane.push(json!({"utc":when(i, 50),"event":"push","batch":format!("snap-{i}"),"code":0}));
    }
    let (lane, pool) = (jl(&lane), jl(&pool));
    let l = Logs {
        lane: lines(&lane),
        pool: lines(&pool),
        pool_text: pool,
        ..Logs::default()
    };
    super::counts::READ.set(0);
    let c = counts(&l, "staged", &[window()]);
    assert_eq!(c.to_develop.minutes.len(), 100);
    assert!(c
        .to_develop
        .minutes
        .iter()
        .all(|m| (m - 20.0 / 60.0).abs() < 1e-9));
    assert!(c
        .hand_in_to_main
        .minutes
        .iter()
        .all(|m| (m - 50.0 / 60.0).abs() < 1e-9));
    assert_eq!(
        (c.hand_in_to_main.minutes.len(), c.hand_in_to_main.open),
        (100, 0)
    );
    let read = super::counts::READ.get();
    assert!(
        read <= 4 * l.lane.len(),
        "{read} lane lines read for a {}-line log",
        l.lane.len()
    );
}
