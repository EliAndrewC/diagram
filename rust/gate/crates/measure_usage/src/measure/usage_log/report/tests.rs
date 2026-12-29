// The report of time, turns and tokens, over a log and a repository of its own.

use l7r_os::iso::utc;
use l7r_os::tempdir::TempDir;
use serde_json::json;

use super::super::tests::{put, NOW};
use super::super::FILE;
use super::*;
use crate::measure::shared::samples;
use l7r_gate_core::ci::fixtures::{git_at as git, put as put_in};

fn rows(each: &[Value]) -> Vec<Row> {
    each.iter()
        .map(|r| r.as_object().unwrap().clone())
        .collect()
}

// A line of `task`, `wall` minutes of which 2 a compile's, its builder's and its review's tokens `n` each.
fn line_of(at: u64, feature: &str, tasks: &[&str], wall: f64, n: i64) -> Value {
    let tokens =
        |n: i64| json!({"fresh": n, "cache_write": 0, "cache_read": 0, "output": 0, "total": n});
    json!({
        "utc": utc(at), "feature": feature, "tasks": tasks, "percent": 58, "resets": "2026-12-24T03:00:00Z",
        "account": {"name": "Eli", "id": "x"}, "turns": 5, "tokens": tokens(2 * n), "builds": 3,
        "minutes": {"wall": wall, "by": {"compile": 2.0, "git": wall - 3.0}, "unattributed": 1.0},
        "activity": {"reading": {"turns": 4, "tokens": tokens(n)}, "editing": {"turns": 1, "tokens": tokens(n)}},
        "parts": [{"agent": "builder", "model": "claude-opus-5-5", "minutes": wall - 1.0, "turns": 4, "tokens": tokens(n)},
            {"agent": "plan review", "model": "claude-opus-5-5", "minutes": 1.0, "turns": 1, "tokens": tokens(n)}],
    })
}

fn with(mut row: Value, key: &str, v: Value) -> Value {
    row[key] = v;
    row
}

fn done(tasks: &[&str]) -> Vec<(String, String)> {
    let of = |t: &&str| ("494-lane".to_owned(), (*t).to_owned());
    tasks.iter().map(of).collect()
}

fn read_of(rows: &[Row], tasks: &[&str]) -> Read {
    let mut kind = |f: &str, t: &str| (f == "494" && t == "T1").then(|| "local/tooling".to_owned());
    read(rows, &done(tasks), &mut kind)
}

// Asserts TASK_USAGE_LOGGED.later_work_its_own_line.
#[test]
fn a_task_is_its_last_line_and_what_came_after_it() {
    let m = 1_000_000;
    let log = rows(&[
        line_of(NOW, "494", &["T1"], 90.0, 9 * m),
        // what followed the line before is not the task's whole twice
        with(
            line_of(NOW + 50, "494", &["T1"], 80.0, 8 * m),
            "after",
            json!(utc(NOW)),
        ),
        // the last hand-in, from before the parts, and the line filled in for it
        json!({"utc": utc(NOW + 100), "feature": "494", "tasks": ["T1"], "turns": 5, "tokens": {"total": 7}}),
        with(
            line_of(NOW + 900, "494", &["T1"], 4.0, m),
            "after",
            json!(utc(NOW + 100)),
        ),
        with(
            line_of(NOW + 100, "494", &["T1"], 10.0, m),
            "filled",
            json!(true),
        ),
    ]);
    let got = read_of(&log, &["T1"]);
    let t = &got.tasks[0];
    assert_eq!(
        (t.name.as_str(), t.kind.as_str(), t.known),
        ("494 T1", "local/tooling", Known::Whole)
    );
    assert_eq!(
        (t.sum.minutes, t.sum.turns, t.sum.tokens, t.sum.builds),
        (14.0, 10, 4 * m, 6)
    );
    assert_eq!((t.sum.by["compile"], t.sum.by["unattributed"]), (4.0, 2.0));
    let mut out = String::new();
    task_row(&mut out, t);
    assert_eq!(
        out,
        "| 494 T1 | local/tooling | 12.0 | 2.0 | 4.00 | 10 | 6 | 4.0 | - | - |\n"
    );
}

