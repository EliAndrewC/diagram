// `make how-sure`: the word each kind of difference is given, the hand-ins read from the pool's log, and the command over both.

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};
use karo_os::iso::epoch;

use super::known::{cut, Figure, Known};
use super::pool::{hand_ins, read, researched, researched_for, unpriced, weighed, HandIn, Kind};
use super::sums::{median, middle, range, spread, word, Block, Middle, Range, Word};
use super::{cli, compared, stamp};
use crate::checks::scratch;
use crate::Reply;
use karo_gate_measure_usage::measure::usage_log::price::Cost;

const NOW: &str = "2026-12-26T06:00:00Z";

fn ask(root: &Path, words: &[&str]) -> Reply {
    let mut args = vec!["--root".to_owned(), root.display().to_string()];
    args.extend(words.iter().map(|w| (*w).to_owned()));
    cli(&args, epoch(NOW))
}

fn block(count: usize) -> Block {
    Block {
        hours: 1.0,
        values: vec![1.0; count],
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

// Asserts SETTING_CHANGED_WITHOUT_TASK.unsure_keeps_higher.
#[test]
fn the_word_follows_where_the_whole_range_lies() {
    let r = |low: f64, high: f64| Range {
        diff: f64::midpoint(low, high),
        low,
        high,
    };
    for (low, high, less, blocks, expected) in [
        (1.0, 5.0, false, 8, Word::Better),
        (1.0, 5.0, true, 8, Word::Worse),
        (-5.0, -1.0, false, 8, Word::Worse),
        (-5.0, -1.0, true, 8, Word::Better),
        // inside what would matter, whichever side of nothing it lies
        (-1.5, 1.5, false, 8, Word::Same),
        (0.5, 1.5, false, 8, Word::Same),
        // a difference that matters may be there
        (-1.0, 5.0, false, 8, Word::CannotTell),
        // too few blocks, however far apart the two sides are
        (1.0, 5.0, false, 3, Word::CannotTell),
    ] {
        let got = word(r(low, high), 2.0, blocks, less);
        assert_eq!(got, expected, "{low} to {high}");
    }
    assert!(near(r(1.0, 5.0).half(), 2.0));
}

#[test]
fn a_range_comes_out_the_same_each_time_and_widens_with_scatter_and_with_fewer_blocks() {
    let steady: Vec<Block> = [10, 10, 11, 10, 9, 10, 10, 11].map(block).to_vec();
    let wild: Vec<Block> = [2, 20, 5, 18, 1, 19, 3, 12].map(block).to_vec();
    let of = |a: &[Block], b: &[Block]| range(a, b, Middle::Rate).unwrap();
    assert_eq!(of(&steady, &wild), of(&steady, &wild));
    assert!(of(&steady, &wild).half() > 3.0 * of(&steady, &steady).half());
    assert!(of(&wild[..4], &wild[..4]).half() > of(&wild, &wild).half());
    // a side of one block has no scatter of its own to draw, and gives no range wider than nothing: FEWEST answers for it
    assert!(near(of(&wild[..1], &wild[..1]).half(), 0.0));
    assert_eq!(range(&[], &steady, Middle::Rate), None);
    assert_eq!(range(&steady, &[block(0)], Middle::Median), None);
}

// The known case: draws of the mean of n even values have the standard error s/sqrt(n), so the range's half is t * s/sqrt(n) a side.
#[test]
fn a_range_agrees_with_the_textbook_one_for_a_plain_case() {
    let side: Vec<Block> = (0..20)
        .map(|i| block(if i % 2 == 0 { 8 } else { 12 }))
        .collect();
    // s = 2.052, a side's standard error 0.459, the difference's 0.649, t(19) = 2.13 by the table's next row down
    let got = range(&side, &side, Middle::Rate).unwrap().half();
    assert!((got - 2.13 * 0.649).abs() < 0.1, "{got}");
}

#[test]
fn a_middle_is_a_rate_of_the_hours_or_the_middle_value() {
    assert_eq!(median(&[3.0, 1.0, 2.0]), Some(2.0));
    assert_eq!(median(&[4.0, 1.0]), Some(2.5));
    assert_eq!(median(&[]), None);
    assert_eq!(middle(&[block(2), block(4)], Middle::Rate), Some(3.0));
    assert_eq!(middle(&[], Middle::Rate), None);
    assert_eq!(spread(&[1.0, 2.0, 3.0]), None);
    assert!(near(
        spread(&[1.0, 1.0, 3.0, 3.0]).unwrap(),
        (4.0_f64 / 3.0).sqrt()
    ));
}

#[test]
fn a_hand_in_is_a_done_line_with_the_minutes_since_its_trees_take() {
    let lines = [
        r#"{"utc":"2026-12-26T01:00:00Z","event":"take","tree":"b1"}"#,
        r#"{"utc":"2026-12-26T01:01:00Z","event":"prewarm","tree":"b1"}"#,
        r#"{"utc":"2026-12-26T01:20:00Z","event":"done","tree":"b1","commit":"aa"}"#,
        // released with nothing handed in: its take is let go
        r#"{"utc":"2026-12-26T01:30:00Z","event":"take","tree":"b1"}"#,
        r#"{"utc":"2026-12-26T01:40:00Z","event":"release","tree":"b1"}"#,
        r#"{"utc":"2026-12-26T02:00:00Z","event":"done","tree":"b1","commit":"bb"}"#,
        r#"{"utc":"2026-12-26T02:00:00Z","event":"done","tree""#,
        r#"{"utc":"broken","event":"done","tree":"b1"}"#,
        "no event",
    ];
    let got = hand_ins(lines.iter().map(|l| (*l).to_owned()));
    let told: Vec<(&str, Option<f64>)> =
        got.iter().map(|h| (h.commit.as_str(), h.minutes)).collect();
    assert_eq!(told, [("aa", Some(20.0)), ("bb", None)]);
}

fn hand_in(at: f64, compiled: bool) -> HandIn {
    HandIn {
        at,
        commit: String::new(),
        minutes: Some(30.0),
        kind: if compiled {
            Kind::Compiled
        } else {
            Kind::Documentation
        },
        light: false,
        task: String::new(),
        price: None,
        unlisted: std::collections::BTreeMap::new(),
        red: false,
    }
}

#[test]
fn a_period_is_cut_into_even_blocks_that_hold_what_the_figure_counts() {
    let all = [
        hand_in(0.0, true),
        hand_in(3599.0, false),
        hand_in(6719.9, true),
        hand_in(6720.0, true),
    ];
    // 112 minutes are four blocks of 28, the hand-in at its end outside it
    let period = (0.0, 6720.0);
    for (name, counted) in [
        ("all", [1, 0, 1, 1]),
        ("compiled", [1, 0, 0, 1]),
        ("documentation", [0, 0, 1, 0]),
        ("minutes", [1, 0, 0, 1]),
    ] {
        let blocks = cut(period, 0.5, Figure::of(name).unwrap(), &all);
        let got: Vec<usize> = blocks.iter().map(|b| b.values.len()).collect();
        assert_eq!(got, counted, "{name}");
        assert!(near(blocks[0].hours, 28.0 / 60.0));
    }
    assert_eq!(cut((0.0, 60.0), 0.5, Figure::All, &all).len(), 1);
    assert!(Figure::of("tokens").is_err());
}

// Catches a price given to no hand-in or to two, a change taken out for another's red charged with it, and a rate read where a mean is meant.
// Asserts SETTING_CHANGED_WITHOUT_TASK.judged_by_kind.
#[test]
fn a_task_costs_once_and_only_its_own_red_is_charged_to_it() {
    let of = |at: f64, task: &str, commit: &str| HandIn {
        task: task.to_owned(),
        commit: commit.to_owned(),
        ..hand_in(at, true)
    };
    let mut all = vec![
        of(0.0, "standalone S1", "aa"),
        of(1.0, "standalone S2", "bb"),
        of(2.0, "standalone S1", "cc"),
        of(3.0, "530 T01", "dd"),
    ];
    let eject = |change: &str, why: &str| {
        format!(r#"{{"event":"eject","change":"{change}","why":"{why}"}}"#)
    };
    let lane = [
        eject("aa", "red"),
        eject("bb", "with"),
        r#"{"event":"eject","#.to_owned(),
        r#"{"event":"move","change":"dd","why":"red"}"#.to_owned(),
    ];
    let prices = [("standalone S1", 900_000.0), ("standalone S2", 300_000.0)];
    weighed(
        &mut all,
        prices
            .map(|(k, tokens)| {
                let unlisted = [("claude-opus-5-7".to_owned(), "claude-opus-5-6")].into();
                (k.to_owned(), Cost { tokens, unlisted })
            })
            .into(),
        &lane,
    );
    let told: Vec<(Option<f64>, bool)> = all.iter().map(|h| (h.price, h.red)).collect();
    assert_eq!(
        told,
        [
            (None, true),
            (Some(300_000.0), false),
            (Some(900_000.0), false),
            (None, false)
        ]
    );
    // Catches a comparison that rests on another model's price and does not say so: it is named once for the two tasks
    let named = "No price is known for claude-opus-5-7: weighed as claude-opus-5-6.\n";
    assert_eq!(unpriced(&all), named);
    let mean = |figure: &str| {
        let figure = Figure::of(figure).unwrap();
        assert!(figure.less());
        middle(&cut((0.0, 3600.0), 1.0, figure, &all), figure.middle())
    };
    assert_eq!((mean("price"), mean("reds")), (Some(600.0), Some(25.0)));
    assert_eq!(middle(&[block(0)], Middle::Mean), None);
    // a research session hands in nothing that a red could put out
    all.iter_mut().for_each(|h| h.kind = Kind::Research);
    assert!(cut((0.0, 3600.0), 1.0, Figure::Reds, &all)
        .iter()
        .all(|b| b.values.is_empty()));
}

// Catches a research session left with no price, though the setting tried is the one that starts such sessions.
// Asserts SETTING_CHANGED_WITHOUT_TASK.judged_by_kind.
#[test]
fn a_research_session_is_priced_by_what_its_tree_spent_while_it_ran() {
    let moved = |utc: &str, more: &str| {
        format!(r#"{{"utc":"{utc}","event":"move","move":"research-{more}}}"#)
    };
    let start = "2026-12-26T01:00:00Z";
    let lines = [
        moved(start, r#"started","work":"521 T03","tree":"/t/pages3""#),
        moved(
            "2026-12-26T01:30:00Z",
            &format!(r#"ended","work":"521 T03","started":"{start}""#),
        ),
        moved(
            "2026-12-26T01:40:00Z",
            r#"ended","work":"521 T04","started":"2026-12-26T01:10:00Z""#,
        ),
        moved("2026-12-26T01:50:00Z", r#"refused","work":"521 T05""#),
    ];
    let mut all = researched(lines.into_iter());
    let trees: Vec<&str> = all.iter().map(|h| h.task.as_str()).collect();
    assert_eq!(trees, ["/t/pages3", ""]);
    let projects = scratch("research-price");
    let call = r#"{"type":"assistant","timestamp":"2026-12-26T01:10:00Z","message":{"id":"m","model":"claude-opus-5-5","usage":{"output_tokens":20}}}"#;
    put(&projects, "-t-pages3/a.jsonl", call);
    researched_for(&projects, &mut all);
    let prices: Vec<Option<f64>> = all.iter().map(|h| h.price).collect();
    assert_eq!(prices, [Some(100.0), None]);
}

// Asserts SETTING_CHANGED_WITHOUT_TASK.judged_by_kind.
#[test]
fn a_higher_price_or_more_reds_are_told_as_a_trade_sure_or_not() {
    let side = |values: &[f64]| {
        let one = |v: &f64| Block {
            hours: 0.5,
            values: vec![*v],
        };
        values.iter().map(one).collect::<Vec<Block>>()
    };
    let said = |figure: Figure, matters: &str, before: &[f64], after: &[f64]| {
        let ask = super::Ask {
            matters,
            counts: Vec::new(),
            less: figure.less(),
            now: 0.0,
        };
        let sides = (&side(before)[..], &side(after)[..]);
        let told = super::told(&ask, "", figure.middle(), sides, None).unwrap();
        super::loss(figure, &told)
    };
    let sure = said(Figure::Price, "20%", &[900.0; 8], &[1200.0; 8]);
    let did = sure.contains("AND DID, 300.0 thousand tokens more");
    assert!(did, "{sure}");
    // two sides too short to be sure
    let unsure = said(Figure::Reds, "5", &[0.0; 2], &[0.0, 100.0]);
    let may = unsure.contains("AND MAY HAVE, 50.0 more of a hundred");
    assert!(may, "{unsure}");
    assert_eq!(said(Figure::Price, "20%", &[1200.0; 8], &[900.0; 8]), "");
}

#[test]
fn what_a_run_can_show_follows_the_known_scatter() {
    // hours of 2 and of 10 hand-ins in turn: a stretch of one hour says little, one of two hours always holds 12
    let all: Vec<HandIn> = (0..48)
        .flat_map(|h| (0..if h % 2 == 0 { 2 } else { 10 }).map(move |i| (h, i)))
        .map(|(h, i)| hand_in(f64::from(h) * 3600.0 + f64::from(i), true))
        .collect();
    let known = |hours: f64| Known {
        over: (0.0, hours * 3600.0),
        figure: Figure::All,
        all: &all,
    };
    assert!(known(48.0).shows(1.0).unwrap() > 8.0);
    assert!(near(known(48.0).shows(2.0).unwrap(), 0.0));
    assert_eq!(
        known(48.0).needed(1.0, 0.0),
        "To show a difference of 1.0: one run of 2 hours a side; or the two values by turns, 4 turns of 2 hours each (8 hours a side).\n"
    );
    assert_eq!(
        known(3.0).needed(1.0, 0.0),
        "To show a difference of 1.0: no single run of up to 48 hours a side is known to be enough; or how many turns it takes is not known.\n"
    );
    // a trial whose own blocks ask for more is told so
    assert!(known(48.0)
        .needed(1.0, 7.0)
        .contains("one run of 8 hours a side"));
    assert!(known(48.0).needed(1.0, 9.0).contains("by turns, 5 turns"));
    // four stretches a side leave half the scatter of one
    let one = [(0.0, 3600.0)];
    let four = [(0.0, 3600.0); 4];
    let (single, turned) = (known(48.0).half(&one, &one), known(48.0).half(&four, &four));
    assert!(near(single.unwrap(), 2.0 * turned.unwrap()));
    // hours that lie apart are held to any two stretches, not to neighbors, which here never agree
    let later = [(36_000.0, 39_600.0)];
    let apart = known(48.0).half(&one, &later).unwrap();
    assert!(apart < single.unwrap() && apart > 0.0);
    assert!(known(3.0).half(&one, &later).is_none());
}

// Catches a trial with no hours on one side stepping through the known hours by nothing, for ever, a figure held at each step.
#[test]
fn a_side_of_no_hours_has_no_scatter_and_one_under_a_block_is_not_compared() {
    let all: Vec<HandIn> = (0..48)
        .map(|h| hand_in(f64::from(h) * 3600.0, true))
        .collect();
    let known = Known {
        over: (0.0, 48.0 * 3600.0),
        figure: Figure::All,
        all: &all,
    };
    let at = 48.0 * 3600.0;
    assert_eq!(known.half(&[(at, at)], &[(at, at + 3600.0)]), None);
    let short = compared(&all, Figure::All, "2", ((at - 60.0, at), (at, at + 3600.0)));
    let why = "one side is 1 minutes long, under the 30 of a block";
    assert_eq!(short.unwrap_err(), why);
}

// Would catch the middle of one task held for hours being read as what a whole stretch does.
#[test]
fn the_minutes_scatter_is_read_from_stretches_of_enough_tasks_or_of_as_few_as_the_trials_own() {
    // four hours of ten tasks at 30 minutes, then two of a single task, held 600 in the first and 20 in the second, and so on for 48 hours
    let all: Vec<HandIn> = (0..48)
        .flat_map(|h| (0..if h % 6 < 4 { 10 } else { 1 }).map(move |i| (h, i)))
        .map(|(h, i)| HandIn {
            minutes: Some([30.0, 30.0, 30.0, 30.0, 600.0, 20.0][h as usize % 6]),
            ..hand_in(f64::from(h) * 3600.0 + f64::from(i), true)
        })
        .collect();
    let known = |to: f64| Known {
        over: (0.0, to * 3600.0),
        figure: Figure::Minutes,
        all: &all,
    };
    assert!(near(known(48.0).shows(1.0).unwrap(), 0.0));
    let at = |h: f64| [(h * 3600.0, (h + 1.0) * 3600.0)];
    // a side of ten tasks each, then one of a single task
    assert!(near(known(48.0).half(&at(0.0), &at(1.0)).unwrap(), 0.0));
    assert!(known(48.0).half(&at(3.0), &at(4.0)).unwrap() > 300.0);
    // six hours hold three neighbors of enough tasks, too few to go by, and five of any
    assert!(known(6.0).shows(1.0).unwrap() > 300.0);
}

// A repository whose pool log holds `per_hour(hour)` hand-ins in each hour of the ten days before NOW, all of one compiled commit.
fn world(tag: &str, per_hour: impl Fn(i32) -> i32) -> crate::checks::TempDir {
    let root = scratch(tag);
    git(&root, &["init", "-q"]);
    put(&root, "a.rs", "fn a() {}\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "a change of compiled code"]);
    let sha = git(&root, &["rev-parse", "HEAD"]).trim().to_owned();
    let mut log = String::new();
    for hour in 0..240 {
        for i in 0..per_hour(hour) {
            let at = epoch(NOW) - 864_000.0
                + (f64::from(hour) + f64::from(i) / f64::from(per_hour(hour))) * 3600.0;
            for (event, at) in [("take", at), ("done", at + 60.0)] {
                let _ = writeln!(
                    log,
                    "{{\"utc\":\"{}\",\"event\":\"{event}\",\"tree\":\"t{i}\",\"commit\":\"{sha}\"}}",
                    stamp(at)
                );
            }
        }
    }
    put(&root, ".git/builder-pool.log", &log);
    root
}

// Two hours a side that come out alike while earlier stretches ran from few to many: the trial this command was asked for.
// Asserts SETTING_CHANGED_WITHOUT_TASK.unsure_keeps_higher.
#[test]
fn two_short_periods_alike_by_chance_cannot_tell_and_the_higher_count_is_kept() {
    let root = world("how-sure-cannot", |h| {
        [4, 30, 12, 20, 6][(h / 5) as usize % 5]
    });
    let two = ["--before", "4h..2h", "--after", "2h..0h", "--matters", "2"];
    let said = ask(&root, &[&two[..], &["--counts", "8 12"]].concat()).stdout;
    assert!(said.contains("**CANNOT TELL**"), "{said}");
    assert!(said.contains("never as \"no difference\"") && said.contains("keep the higher, 12."));
    assert!(said.contains("To show a difference of 2.0: "));
    assert!(said.contains("24 of 24 tasks were compiled ones, the middle one 1.0 minutes"));
    // no count named, none to keep
    assert!(!ask(&root, &two).stdout.contains("keep the higher"));
    // Catches a price that rests on another model's and does not say so
    let done = r#"{"utc":"2026-12-26T05:30:00Z","event":"done","tree":"b1","commit":"","detail":"standalone S1"}"#;
    let log = std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap();
    put(&root, ".git/builder-pool.log", &format!("{log}{done}\n"));
    let spent = r#"{"utc":"2026-12-26T05:30:00Z","feature":"standalone","tasks":["S1"],"parts":[{"model":"claude-opus-5-7","tokens":{"fresh":1000}}]}"#;
    put(&root, ".git/karo-events/usage/usage.jsonl", spent);
    let named = "No price is known for claude-opus-5-7: weighed as claude-opus-5-6.\n";
    for words in [&two[..], &["--matters", "2"]] {
        let said = ask(&root, words).stdout;
        assert!(said.contains(named), "{said}");
    }
}

// Asserts SETTING_CHANGED_WITHOUT_TASK.judged_by_kind.
#[test]
fn compiled_work_that_got_worse_is_told_as_a_squeeze_sure_or_not() {
    let told = |root: &Path, before: &str, after: &str, figure: &str| {
        let words = [
            "--matters",
            "2",
            "--before",
            before,
            "--after",
            after,
            "--figure",
            figure,
        ];
        ask(root, &words).stdout
    };
    let steady = world("how-sure-squeeze", |h| if h < 230 { 20 } else { 10 });
    let sure = told(&steady, "20h..10h", "10h..0h", "compiled");
    assert!(
        sure.contains("**WORSE**") && sure.contains("\nA SQUEEZE of compiled work, 10.0 fewer")
    );
    let same = told(&steady, "20h..10h", "10h..0h", "minutes");
    assert!(!same.contains("SQUEEZE"), "{same}");
    let wild = world("how-sure-squeeze-unsure", |h| {
        [4, 30, 12, 20, 6][(h / 5) as usize % 5]
    });
    let unsure = told(&wild, "9h..7h", "2h..0h", "compiled");
    assert!(unsure.contains("**CANNOT TELL**"), "{unsure}");
    let possible = "A POSSIBLE SQUEEZE of compiled work, 18.0 fewer";
    assert!(unsure.contains(possible), "{unsure}");
    // the total is no kind's, and more compiled tasks are no squeeze
    for (before, after, figure) in [
        ("9h..7h", "2h..0h", "all"),
        ("2h..0h", "9h..7h", "compiled"),
    ] {
        let none = told(&wild, before, after, figure);
        assert!(!none.contains("SQUEEZE"), "{none}");
    }
}

#[test]
fn a_steady_pool_gives_the_other_three_words_and_the_settings_that_moved() {
    // 10 an hour, and 20 in the last ten hours
    let root = world("how-sure-steady", |h| if h < 230 { 10 } else { 20 });
    for (before, after, figure, expected) in [
        ("30h..20h", "20h..10h", "all", "**THE SAME**"),
        ("20h..10h", "10h..0h", "all", "**BETTER**"),
        ("10h..0h", "20h..10h", "compiled", "**WORSE**"),
        ("20h..10h", "10h..0h", "minutes", "**THE SAME**"),
        (
            "20h..15h 30h..25h",
            "15h..10h 25h..20h",
            "all",
            "**THE SAME**",
        ),
    ] {
        let words = [
            "--before",
            before,
            "--after",
            after,
            "--figure",
            figure,
            "--matters",
            "30%",
            "--scatter",
            "200h..40h",
        ];
        let said = ask(&root, &words).stdout;
        assert!(said.contains(expected), "{before} {after}: {said}");
        assert!(said.contains("\n- none\n"), "{said}");
    }
}

#[test]
fn a_settings_commit_inside_the_span_is_listed() {
    let root = scratch("how-sure-settings");
    git(&root, &["init", "-q"]);
    karo_os::testkit::knobs::write(&root, "{}\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "chore: tiers builders=12"]);
    let when: f64 = git(&root, &["log", "-1", "--format=%ct"])
        .trim()
        .parse()
        .unwrap();
    let said = super::settings_moved(&root, (when - 60.0, when + 60.0), "- %s");
    assert!(said.contains("chore: tiers builders=12"), "{said}");
    assert_eq!(
        super::settings_moved(&root, (when - 60.0, when - 30.0), "- %s"),
        ""
    );
}

#[test]
fn before_a_trial_it_says_what_each_length_of_run_can_show() {
    let root = world("how-sure-plan", |h| if h % 2 == 0 { 8 } else { 12 });
    let said = ask(&root, &["--matters", "20%"]).stdout;
    assert!(said.contains(": 10.0\n"), "{said}");
    assert!(said.contains("| 2 | 0.0 |") && said.contains("| 48 | too few such stretches |"));
    assert!(said.contains("To show a difference of 2.0: one run of 2 hours a side"));
    assert!(!said.contains("No price is known"), "{said}");
    let none = ask(
        &root,
        &[
            "--matters",
            "2",
            "--figure",
            "minutes",
            "--scatter",
            "400h..300h",
        ],
    );
    assert_eq!(none.code, 1);
    assert!(none.stderr.contains("hold no such hand-in"));
}

// Asserts SETTING_CHANGED_WITHOUT_TASK.unsure_keeps_higher.
#[test]
fn lists_of_figures_are_compared_from_the_words_or_a_file() {
    let root = scratch("how-sure-lists");
    let on = |a: &str, b: &str, more: &[&str]| {
        ask(
            &root,
            &[&["--matters", "2", "--before", a, "--after", b], more].concat(),
        )
    };
    let low = "10 10.2 9.9 10.1 10 9.8";
    assert!(on(low, "20,20.1,19.9,20,20.2", &[])
        .stdout
        .contains("**BETTER**"));
    assert!(on(low, "20 20.1 19.9 20 20.2", &["--less"])
        .stdout
        .contains("**WORSE**"));
    assert!(on(low, low, &[]).stdout.contains("**THE SAME**"));
    let unsure = on("5 20 9 14", "7 25 11 3", &["--counts", "4 3"]).stdout;
    assert!(unsure.contains("**CANNOT TELL**") && unsure.contains("keep the higher, 4."));
    assert!(unsure.contains("blocks a side, at this scatter."));
    let few = on("10 10 10", "20 20 20", &[]).stdout;
    assert!(
        few.contains("fewer than 4 blocks")
            && few.contains("Take 4 figures a side at least")
            && few.contains("**CANNOT TELL**")
    );
    // the figures of one half hour are one block
    put(
        &root,
        "timed",
        "2026-12-26T01:00:00Z 5\n2026-12-26T01:10:00Z 7\n2026-12-26T01:40:00Z 9\n",
    );
    let file = root.join("timed").display().to_string();
    assert!(on(&file, low, &[])
        .stdout
        .contains("| before | 3 | 2 | 7.0 |"));
    assert_eq!(on("ten", low, &[]).code, 1);
}

#[test]
fn a_question_it_cannot_read_is_refused_with_what_it_wants() {
    let root = scratch("how-sure-refused");
    let both = |a: &'static str| vec!["--matters", "2", "--before", a, "--after", "2h..1h"];
    for (words, code, why) in [
        (vec![], 2, "MATTERS= is needed"),
        (vec!["--matters", "2", "--before", "1 2"], 2, "or neither"),
        (vec!["--nope"], 2, "usage: make how-sure"),
        (both("4h..x"), 1, "'x': <N>h ago"),
        (both("4h..2h 3"), 1, "'3': a period is"),
        (both("2h..4h"), 1, "ends after its start"),
        // hours still to come would count as empty ones
        (both("2h..2026-12-27T00:00:00Z"), 1, "not after now"),
        (both("4h..2h"), 1, "builder-pool.log"),
        (
            [both("4h..2h"), vec!["--figure", "x"]].concat(),
            1,
            "FIGURE=x",
        ),
        (
            [both("4h..2h"), vec!["--counts", "8"]].concat(),
            1,
            "COUNTS=8",
        ),
        (
            vec!["--matters", "0", "--before", "1 2", "--after", "1 2"],
            1,
            "MATTERS=0",
        ),
        (
            vec!["--matters", "2", "--before", ",", "--after", "1 2"],
            1,
            "holds no figure",
        ),
    ] {
        let said = ask(&root, &words);
        assert_eq!(said.code, code, "{words:?}: {}", said.stderr);
        assert!(said.stderr.contains(why), "{words:?}: {}", said.stderr);
    }
    // a log with no commit asks git nothing
    put(
        &root,
        "builder-pool.log",
        "{\"utc\":\"2026-12-26T02:00:00Z\",\"event\":\"done\",\"tree\":\"b1\"}\n",
    );
    let mut held = read(&root).unwrap();
    super::pool::mark(&root, &mut held);
    assert_eq!(held[0].kind, Kind::Documentation);
}
