// `make tasks-landed`: each kind counted by itself, and how far a figure moves from hour to hour where no setting did.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};
use karo_os::iso::epoch;

use super::{cli, hour_to_hour};
use crate::checks::scratch;
use crate::measure::how_sure::known::Figure;
use crate::measure::how_sure::pool::{HandIn, Kind};
use crate::measure::how_sure::sums::num;
use crate::Reply;

const NOW: &str = "2026-12-26T06:00:00Z";

fn ask(root: &Path, words: &[&str]) -> Reply {
    let mut args = vec!["--root".to_owned(), root.display().to_string()];
    args.extend(words.iter().map(|w| (*w).to_owned()));
    cli(&args, epoch(NOW))
}

// Asserts SETTING_CHANGED_WITHOUT_TASK.judged_by_kind.
#[test]
fn each_kind_is_counted_by_itself_and_a_session_on_a_pages_tree_is_no_task() {
    let root = scratch("tasks-landed");
    git(&root, &["init", "-q"]);
    put(&root, "a.rs", "fn a() {}\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "compiled"]);
    let sha = git(&root, &["rev-parse", "HEAD"]).trim().to_owned();
    let line = |utc: &str, event: &str, commit: &str| {
        format!("{{\"utc\":\"2026-12-26T{utc}Z\",\"event\":\"{event}\",\"tree\":\"b1\",\"commit\":\"{commit}\"}}\n")
    };
    put(
        &root,
        ".git/builder-pool.log",
        &[
            line("04:00:00", "take", ""),
            line("04:40:00", "done", &sha),
            line("04:41:00", "take", ""),
            line(
                "04:50:00",
                "done",
                "0000000000000000000000000000000000000000",
            ),
            // a comment in the same Rust file, from a tree that compiles nothing
            line("04:55:00", "done", &sha).replace("b1", "light1"),
        ]
        .concat(),
    );
    let ended = |work: &str| {
        format!("{{\"utc\":\"2026-12-26T05:00:00Z\",\"event\":\"move\",\"move\":\"research-ended\",\"work\":\"{work}\",\"started\":\"2026-12-26T04:30:00Z\"}}\n")
    };
    // the second ended the work of an earlier session
    let lane = ended("521 T03") + &ended("pages4 at 6663b03949");
    put(&root, ".git/karo-lane/lane.jsonl", &lane);
    let said = ask(&root, &["--since", "2h"]).stdout;
    for (figure, row) in [
        (Figure::All, "| 4 | 2.0 |"),
        (Figure::Compiled, "| 1 | 0.5 |"),
        (Figure::Documentation, "| 2 | 1.0 |"),
        (Figure::Research, "| 1 | 0.5 |"),
        (Figure::Minutes, "| 1 | 40.0 |"),
        // no log of finished tasks, and three commits handed in, none of them put out
        (Figure::Price, "| 0 | - |"),
        (Figure::Reds, "| 3 | 0.0 |"),
    ] {
        let wanted = format!("| {} {row}", figure.said());
        assert!(said.contains(&wanted), "{wanted}: {said}");
    }
    // an hour with no compiled task has no minutes, so no pair of hours tells
    assert!(said.contains("| 40.0 | - | - |"), "{said}");
    // Catches a price that rests on another model's and does not say so
    let done = r#"{"utc":"2026-12-26T05:30:00Z","event":"done","tree":"b1","commit":"","detail":"standalone S1"}"#;
    put(&root, ".git/builder-pool.log", done);
    let spent = r#"{"utc":"2026-12-26T05:30:00Z","feature":"standalone","tasks":["S1"],"parts":[{"model":"claude-opus-5-7","tokens":{"fresh":1000}}]}"#;
    put(&root, ".git/karo-events/usage/usage.jsonl", spent);
    let named = "No price is known for claude-opus-5-7: weighed as claude-opus-5-6.\n";
    let said = ask(&root, &["--since", "2h"]).stdout;
    let held = said.contains("| 1 | 1.0 |") && said.ends_with(named);
    assert!(held, "{said}");
}

// Asserts SETTING_CHANGED_WITHOUT_TASK.judged_by_kind.
#[test]
fn the_movement_from_hour_to_hour_leaves_out_the_hours_a_setting_moved_in() {
    let task = |at: f64| HandIn {
        at,
        commit: String::new(),
        minutes: None,
        kind: Kind::Compiled,
        light: false,
        task: String::new(),
        price: None,
        unlisted: std::collections::BTreeMap::new(),
        red: false,
    };
    // 2 and 4 an hour in turn for ten hours, then 40 in the last
    let all: Vec<HandIn> = (0..11)
        .flat_map(|h| {
            let many = if h == 10 { 40 } else { 2 + 2 * (h % 2) };
            (0..many).map(move |i| task(f64::from(h) * 3600.0 + f64::from(i)))
        })
        .collect();
    let over = (0.0, 11.0 * 3600.0);
    let by = |moved: &[f64]| hour_to_hour(over, Figure::All, &all, moved);
    assert!(by(&[]).unwrap() > 10.0);
    let steady = by(&[36_500.0]).unwrap();
    assert!((steady - 2.0).abs() < 1e-9, "{steady}");
    // a setting moved every hour leaves none to read
    let each: Vec<f64> = (0..11).map(|h| f64::from(h) * 3600.0).collect();
    assert_eq!(by(&each), None);
}

// Would catch an hour whose one task had been held for ten being read as an hour in which tasks took ten.
// Asserts SETTING_CHANGED_WITHOUT_TASK.judged_by_kind.
#[test]
fn an_hour_of_too_few_tasks_tells_nothing_of_the_minutes() {
    // hours of eight tasks at 30 and 40 minutes in turn, and every sixth of a single one held 600
    let all: Vec<HandIn> = (0..24)
        .flat_map(|h| {
            let (many, took) = if h % 6 == 5 {
                (1, 600.0)
            } else {
                (8, [30.0, 40.0][h % 2])
            };
            (0..many).map(move |i| HandIn {
                at: num(h) * 3600.0 + num(i),
                commit: String::new(),
                minutes: Some(took),
                kind: Kind::Compiled,
                light: false,
                task: String::new(),
                price: None,
                unlisted: std::collections::BTreeMap::new(),
                red: false,
            })
        })
        .collect();
    let got = hour_to_hour((0.0, 24.0 * 3600.0), Figure::Minutes, &all, &[]).unwrap();
    assert!((got - 10.0).abs() < 1e-9, "{got}");
}

// Asserts SETTING_CHANGED_WITHOUT_TASK.judged_by_kind.
#[test]
fn a_window_it_cannot_read_is_refused() {
    let root = scratch("tasks-landed-refused");
    for (words, code, why) in [
        (vec!["--nope"], 2, "usage: make tasks-landed"),
        (vec!["--since", "x"], 1, "'x': <N>h ago"),
        (vec!["--until", "x"], 1, "'x': <N>h ago"),
        (vec!["--since", "1h", "--until", "2h"], 1, "after its start"),
        (vec!["--since", "2h"], 1, "builder-pool.log"),
    ] {
        let got = ask(&root, &words);
        assert_eq!(got.code, code, "{words:?}");
        assert!(got.stderr.contains(why), "{words:?}: {}", got.stderr);
    }
}