#[test]
fn a_bundle_is_one_row_and_a_repair_or_a_fix_round_of_a_task_one_of_its_own() {
    let mended = |row: Value, of: &[&str]| with(row, "for", json!(of));
    let log = rows(&[
        line_of(NOW, "494", &["T1", "T2"], 10.0, 1),
        // T2 on its own later: the line that read both
        line_of(NOW + 10, "494", &["T2"], 20.0, 2),
        mended(line_of(NOW, "main", &["r5"], 5.0, 1), &["495:T9", "494:T2"]),
        mended(line_of(NOW, "494", &["T7"], 6.0, 1), &["494:T1"]),
        mended(line_of(NOW, "main", &["r6"], 5.0, 1), &["495:T9"]),
        line_of(NOW, "495", &["T1"], 5.0, 1),
        // a lone `after` line is no task's whole
        with(
            line_of(NOW, "494", &["T8"], 5.0, 1),
            "after",
            json!(utc(NOW)),
        ),
    ]);
    let got = read_of(&log, &["T1", "T2", "T8", "T9"]);
    let names = |l: &[Task]| -> Vec<String> {
        l.iter().map(|t| format!("{} {}", t.name, t.kind)).collect()
    };
    assert_eq!(names(&got.tasks), ["494 T2 (with 494 T1) untagged"]);
    assert_eq!(names(&got.mends), ["494 T7 fix round", "main r5 repair"]);
    assert_eq!(got.missing, ["494 T8", "494 T9"]);
    // both of a bundle done: one row
    assert_eq!(read_of(&log[..1], &["T1", "T2"]).tasks.len(), 1);
}

#[test]
fn work_under_two_lines_is_counted_once() {
    let fix_up = |at: u64, tasks: &[&str], n: i64| {
        let mut row = line_of(at, "494", tasks, 7.0, n);
        row["parts"][0]["agent"] = json!("fix-up");
        row
    };
    let log = rows(&[
        // a bundle, and each of its tasks briefed alone too: the bundle's line holds all three
        line_of(NOW, "494", &["T1"], 10.0, 2),
        line_of(NOW, "494", &["T2"], 20.0, 3),
        line_of(NOW, "494", &["T1", "T2"], 20.0, 5),
        // another feature's task, in a bundle that shares T4 and alone under this feature's number
        line_of(NOW, "494", &["T3", "T4"], 30.0, 9),
        line_of(NOW, "494", &["T4", "489:T80"], 30.0, 8),
        line_of(NOW, "494", &["489:T80"], 5.0, 4),
        // a batch's fix-up, twice as its batch grew, and one from before the parts: no task's own line
        fix_up(NOW + 9, &["494:T1", "489:T80"], 50),
        fix_up(NOW + 9, &["494:T1", "489:T80", "494:T7"], 50),
        json!({"utc": utc(NOW), "feature": "494", "tasks": ["494:T3"], "turns": 5, "tokens": {"total": 7}}),
        fix_up(NOW + 9, &["495:T9"], 50),
        // a fix round of its own, whose work the fix-up of its batch is not
        with(
            line_of(NOW, "494", &["T7"], 1.0, 1),
            "for",
            json!(["494:T1"]),
        ),
    ]);
    let mut all = done(&["T1", "T2", "T3", "T4"]);
    all.push(("489-lane".to_owned(), "T80".to_owned()));
    let got = read(&log, &all, &mut |f, t| Some(format!("{f}/{t}")));
    let names = |l: &[Task]| -> Vec<String> {
        l.iter().map(|t| format!("{} {}", t.name, t.kind)).collect()
    };
    assert_eq!(
        names(&got.tasks),
        [
            "494 T3,T4 494/T3",
            "494 T1,T2 494/T1",
            "494 489:T80 489/T80"
        ]
    );
    assert_eq!(got.tasks.iter().map(|t| t.sum.tokens).sum::<i64>(), 36);
    assert_eq!(
        names(&got.mends),
        ["494 fix-up", "494 T7 fix round", "494 fix-up"]
    );
    assert_eq!(got.mends[0].mends, ["494:T1", "489:T80", "494:T7"]);
    assert_eq!((got.done, got.missing.len()), (5, 0));
    let said = render(&got, &log, (secs(NOW), secs(NOW) + HOUR), secs(NOW));
    let row = "| 494 (for 494:T1, 489:T80, 494:T7) | fix-up |";
    assert!(said.contains(row), "{said}");
}

// Asserts TASK_USAGE_LOGGED.reported_from_log_alone.
#[test]
fn what_the_log_lacks_is_named_and_never_a_zero() {
    let log = rows(&[
        json!({"utc": utc(NOW), "feature": "494", "tasks": ["T1"], "turns": 5, "tokens": {"total": 2_000_000}}),
        json!({"utc": utc(NOW), "feature": "494", "tasks": ["T2"], "turns": "unknown", "tokens": "unknown", "parts": "unknown"}),
    ]);
    let got = read_of(&log, &["T1", "T2", "T3"]);
    let said = render(&got, &log, (secs(NOW), secs(NOW) + HOUR), secs(NOW));
    for want in [
        "3 task(s) done on develop",
        "No logged line, so in no figure below (`make usage-fill` fills in those whose transcripts still stand): 494 T3.",
        "its transcripts not found (`make usage-fill` fills in those whose transcripts still stand): 494 T2.",
        "in the table of the tasks alone (`make usage-fill` fills in those whose transcripts still stand): 494 T1.",
        "| 494 T1 | local/tooling | - | - | 2.00 | 5 | - | - |",
        "| 494 T2 | untagged | - | - | - | - | - | - |",
        "\n0.0 min, 0.00 million tokens, 0 turns, 0 builds.",
        "No task of the window is named by a sample.\n",
        "Not finished, so not yet logged: 2026-12-19T14:00:00Z.",
    ] {
        assert!(said.contains(want), "{want}\n{said}");
    }
    let picked = said.contains("percentile") || said.contains("median");
    assert!(!picked, "{said}");
}

// Catches a hand-in with no whole line hidden by the task's next one, one too young or out of the window counted, and one whose
// transcripts were looked for and not found taken for one never looked for.
// Asserts TASK_USAGE_LOGGED.logged_as_task_finishes.
#[test]
fn the_hand_ins_never_written_whole_are_counted_each() {
    let short = |at: u64, t: &str| json!({"utc": utc(at), "feature": "494", "tasks": [t]});
    let log = rows(&[
        short(NOW - 90_000, "T9"),
        short(NOW, "T1"),
        short(NOW + 480, "T1"),
        line_of(NOW + 480, "494", &["T1"], 5.0, 1),
        with(
            line_of(NOW + 1080, "494", &["T1"], 5.0, 1),
            "after",
            json!(utc(NOW + 480)),
        ),
        with(short(NOW + 9, "T2"), "parts", json!("unknown")),
        short(NOW + 9000, "T3"),
    ]);
    let ask = |now: u64| hand_ins::said(&log, (secs(NOW), secs(now)), secs(now));
    let want = "never written whole: 1 of 3 (33.3 in 100); 1 of the 3 were handed in again within fifteen minutes.";
    let got = ask(NOW + 9001);
    assert!(got.contains(want), "{got}");
    let got = ask(NOW + 60);
    assert!(got.contains("whole: 0 of 0 (0.0 in 100)"), "{got}");
}

// Catches a task that lay a day between two builders told as the slowest, or picked as the median.
// Asserts GATE_TIME_ATTRIBUTED.blocking_told_apart.
#[test]
fn tasks_are_ranked_by_the_minutes_that_held_them_up() {
    let mut lain = line_of(NOW, "494", &["T1"], 1500.0, 1);
    lain["minutes"]["by"] = json!({"git": 9.0, "idle: between two builders": 1490.0});
    let log = rows(&[
        lain,
        line_of(NOW, "494", &["T2"], 20.0, 1),
        line_of(NOW, "494", &["T3"], 30.0, 1),
    ]);
    let got = read_of(&log, &["T1", "T2", "T3"]);
    let names: Vec<&str> = got.tasks.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["494 T3", "494 T2", "494 T1"]);
    let mut out = String::new();
    held::median(&mut out, &got.tasks.iter().collect::<Vec<_>>());
    let title = "## What held the median task up, and what ran beside it: 494 T2 ";
    assert!(out.starts_with(title), "{out}");
}

#[test]
fn the_10th_percentile_the_median_and_the_90th_are_the_nearest_rank() {
    let of = |n: u32| -> Vec<(String, String)> {
        // longest first
        let tasks: Vec<Task> = (1..=n)
            .rev()
            .map(|i| Task {
                name: i.to_string(),
                key: String::new(),
                mem: None,
                kind: String::new(),
                mends: Vec::new(),
                known: Known::Whole,
                sum: Sum::default(),
            })
            .collect();
        let all: Vec<&Task> = tasks.iter().collect();
        let got = percentiles(&all).into_iter();
        got.map(|(n, t)| (n, t.name.clone())).collect()
    };
    let own = |each: &[(&str, &str)]| -> Vec<(String, String)> {
        let each = each.iter().map(|(a, b)| ((*a).to_owned(), (*b).to_owned()));
        each.collect()
    };
    assert_eq!(of(0), []);
    assert_eq!(
        of(1),
        own(&[("10th percentile, median, 90th percentile", "1")])
    );
    assert_eq!(
        of(3),
        own(&[
            ("10th percentile", "1"),
            ("median", "2"),
            ("90th percentile", "3")
        ])
    );
    assert_eq!(
        of(20),
        own(&[
            ("10th percentile", "2"),
            ("median", "10"),
            ("90th percentile", "18")
        ])
    );
}

// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
#[expect(clippy::float_cmp, reason = "whole numbers, rounded")]
fn a_token_weighs_its_list_price_against_a_fresh_one_of_opus() {
    let each = |model: &str| {
        let one = |i: usize| {
            let mut n = Counts::default();
            n[i] = 1000;
            weigh(model, &n).round()
        };
        [0, 1, 2, 3, 4, 5].map(one)
    };
    assert_eq!(
        each("claude-opus-5-5"),
        [0.0, 1000.0, 1250.0, 2000.0, 50.0, 5000.0]
    );
    assert_eq!(
        each("claude-haiku-5-5-20261001"),
        [0.0, 25.0, 31.0, 50.0, 3.0, 125.0]
    );
    assert_eq!(
        each("claude-fable-5-2"),
        [0.0, 2000.0, 2500.0, 4000.0, 50.0, 10000.0]
    );
    // Catches a 5.6 model left without its own row: Sonnet's would weigh as Opus, twice its price.
    assert_eq!(each("claude-opus-5-6"), each("claude-opus-5-5"));
    assert_eq!(
        each("claude-sonnet-5-6"),
        [0.0, 500.0, 625.0, 1000.0, 25.0, 2500.0]
    );
    assert!(prices("claude-opus-5-6").1 && prices("claude-sonnet-5-6").1);
    assert!(prices("claude-sonnet-5-5").1 && !prices("claude-new-9").1);
}

#[test]
fn each_hour_s_tokens_stand_by_source_beside_the_percentage_and_its_account() {
    let n = |fresh: i64| json!({"turns": 2, "fresh": fresh, "write_5m": 0, "write_1h": 0, "cache_read": 0, "output": 0});
    let m = 1_000_000;
    let hour = |at: u64, sources: Value| json!({"utc": utc(at + 3600), "hour": utc(at), "sources": sources});
    let moved = |at: u64, percent: u64, name: &str| {
        let resets = if name == "Julie" { "S" } else { "R" };
        json!({"utc": utc(at), "percent": percent, "resets": resets, "account": {"name": name}})
    };
    let log = rows(&[
        hour(
            NOW - 3600,
            json!({"builders": {"claude-opus-5-5": n(9 * m)}}),
        ),
        hour(
            NOW,
            json!({"coordinator": {"claude-opus-5-5": n(m), "claude-new-9": n(m)}, "builders": {"claude-sonnet-5-5": n(4 * m)}}),
        ),
        hour(NOW + 3600, json!({})),
        hour(NOW + 7200, json!({})),
        moved(NOW + 3700, 59, "Eli"),
        moved(NOW + 3800, 3, "Julie"),
        moved(NOW + 3900, 60, "Eli"),
        // what a line filled in says was read long before
        with(moved(NOW + 3950, 12, "Eli"), "filled", json!(true)),
    ]);
    let mut out = String::new();
    // half past 14:00 to half past 18:00, asked at 18:30
    week(
        &mut out,
        &log,
        (secs(NOW) + 1800.0, secs(NOW) + 16_200.0),
        secs(NOW) + 16_200.0,
    );
    for want in [
        "| all | week used, Eli | week used, Julie |\n",
        "| 2026-12-19T14:00:00Z | 2.00 | 2.00 | 0.00 | 0.00 | 0.00 | 0.00 | 4.00 | unknown | unknown |\n",
        "| 2026-12-19T15:00:00Z | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 60% | 3% |\n",
        "| 2026-12-19T16:00:00Z | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 60% | 3% |\n",
        "| coordinator | 2.00 | 50.0% | 2.00 | 4 | 2.00 | 0.00 | 0.00 | 0.00 |\n",
        "| builders | 2.00 | 50.0% | 4.00 | 2 | 4.00 | 0.00 | 0.00 | 0.00 |\n",
        "| other | 0.00 | 0.0% | 0.00 | 0 | 0.00 | 0.00 | 0.00 | 0.00 |\n",
        "\nEli: 59% to 60% of the week that resets R.\nJulie: 3% to 3% of the week that resets S.\n",
        "still stand): 2026-12-19T17:00:00Z.\n",
        "Not finished, so not yet logged: 2026-12-19T18:00:00Z.\n",
        "No price is known for claude-new-9: weighed as claude-opus-5-5.\n",
    ] {
        assert!(out.contains(want), "{want}\n{out}");
    }
    assert!(!out.contains("T13:00") && !out.contains("12%"), "{out}");
}

#[test]
fn each_account_s_column_holds_its_own_week_alone() {
    // the login's account logged another account's week turn about with its own
    let hour = |at: u64| json!({"utc": utc(at + 3600), "hour": utc(at), "sources": {}});
    let read = |at: u64, percent: u64, name: &str, resets: &str| json!({"utc": utc(at), "percent": percent, "resets": resets, "account": {"name": name}});
    let (his, hers) = ("2026-12-24T03:00:00Z", "2026-12-21T04:00:00Z");
    let log = rows(&[
        hour(NOW),
        hour(NOW + 3600),
        read(NOW - 7200, 85, "Julie", hers),
        read(NOW - 7100, 86, "Julie", hers),
        read(NOW - 7000, 87, "Julie", hers),
        read(NOW + 100, 77, "Eli", his),
        read(NOW + 110, 88, "Eli", hers),
        read(NOW + 3700, 80, "Eli", his),
        read(NOW + 3710, 88, "Eli", hers),
        read(NOW + 3720, 81, "Eli", his),
        // a week nobody else logged stays its own; one of no reset date is given to none
        read(NOW + 3730, 5, "Kim", "unknown"),
    ]);
    let mut out = String::new();
    week(
        &mut out,
        &log,
        (secs(NOW), secs(NOW) + 7200.0),
        secs(NOW) + 7200.0,
    );
    for want in [
        "| all | week used, Eli | week used, Julie | week used, Kim |\n",
        "| 2026-12-19T14:00:00Z | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 77% | 88% | unknown |\n",
        "| 2026-12-19T15:00:00Z | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 81% | 88% | 5% |\n",
        "\nEli: 77% to 81% of the week that resets 2026-12-24T03:00:00Z.\nJulie: 88% to 88% of the week that resets 2026-12-21T04:00:00Z.\n",
    ] {
        assert!(out.contains(want), "{want}\n{out}");
    }
    // a window with no reading at all: one column, unknown
    let mut none = String::new();
    let window = (secs(NOW), secs(NOW) + 3600.0);
    week(&mut none, &rows(&[hour(NOW)]), window, secs(NOW) + 7200.0);
    let one = none.contains("| all | week used |\n") && none.contains("| 0.00 | unknown |\n");
    assert!(one, "{none}");
}

// Asserts TASK_USAGE_LOGGED.reported_from_log_alone.
#[test]
fn the_command_reports_the_tasks_ticked_on_develop_in_its_window() {
    let dir = TempDir::new("usage-report");
    let root = dir.join("root");
    std::fs::create_dir_all(&root).unwrap();
    let commit = |at: u64, text: &str| {
        put_in(&root, "specs/open/features/494-lane/tasks.md", text);
        git(&root, &utc(at), &["add", "-A"]);
        git(&root, &utc(at), &["commit", "-q", "-m", "x"]);
    };
    l7r_gate_core::ci::fixtures::held(&root, &["-b", "develop"]);
    commit(
        NOW - 90_000,
        "- [ ] T1 [kind: local/tooling] one\n- [ ] T2 two\n- [ ] T3 three\n",
    );
    commit(
        NOW - 600,
        "- [x] T1 [kind: local/tooling] one\n- [x] T2 two\n- [ ] T3 three\n",
    );
    // a task ticked on another branch is not done on develop
    git(&root, &utc(NOW), &["checkout", "-q", "-b", "task"]);
    commit(
        NOW - 300,
        "- [x] T1 [kind: local/tooling] one\n- [x] T2 two\n- [x] T3 three\n",
    );
    let row = with(
        line_of(NOW - 700, "494", &["T1"], 10.0, 1_000_000),
        "held",
        json!({"checks: a": [6.0, 0.0], "waiting for the plan review": [1.0, 3.5], "git": [0.1, 0.0], "make x": [0.05, 0.1]}),
    );
    put(&root.join(".git").join(FILE), &format!("{row}\n"));
    // T1's tree in two samples: its peak and mean, and the window's percentiles over it
    let samples = root.join(".git").join(samples::DIR).join(samples::FILE);
    let gib = 1_u64 << 30;
    let sample = |b: u64| json!({"utc": utc(NOW - 800), "tree_pss": {"494 T1": b, "9 T9": 1}});
    put(&samples, &format!("{}\n{}\n", sample(gib), sample(3 * gib)));
    let at = root.display().to_string();
    let ask = |args: &[&str]| {
        let args = [&["--root", &at], args].concat();
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        cli(&args, NOW)
    };
    let got = ask(&[]);
    assert_eq!((got.code, got.stderr.as_str()), (0, ""));
    let table = "| what | held the task up, min | share | ran beside it, min |\n|---|---|---|---|\n| checks: a | 6.0 | 66.7% | 0.0 |\n\
        | waiting for the plan review | 1.0 | 11.1% | 3.5 |\n| smaller rows, 2 of them | 0.2 | 1.7% | 0.1 |\n\
        | logged before what held a task up was, so not told apart | 1.9 | 20.6% | 0.0 |\n| all that held it up | 9.0 | 100.0% | never added |\n\n\
        Idle, left out: 1.0 min.\n";
    for want in [
        "# Time, turns and tokens, 2026-12-18T14:00:00Z to 2026-12-19T14:00:00Z\n\n2 task(s) done on develop",
        "still stand): 494 T2.\n",
        "| 494 T1 | local/tooling | 9.0 | 1.0 | 2.00 | 5 | 3 | 2.0 | 3.00 | 2.00 |\n",
        "Over 1 task(s) named by a sample.\n\n| figure | p10 | median | p90 | p99 |\n|---|---|---|---|---|\n| peak | 3.00 | 3.00 | 3.00 | 3.00 |\n| mean | 2.00 | 2.00 | 2.00 | 2.00 |\n",
        "| git | 7.0 | 70.0% |\n",
        // the page opens with the median's table, and what no row holds is told
        "still stand): 494 T2.\n\n## What held the median task up, and what ran beside it: 494 T1 (local/tooling)\n\n",
        table,
        "| builder | claude-opus-5-5 | 9.0 | 1.00 | 50.0% | 4 | 1.00 | 0.00 | 0.00 | 0.00 |\n",
        "| reading | 1.00 | 50.0% | 4 |\n",
        "## The 10th percentile, median, 90th percentile task by the minutes that held it up: 494 T1 (local/tooling)\n\n9.0 min, ",
    ] {
        assert!(got.stdout.contains(want), "{want}\n{}", got.stdout);
    }
    assert!(!got.stdout.contains("T3"));
    assert!(ask(&["--until", &utc(NOW - 3600)])
        .stdout
        .contains("\n0 task(s) done"));
    // where the last `make task-time SINCE=last` ended, and the last day while none did
    let opens = |since: u64| format!("# Time, turns and tokens, {} to", utc(since));
    assert!(ask(&["--since", "last"])
        .stdout
        .starts_with(&opens(NOW - 86_400)));
    let marker = asked::marker(&root);
    put(&marker, "");
    asked::mark(&marker, &utc(NOW - 7200), &utc(NOW)).unwrap();
    let before = std::fs::read_to_string(&marker).unwrap();
    assert!(ask(&["--since", "last"])
        .stdout
        .starts_with(&opens(NOW - 7200)));
    assert_eq!(std::fs::read_to_string(&marker).unwrap(), before);
    // one task's table alone, whatever the window
    let one = ask(&["--task", "T1", "--feature", "494-lane"]);
    let title = "# What held 494 T1 (local/tooling) up, and what ran beside it\n\n";
    assert_eq!(one.stdout, format!("{title}{table}\n"));
    for (args, code, why) in [
        (
            &["--task", "S9"][..],
            1,
            "the usage log holds no minutes of standalone S9: ",
        ),
        (&["--nope"], 2, "usage: "),
        (&["--until", "soon"], 1, "task-time-turns-and-tokens: "),
        (&["--since", "xh"], 1, "<N>h or an ISO time"),
        (
            &["--until", "2026-12-01T00:00:00Z"],
            1,
            "is not before its end",
        ),
    ] {
        let got = ask(args);
        assert!(
            got.code == code && got.stderr.contains(why),
            "{}",
            got.stderr
        );
    }
    let none = dir.join("none");
    std::fs::create_dir_all(&none).unwrap();
    let got = cli(&["--root".to_owned(), none.display().to_string()], NOW);
    assert!(got.stderr.contains("is in no repository"), "{}", got.stderr);
}

#[test]
fn a_window_read_in_by_nobody_names_the_account_last_read_before_it() {
    let at = |utc: &'static str, account: &'static str| Reading {
        utc,
        account,
        resets: "R",
        percent: 1.0,
    };
    let readings = [
        at("2026-12-19T10:00:00Z", "Julie"),
        at("2026-12-19T11:00:00Z", "Eli"),
        at("2026-12-19T15:00:00Z", "Kim"),
    ];
    let window = ("2026-12-19T12:00:00Z", "2026-12-19T13:00:00Z");
    assert_eq!(accounts(&readings, window), ["Eli"]);
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
// Would catch a share or the median task's minutes told with no error behind them, which a look takes for certain.
#[test]
fn a_share_and_the_median_have_their_errors_over_the_tasks() {
    let rows = rows(&[
        line_of(NOW - 700, "494", &["T1"], 10.0, 1),
        line_of(NOW - 600, "494", &["T2"], 30.0, 1),
    ]);
    let read = read_of(&rows, &["T1", "T2"]);
    #[expect(clippy::cast_precision_loss, reason = "a time in seconds")]
    let now = NOW as f64;
    let said = render(&read, &rows, (now - 3600.0, now), now);
    for want in [
        "| compile | 4.0 | 10.0% ± 5.00 |\n",
        "median task by the minutes that held it up: 494 T1 (local/tooling)\n\n9.0 ± 10.00 min, ",
        "## The 90th percentile task by the minutes that held it up: 494 T2 (untagged)\n\n29.0 min, ",
    ] {
        assert!(said.contains(want), "{want}\n{said}");
    }
}
