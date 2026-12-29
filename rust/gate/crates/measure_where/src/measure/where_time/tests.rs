// The per-task tables over the scratch feature, by start and by tick, and the command line.

use karo_gate_core::ci::fixtures::task_files;
use std::collections::HashMap;
use std::fmt::Write as _;

use serde_json::{json, Value};

use super::super::feature_report::tests::{put, tree};
use super::*;

fn evs(list: &[Value]) -> Vec<Event> {
    list.iter()
        .map(|v| v.as_object().unwrap().clone().into())
        .collect()
}

fn at(hms: &str) -> String {
    format!("2026-11-01T{hms}Z")
}

// Asserts GATE_TIME_ATTRIBUTED.time_by_piece.
#[test]
fn categories_go_to_buckets_and_gaps_to_tasks() {
    for (cat, want) in [
        ("thinking", "model"),
        ("waiting: quote-check", "record/modal checks"),
        ("dispatching: review check", "record/modal checks"),
        ("dispatching: record check", "record/modal checks"),
        ("waiting: general-purpose", "other subagent"),
        ("dispatching: other subagent", "other subagent"),
        ("edit", "tools"),
        // the guard's table's buckets are columns of their own; a past log's `quick test` is tests, `gate` gate
        ("tests", "tests"),
        ("quick test", "tests"),
        ("gate", "gate"),
        ("compile", "compile"),
        // a cargo call's wait for a build slot is a column of its own
        ("waiting on a build slot", "waiting on a build slot"),
    ] {
        assert_eq!(bucket(cat), want, "{cat}");
    }
    let starts = [(1.0, "T01".to_owned()), (5.0, "T02".to_owned())];
    assert_eq!(task_at(&starts, 0.5), "-");
    assert_eq!(task_at(&starts, 5.0), "T02");
    let p = named_pattern("901");
    for (text, want) in [
        ("make tick T=T05", "T05"),
        ("git commit -m '901 T07: x'", "T07"),
        ("plan-bundle-T08 and ## T08 -", "T08"),
        ("task T09, TASK=T10", ""),
        ("T=T5", ""),
    ] {
        assert_eq!(named_task(text, &p), want, "{text}");
    }
    assert_eq!(named_task("plan-x-T11", &named_pattern("")), "T11");
    let alone = named_pattern("standalone");
    for text in [
        "make decide T=S2",
        "plan-standalone-tasks-S2",
        "standalone S2: x",
    ] {
        assert_eq!(named_task(text, &alone), "S2", "{text}");
    }
    // a Skill row under the category's old name and one under its present name are one column
    for cat in ["spec-kit step", "feature step"] {
        let row = json!({"tool": "Skill", "cat": cat})
            .as_object()
            .cloned()
            .unwrap()
            .into();
        assert_eq!(bucket(&pre_cat(&row, "done")), "feature step", "{cat}");
    }
}

// Asserts GATE_TIME_ATTRIBUTED.between_turns_apart.
#[test]
fn the_tables_book_turns_windows_and_agents() {
    let e = evs(&[
        json!({"t": at("08:00:00"), "sid": "s", "ev": "UserPromptSubmit"}),
        json!({"t": at("08:00:10"), "sid": "s", "ev": "PreToolUse", "tool": "Bash", "id": "b1", "cat": "gate"}),
        json!({"t": at("08:00:20"), "sid": "s", "ev": "PostToolUse", "tool": "Bash", "id": "b1"}),
        json!({"t": at("08:00:20"), "sid": "s", "ev": "PreToolUse", "tool": "Bash", "id": "b2"}),
        json!({"t": at("08:00:30"), "sid": "s", "ev": "Stop"}),
        json!({"t": at("08:00:40"), "sid": "s", "ev": "UserPromptSubmit", "gm": false}),
        json!({"t": at("08:00:50"), "sid": "s", "ev": "Stop"}),
        json!({"t": at("10:00:00"), "sid": "s", "ev": "UserPromptSubmit"}),
        json!({"t": at("10:00:10"), "sid": "s", "ev": "Stop"}),
        json!({"t": at("10:00:20"), "sid": "s", "ev": "UserPromptSubmit"}),
        json!({"t": at("10:00:30"), "sid": "s", "ev": "PreToolUse", "tool": "Agent", "id": "g", "agent": "spec-fidelity"}),
        json!({"t": at("10:00:31"), "sid": "s", "ev": "SubagentStart", "aid": "f", "agent": "spec-fidelity"}),
        json!({"t": at("10:00:35"), "sid": "s", "ev": "SubagentStart", "aid": "n"}),
        json!({"t": at("10:05:00"), "sid": "s", "ev": "SubagentStop", "aid": "f"}),
        json!({"t": at("10:05:01"), "sid": "s", "ev": "PostToolUse", "tool": "Agent", "id": "g", "aid": "f"}),
        json!({"t": at("10:05:02"), "sid": "s", "ev": "SubagentStop", "aid": "never"}),
        json!({"t": at("12:00:00"), "sid": "s", "ev": "Stop"}),
        json!({"t": at("12:00:01"), "sid": "s", "ev": "SubagentStop", "aid": "n"}),
    ]);
    let starts = [(0.0, "T01".to_owned())];
    let inputs = HashMap::from([("b1".to_owned(), "\"make done T=T02\"".to_owned())]);
    // the agents come from the window's `Flight`, which keeps only those a line of the feature's own log names: here, all
    let booking = Booking {
        flight: columns::flight(
            &columns::Runs::default(),
            &e,
            &e,
            ts(&at("12:00:01")).unwrap(),
        )
        .unwrap(),
        ..Booking::default()
    };
    let t = tables(&e, &starts, Some(&inputs), "901", &booking).unwrap();
    let text = render(
        &t,
        &[
            "-".to_owned(),
            "T01".to_owned(),
            "T02".to_owned(),
            "T09".to_owned(),
        ],
    );
    assert!(text.contains("| T02 | "), "{text}");
    assert!(text.contains("| all | "), "{text}");
    // by start, an agent naming no task goes to the mark (T01); the stop naming no start (`never`) is no agent
    let want = "| T01 | 2 | 124 | - | - | - | - | 0 | 0 | spec-fidelity 1, ? 1 |";
    assert!(text.contains(want), "{text}");
    assert_eq!(t.rules.items().len(), 3);
    let none = tables(&e, &starts, None, "", &Booking::default()).unwrap();
    assert_eq!(none.rules.items().len(), 1);
    for bad in [
        json!([{"t": "x", "ev": "Stop"}]),
        json!([{"t": at("08:00:00"), "sid": "s"}, {"t": at("08:00:01"), "sid": "s", "ev": "Stop"}]),
        json!([{"t": at("08:00:00"), "sid": "s", "ev": "Stop"}, {"t": at("08:00:01"), "sid": "s"}]),
        json!([{"t": at("08:00:00"), "ev": "SubagentStop", "aid": "a"}, {"t": "x", "ev": "PreToolUse", "tool": "Agent"}]),
    ] {
        assert!(tables(
            &evs(bad.as_array().unwrap()),
            &starts,
            None,
            "",
            &Booking::default()
        )
        .is_err());
    }
}

#[test]
fn ticks_make_windows() {
    let log = "@@2026-11-01T08:00:00+00:00\n+- [x] T01 a\n+- [x] T02 b\n@@2026-11-01T09:00:00Z\n+- [x] T01 again\n+- [x] T03\n@@ -1 +1 @@\n";
    let ticks = parse_ticks(log).unwrap();
    assert_eq!(ticks.len(), 3);
    assert!(parse_ticks("@@2026-13-01T08:00:00\n").is_err());
    assert_eq!(parse_ticks("+- [x] T01\n").unwrap(), Vec::new());
    let wins = tick_windows(&ticks, 0.0);
    assert_eq!(
        wins.iter().map(|w| w.2.as_str()).collect::<Vec<_>>(),
        ["T01+T02", "T03"]
    );
    assert_eq!(tick_windows(&ticks, wins[1].0 + 1.0).len(), 1);
    let alone = parse_ticks("@@2026-11-01T08:00:00Z\n+- [x] S2 a\n").unwrap();
    assert_eq!(alone[0].1, "S2");
}

// Asserts GATE_TIME_ATTRIBUTED.time_by_piece.
#[test]
fn a_transcript_names_each_calls_input() {
    let home = crate::checks::scratch("measure-where-inputs");
    let line = |v: Value| v.to_string();
    put(
        &home,
        "p/s1.jsonl",
        &[
            line(json!({"message": {"content": [{"type": "tool_use", "id": "a", "input": {"x": "caf\u{e9}", "n": 1.5}}, 5]}})),
            line(json!({"message": {"content": "a tool_use string"}, "k": "tool_use"})),
            line(json!({"message": null, "k": "tool_use"})),
            "\"tool_use\" not json".to_owned(),
            line(json!({"no": "x"})),
        ]
        .join("\n"),
    );
    let got = transcript_inputs(&["s1".to_owned(), "s2".to_owned()], &home).unwrap();
    assert_eq!(got["a"], "{\"x\": \"caf\\u00e9\", \"n\": 1.5}");
    for bad in [
        "[\"tool_use\"]",
        r#"{"message": "x", "k": "tool_use"}"#,
        r#"{"message": {"content": 5}, "k": "tool_use"}"#,
        r#"{"message": {"content": true}, "k": "tool_use"}"#,
    ] {
        put(&home, "p/s3.jsonl", bad);
        assert!(transcript_inputs(&["s3".to_owned()], &home).is_err());
    }
    put(
        &home,
        "p/s3.jsonl",
        r#"{"message": {"content": 0}, "k": "tool_use"}"#,
    );
    assert!(transcript_inputs(&["s3".to_owned()], &home)
        .unwrap()
        .is_empty());
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

// Asserts GATE_TIME_ATTRIBUTED.time_by_piece.
#[test]
fn the_command_line_books_by_start_or_by_tick() {
    let d = tree("measure-where-cli");
    let root = d.display().to_string();
    let projects = d.join("home");
    assert_eq!(cli(&[], &projects).code, 2);
    assert_eq!(cli(&args(&["901", "--nope"]), &projects).code, 2);
    let missing = cli(&args(&["903", "--root", &root]), &projects);
    assert_eq!(
        (missing.code, missing.stderr.as_str()),
        (2, "where-time: no feature 903\n")
    );
    assert_eq!(cli(&args(&["x", "--root", &root]), &projects).code, 1);
    let log = d.join(".git/karo-events/901-s.jsonl");
    let mut text = std::fs::read_to_string(&log).unwrap();
    let _ = write!(
        text,
        "{}\n{}\n",
        json!({"t": at("07:00:00"), "sid": "z", "ev": "SubagentStart", "aid": "zz", "agent": "k"}),
        json!({"t": at("07:00:00"), "sid": "z", "ev": "SubagentStop", "aid": "zz"})
    );
    std::fs::write(&log, text).unwrap();
    let by_start = cli(&args(&["901", "--root", &root]), &projects);
    assert_eq!(by_start.code, 0);
    assert!(
        by_start.stdout.contains("\nbooked by: "),
        "{}",
        by_start.stdout
    );
    let since = cli(
        &args(&["901", "--root", &root, "--since", "2026-11-01T08:10:00Z"]),
        &projects,
    );
    assert_eq!(since.code, 0);
    // the standalone tasks' home is asked for by its word
    let alone = cli(
        &args(&["standalone", "--root", &root, "--by-tick"]),
        &projects,
    );
    assert_eq!(alone.code, 0, "{}", alone.stderr);
    let by_tick = cli(&args(&["901", "--root", &root, "--by-tick"]), &projects);
    assert!(
        by_tick
            .stdout
            .contains("| window | from (UTC) | to (UTC) | wall minutes |"),
        "{}",
        by_tick.stdout
    );
    assert_eq!(
        cli(
            &args(&[
                "901",
                "--root",
                &root,
                "--by-tick",
                "--since",
                "2026-11-01T08:00:00Z"
            ]),
            &projects,
        )
        .code,
        0
    );
    put(
        &d,
        ".git/task-starts.jsonl",
        &format!(
            "{}\n{}\n",
            json!({"feature": "901-s", "task": 5, "utc": at("08:00:00")}),
            json!({"feature": "x"})
        ),
    );
    assert_eq!(cli(&args(&["901", "--root", &root]), &projects).code, 0);
    for bad in ["{", "[1]", r#"{"feature": "901-s", "task": "T1"}"#] {
        put(&d, ".git/task-starts.jsonl", bad);
        assert_eq!(cli(&args(&["901", "--root", &root]), &projects).code, 1);
    }
    put(
        &d,
        ".git/task-starts.jsonl",
        r#"{"feature": "901-s", "task": "T1", "utc": 5}"#,
    );
    assert_eq!(
        cli(
            &args(&["901", "--root", &root, "--since", "2026"]),
            &projects,
        )
        .code,
        1
    );
    // outside any repository the root is taken as given, and there are no starts
    let bare = crate::checks::scratch("measure-where-bare");
    std::fs::create_dir_all(bare.join("specs/open/features/901-s")).unwrap();
    assert_eq!(
        cli(
            &args(&["901", "--root", &bare.display().to_string()]),
            &projects,
        )
        .code,
        0
    );
}

// A row naming no event - `{"t", "sid": "", "ev": ""}`, which a test's empty payload once wrote into the real log - is no session. Read
// as one, the gaps between such rows are booked as "idle" minutes while the one real session works without a break.
#[test]
fn a_row_naming_no_event_is_no_session() {
    let d = crate::checks::scratch("measure-where-blank");
    let mut text = String::new();
    for m in (0..=240).step_by(10) {
        let t = format!("2026-11-19T{:02}:{:02}:00Z", 3 + m / 60, m % 60);
        let _ = writeln!(
            text,
            "{}",
            json!({"t": t, "sid": "s", "ev": "PreToolUse", "tool": "Bash", "id": format!("b{m}"), "cat": "other tool"})
        );
    }
    for blank in [
        json!({"t": "2026-11-19T03:53:41.707Z", "sid": "", "ev": ""}),
        json!({"t": "2026-11-19T06:16:33.648Z", "sid": "", "ev": ""}),
        json!({"t": "2026-11-19T06:20:00.000Z", "sid": "", "ev": "", "tool": "Bash", "id": "", "cat": "other tool"}),
    ] {
        let _ = writeln!(text, "{blank}");
    }
    let log = d.join("449-x.jsonl");
    std::fs::write(&log, text).unwrap();
    let events = super::super::events::load_events(&[log], &[], "2026-11-19", "").unwrap();
    let t = tables(
        &events,
        &[(0.0, "T187".to_owned())],
        None,
        "449",
        &Booking::default(),
    )
    .unwrap();
    let idle: f64 = t.time.iter().map(|(_, c)| c.get(&"idle".to_owned())).sum();
    let all: f64 = t.time.iter().map(|(_, c)| total(c)).sum();
    assert_eq!(format!("{idle} {}", all / 60.0), "0 240");
    assert!(events.iter().all(|e| s(e, "sid") == "s"));
}

// The mark at an instant is the same with SINCE as without: were the task starts before SINCE cut, the stretch from SINCE to the first
// start after it would go to `-`, though a task was at hand.
// Asserts GATE_TIME_ATTRIBUTED.time_by_piece.
#[test]
fn since_keeps_the_task_active_when_it_opens() {
    let d = tree("measure-where-since-mark");
    let root = d.display().to_string();
    put(
        &d,
        ".git/karo-events/901-s.jsonl",
        &format!(
            "{}\n{}\n{}\n",
            json!({"t": at("09:00:00"), "sid": "q", "ev": "UserPromptSubmit", "gm": true}),
            json!({"t": at("09:10:00"), "sid": "q", "ev": "PreToolUse", "tool": "Bash", "id": "q1", "cat": "other tool"}),
            json!({"t": at("09:20:00"), "sid": "q", "ev": "Stop"})
        ),
    );
    put(
        &d,
        ".git/task-starts.jsonl",
        &format!(
            "{}\n{}\n{}\n",
            json!({"feature": "901-s", "task": "T04", "utc": at("06:00:00")}),
            json!({"feature": "901-s", "task": "T05", "utc": at("07:00:00")}),
            json!({"feature": "901-s", "task": "T06", "utc": at("09:05:00")})
        ),
    );
    let projects = d.join("home");
    for since in [String::new(), at("08:00:00")] {
        let mut a = args(&["901", "--root", &root]);
        if !since.is_empty() {
            a.extend(args(&["--since", &since]));
        }
        let got = cli(&a, &projects).stdout;
        let rows: Vec<&str> = got.lines().filter_map(|l| l.split(" | ").next()).collect();
        assert_eq!(rows[2..5], ["| T05", "| T06", "| all"], "{got}");
    }
}

// A date-only SINCE cuts the task starts by the text comparison that cuts the events. Read as a time instead it would be the machine's
// local midnight, which west of UTC falls hours later and loses the starts between; so on a machine at UTC this case cannot fail that
// way.
#[test]
fn a_date_only_since_cuts_the_starts_as_it_cuts_the_events() {
    let d = tree("measure-where-since-date");
    let root = d.display().to_string();
    let t = |hms: &str| format!("2026-11-01T{hms}Z");
    put(
        &d,
        ".git/karo-events/901-s.jsonl",
        &format!(
            "{}\n{}\n{}\n",
            json!({"t": t("00:30:00"), "sid": "q", "ev": "UserPromptSubmit", "gm": true}),
            json!({"t": t("00:40:00"), "sid": "q", "ev": "PreToolUse", "tool": "Bash", "id": "q1", "cat": "other tool"}),
            json!({"t": t("00:50:00"), "sid": "q", "ev": "Stop"})
        ),
    );
    put(
        &d,
        ".git/task-starts.jsonl",
        &format!(
            "{}\n{}\n",
            json!({"feature": "901-s", "task": "T04", "utc": "2026-10-31T22:00:00Z"}),
            json!({"feature": "901-s", "task": "T05", "utc": t("00:35:00")})
        ),
    );
    let a = args(&["901", "--root", &root, "--since", "2026-11-01"]);
    let got = cli(&a, &d.join("home")).stdout;
    let rows: Vec<&str> = got.lines().filter_map(|l| l.split(" | ").next()).collect();
    assert_eq!(rows[2..5], ["| T04", "| T05", "| all"], "{got}");
}

// A night with the GM away is not a stall. The turn ended with its final report and no background agent pending; the `SubagentStop`
// three minutes later is untyped with no `SubagentStart` - the harness's own away-summary agent - and the next prompt is the GM's.
// Asserts GATE_TIME_ATTRIBUTED.between_turns_apart.
#[test]
fn the_seventeenth_was_the_gm_away() {
    let e = evs(&[
        json!({"t": "2026-11-17T18:47:41.389Z", "sid": "c", "ev": "PreToolUse", "tool": "Bash", "id": "x", "cat": "other tool"}),
        json!({"t": "2026-11-17T18:47:47.404Z", "sid": "c", "ev": "PostToolUse", "tool": "Bash", "id": "x"}),
        json!({"t": "2026-11-17T18:48:10.534Z", "sid": "c", "ev": "Stop"}),
        json!({"t": "2026-11-17T18:51:12.528Z", "sid": "c", "ev": "SubagentStop", "agent": "", "aid": "aa885370bae495493"}),
        json!({"t": "2026-11-18T00:24:14.265Z", "sid": "c", "ev": "UserPromptSubmit", "gm": true}),
    ]);
    let t = tables(&e, &[], None, "449", &Booking::default()).unwrap();
    let c = row(&t.time, "-").unwrap();
    assert_eq!(format!("{}", c.get(&"idle".to_owned())), "0");
    assert_eq!(
        format!("{:.2}", c.get(&GM_AWAY.to_owned()) / 60.0),
        "336.06"
    );
    assert!(t.spent.is_empty());
}

// Two line kinds that are no events of a session - a background run's `BgEnd` and a make run's `Phase` - change only the runs table's
// rows and footnote here, in `make where-time` and in `make feature-report`, which reads through it. Read as events, a `Phase` line
// inside a Bash call would split the call's gap and book its rest to whatever the gap after a `Phase` is, a `BgEnd` would split a wait
// between turns, and a `Phase` line with no session would form a session of its own.
// Asserts GATE_TIME_ATTRIBUTED.between_turns_apart.
#[test]
fn a_background_end_and_a_phase_line_leave_the_tables_as_they_were() {
    let d = tree("measure-where-aside");
    let root = d.display().to_string();
    let e = super::super::feature_report::tests::env(&d);
    let tables = || {
        let where_time = cli(&args(&["901", "--root", &root]), &d.join("home"));
        let report = super::super::feature_report::cli(&args(&["--root", &root, "901"]), &e);
        assert_eq!((where_time.code, report.code), (0, 0));
        // the report's own build time is the one line that differs run to run
        let report: Vec<String> = report
            .stdout
            .lines()
            .filter(|l| !l.starts_with("This report took"))
            .map(str::to_owned)
            .collect();
        (where_time.stdout, report)
    };
    let before = tables();
    let log = d.join(".git/karo-events/901-s.jsonl");
    let mut text = std::fs::read_to_string(&log).unwrap();
    for line in [
        // inside the Bash call b1 (08:03:00 to 08:04:00)
        json!({"t": at("08:03:30"), "sid": "s", "ev": "Phase", "src": "rust", "step": "build", "crates": ["rust/guard"], "t0": at("08:03:01"), "t1": at("08:03:30"), "code": 0}),
        // in the wait between the Stop at 08:05:03 and the agent's stop at 08:15:00
        json!({"t": at("08:10:00"), "sid": "s", "ev": "BgEnd", "id": "b1", "bg": "bx1", "status": "completed", "exit": 0, "make": "map", "cat": "tests", "t0": at("08:03:00")}),
        // a gate tool's line with no session to name
        json!({"t": at("09:30:00"), "sid": "", "ev": "Phase", "src": "rust", "step": "test", "crates": ["rust/guard"], "t0": at("09:29:00"), "t1": at("09:30:00"), "code": 0}),
    ] {
        let _ = writeln!(text, "{line}");
    }
    std::fs::write(&log, text).unwrap();
    let after = tables();
    let changed: Vec<(&str, &str)> = before
        .0
        .lines()
        .zip(after.0.lines())
        .filter(|(b, a)| b != a)
        .collect();
    let report: Vec<(&str, &str)> = before
        .1
        .iter()
        .zip(&after.1)
        .filter(|(b, a)| b != a)
        .map(|(b, a)| (b.as_str(), a.as_str()))
        .collect();
    assert_eq!(report, changed);
    // the build phase inside b1 is read: 29 of its 60 s are compile (the runs table; the wall-clock table's minutes round alike)
    let row = |x: &str| {
        format!(
            "| {x} | 1 | 1.0 | 0.5 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |"
        )
    };
    let was = |x: &str| {
        format!(
            "| {x} | 1 | 1.0 | 1.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |"
        )
    };
    // the session-less `test` phase has a category, so, held by no run, it is counted loose
    let foot = |n: &str| {
        format!("runs: 1 Bash calls of every session and agent (0 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 0 refused before running; phases tied to no run: {n} min)")
    };
    assert_eq!(
        changed,
        [
            (was("T01").as_str(), row("T01").as_str()),
            (was("all").as_str(), row("all").as_str()),
            (foot("0 (0.0").as_str(), foot("1 (1.0").as_str())
        ]
    );
}

// One window's log through the command line. The main session's `make static` (its frozen `cat` "other tool", a past log's) is re-booked
// tests by its `make`, its 240 s of compile phases split out of its 360 s; a builder's call inside it does not cut it, and the
// builder's calls after the `Stop` keep the wait on work open to the last of them. THE RUNS TABLE books every Bash call of the session
// and its builder by its line's task: a background `rust-test` ends at its enqueue row (08:09:00), not its `BgEnd` (08:15:00); a
// background `land` with no enqueue row at its `BgEnd`; a builder's `hamlet` at the `TaskStop` that stopped it; one with none open to
// `UNTIL=`; a goal-less make is the Makefile's default goal (`done`, gate); a past log's `quick test` is tests; a call running at
// `UNTIL=` is clipped there; a refused call and a phase of no run counted.
// Asserts GATE_TIME_ATTRIBUTED.compile_by_crate.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one window's log, its lines in time order, and its tables"
)]
fn the_columns_book_make_runs_compile_and_until() {
    let d = crate::checks::scratch("measure-where-columns");
    karo_gate_core::ci::fixtures::held(&d, &[]);
    task_files(
        &d.join("specs/open/features/901-s"),
        "- [ ] T05\n- [ ] T06\n",
    );
    put(&d, "Makefile", "include $(MAKE_PARTS)x.mk\n");
    put(
        &d,
        "scripts/make/x.mk",
        "# the operations\nX := 1\n.PHONY: done\ndone:   ## the gate\n\t@true\nquick:\n",
    );
    put(
        &d,
        ".git/task-starts.jsonl",
        &format!(
            "{}\n",
            json!({"feature": "901-s", "task": "T05", "utc": at("07:59:00")})
        ),
    );
    let pre = |t: &str, id: &str, extra: Value| {
        let mut v = json!({"t": at(t), "sid": "s", "ev": "PreToolUse", "tool": "Bash", "id": id});
        v.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        v
    };
    let post = |t: &str, id: &str, bg: &str| {
        let mut v = json!({"t": at(t), "sid": "s", "ev": "PostToolUse", "tool": "Bash", "id": id});
        if !bg.is_empty() {
            v["bg"] = json!(bg);
        }
        v
    };
    let postb = |t: &str, id: &str, bg: &str| {
        let mut v = post(t, id, bg);
        v["by"] = json!("a1");
        v
    };
    let phase = |step: &str, make: &str, task: &str, t0: &str, t1: &str| json!({"t": at(t1), "sid": "s", "ev": "Phase", "src": "rust", "step": step, "crates": ["rust/guard"], "t0": at(t0), "t1": at(t1), "code": 0, "make": make, "task": task});
    let b = |task: &str| json!({"by": "a1", "task": task});
    let mk = |make: &str, cat: &str| json!({"make": make, "cat": cat, "by": "a1", "task": "T06"});
    let lines = [
        json!({"t": at("07:59:10"), "sid": "s", "ev": "UserPromptSubmit"}),
        pre(
            "08:00:10",
            "toolu_m1",
            json!({"make": "static", "cat": "other tool"}),
        ),
        phase("build", "static", "", "08:00:11", "08:02:11"),
        phase("cover-build", "static", "", "08:01:11", "08:04:11"),
        phase("test", "static", "", "08:04:11", "08:06:00"),
        pre("08:03:00", "toolu_x0", mk("claims-owed", "review")),
        postb("08:03:20", "toolu_x0", ""),
        post("08:06:10", "toolu_m1", ""),
        pre(
            "08:06:10",
            "toolu_m2",
            json!({"make": "rust-test", "cat": "tests"}),
        ),
        post("08:06:11", "toolu_m2", "b2"),
        pre(
            "08:06:20",
            "toolu_m3",
            json!({"make": "land", "cat": "land"}),
        ),
        post("08:06:21", "toolu_m3", "b3"),
        json!({"t": at("08:06:40"), "sid": "s", "ev": "Stop"}),
        pre("08:07:00", "toolu_x1", mk("hooks-test", "tests")),
        postb("08:08:00", "toolu_x1", ""),
        pre(
            "08:08:00",
            "toolu_x2",
            json!({"cat": "quick test", "by": "a1", "task": "T06"}),
        ),
        postb("08:08:30", "toolu_x2", ""),
        pre("08:09:00", "toolu_x3", mk(".DEFAULT_GOAL", "other tool")),
        postb("08:09:10", "toolu_x3", ""),
        pre("08:09:30", "toolu_x4", mk("static", "tests")),
        postb("08:09:31", "toolu_x4", "b4"),
        phase("build", "static", "T06", "08:10:00", "08:11:00"),
        pre("08:10:00", "toolu_x5", b("T06")),
        json!({"t": at("08:12:00"), "sid": "s", "ev": "BgEnd", "id": "toolu_m3", "bg": "b3", "status": "completed", "exit": 0, "make": "land", "t0": at("08:06:20")}),
        pre("08:11:00", "toolu_x7", mk("hamlet", "tests")),
        postb("08:11:01", "toolu_x7", "b7"),
        phase("cover-build", "map", "", "08:12:00", "08:13:00"),
        json!({"t": at("08:14:00"), "sid": "s", "ev": "PreToolUse", "tool": "TaskStop", "id": "toolu_k1", "by": "a1"}),
        json!({"t": at("08:15:00"), "sid": "s", "ev": "BgEnd", "id": "toolu_m2", "bg": "b2", "status": "completed", "exit": 0, "make": "rust-test", "t0": at("08:06:10")}),
        pre("08:19:00", "toolu_x6", mk("quick", "tests")),
        postb("08:25:00", "toolu_x6", ""),
        json!({"t": at("08:30:00"), "sid": "s", "ev": "UserPromptSubmit", "gm": false}),
    ];
    let log: String = lines.iter().map(|l| l.to_string() + "\n").collect();
    put(&d, ".git/karo-events/901-s.jsonl", &log);
    crate::layout_world::coordinator_of(&d);
    let queued = json!({"type": "queue-operation", "operation": "enqueue", "timestamp": at("08:09:00"), "content": "<task-notification>\n<task-id>b2</task-id>\n<tool-use-id>toolu_m2</tool-use-id>\n<status>completed</status>\n</task-notification>"});
    put(&d, "home/-proj/s.jsonl", &format!("{queued}\n"));
    let stop = json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "toolu_k1", "name": "TaskStop", "input": {"task_id": "b7"}}]}});
    put(
        &d,
        "home/-proj/s/subagents/agent-a1.jsonl",
        &format!("{stop}\n"),
    );
    let root = d.display().to_string();
    let r = cli(
        &args(&["901", "--root", &root, "--until", "2026-11-01T08:20:00Z"]),
        &d.join("home"),
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    let out = &r.stdout;
    for want in [
        "| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run |",
        // the wait from the 08:06:40 `Stop` (it names no `inflight`) booked to the session's own runs in flight: the landing to its
        // `BgEnd` at 08:12, outranking the `rust-test` beside it, the rest to the last line (08:19) held by the agent `a1`, whose own
        // lines with no start line logged are a span of it, an agent of no known kind
        "| T05 | 20 | 1 | 2 | 4 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 7 | 0 | 0 | 0 | 0 |",
        "a background shell 5 min, an agent 7 min, a monitor alone 0 min, none 0 min (feature 451 T09)",
        "| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |",
        "| T05 | 3 | 14.5 | 4.8 | 4.0 | 0.0 | 0.0 | 0.0 | 0.0 | 5.7 | 0.0 | 0.0 | 0.0 | 0.0 | 8.5 |",
        "| T06 | 7 | 16.5 | 15.0 | 1.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.3 | 0.0 | 0.0 | 0.0 | 13.5 |",
        "| all | 10 | 31.0 | 19.8 | 5.0 | 0.0 | 0.0 | 0.0 | 0.2 | 5.7 | 0.3 | 0.0 | 0.0 | 0.0 | 22.0 |",
        "runs: 10 Bash calls of every session and agent (4 in the background, 1 open at the window's end)",
        "; 1 refused before running; phases tied to no run: 1 (1.0 min)",
    ] {
        assert!(out.contains(want), "{want}\n{out}");
    }
}

// On the critical path a foreground landing launched behind `make claims-owed` is booked land by its `makes`, and the gap it holds
// splits into compile, the landing's gate (less that compile) and land, summing to the gap.
// Asserts GATE_TIME_ATTRIBUTED.compile_by_crate.
#[test]
fn a_landing_call_books_land_and_splits_its_gate() {
    let tool = json!({"tool": "Bash", "id": "toolu_l", "cat": "review", "makes": ["claims-owed", "land"], "make": "claims-owed"});
    let line = |t: &str, ev: &str| {
        let mut v = json!({"t": at(t), "sid": "s", "ev": ev});
        v.as_object_mut()
            .unwrap()
            .extend(tool.as_object().unwrap().clone());
        v
    };
    let lines = evs(&[
        json!({"t": at("08:00:00"), "sid": "s", "ev": "UserPromptSubmit"}),
        line("08:00:00", "PreToolUse"),
        line("08:10:00", "PostToolUse"),
        json!({"t": at("08:10:30"), "sid": "s", "ev": "Stop"}),
    ]);
    let aside = evs(&[
        json!({"ev": "Phase", "src": "land", "sid": "s", "step": "gate", "make": "land", "task": "T07", "t0": at("08:01:00"), "t1": at("08:06:00")}),
        json!({"ev": "Phase", "src": "rust", "sid": "s", "step": "build", "make": "land", "task": "T07", "t0": at("08:01:00"), "t1": at("08:02:00")}),
    ]);
    let (none, no_stops) = (HashMap::new(), HashMap::new());
    let window = columns::Window {
        stopped: &no_stops,
        queued: &HashMap::new(),
        end: ts(&at("09:00:00")).unwrap(),
        enqueued: &none,
        goal: "",
    };
    let ran = columns::runs(&lines, &aside, &[], &window).unwrap();
    let booking = Booking {
        splits: columns::splits_by_id(&ran),
        goal: String::new(),
        ..Booking::default()
    };
    let tabs = tables(&lines, &[], None, "451", &booking).unwrap();
    let c = row(&tabs.time, "-").unwrap();
    let got: Vec<f64> = ["land", "gate", "compile", "review"]
        .iter()
        .map(|k| c.get(&(*k).to_owned()))
        .collect();
    assert_eq!(got, [300.0, 240.0, 60.0, 0.0]);
}

// A background builder's `SubagentStop` while the main session's own `make static` runs leaves the rest of the call booked to the
// call, not to the model: the session is still in it.
// Asserts GATE_TIME_ATTRIBUTED.time_by_piece.
#[test]
fn a_builders_stop_inside_a_call_keeps_the_call() {
    let e = evs(&[
        json!({"t": at("08:00:00"), "sid": "s", "ev": "UserPromptSubmit"}),
        json!({"t": at("08:00:00"), "sid": "s", "ev": "PreToolUse", "tool": "Bash", "id": "x", "make": "static"}),
        json!({"t": at("08:01:00"), "sid": "s", "ev": "SubagentStop", "aid": "a1", "agent": "general-purpose"}),
        json!({"t": at("08:02:00"), "sid": "s", "ev": "SubagentStart", "aid": "a2", "agent": "general-purpose"}),
        json!({"t": at("08:05:00"), "sid": "s", "ev": "PostToolUse", "tool": "Bash", "id": "x", "make": "static"}),
        json!({"t": at("08:05:30"), "sid": "s", "ev": "Stop"}),
    ]);
    let t = tables(&e, &[], None, "451", &Booking::default()).unwrap();
    let c = row(&t.time, "-").unwrap();
    let got: Vec<f64> = ["tests", "model"]
        .iter()
        .map(|k| c.get(&(*k).to_owned()))
        .collect();
    assert_eq!(got, [300.0, 30.0]);
    // a background agent's launch: its `PostToolUse` and `SubagentStart` share a millisecond, and the session then thinks. The zero gap
    // must still move the session's state on, or all its thinking goes to `other subagent`
    let e = evs(&[
        json!({"t": at("08:00:00"), "sid": "s", "ev": "UserPromptSubmit"}),
        json!({"t": at("08:00:00"), "sid": "s", "ev": "PreToolUse", "tool": "Agent", "id": "g", "cat": "other subagent"}),
        json!({"t": at("08:00:01"), "sid": "s", "ev": "PostToolUse", "tool": "Agent", "id": "g", "cat": "other subagent"}),
        json!({"t": at("08:00:01"), "sid": "s", "ev": "SubagentStart", "aid": "a3", "agent": "general-purpose"}),
        json!({"t": at("08:10:01"), "sid": "s", "ev": "Stop"}),
    ]);
    let t = tables(&e, &[], None, "451", &Booking::default()).unwrap();
    let c = row(&t.time, "-").unwrap();
    let got: Vec<f64> = ["model", "other subagent"]
        .iter()
        .map(|k| c.get(&(*k).to_owned()))
        .collect();
    assert_eq!(got, [600.0, 1.0]);
}

// A start undone by `make task-unstart` is no start of the feature - no window opens on it.
#[test]
fn a_start_undone_opens_no_window() {
    let d = tree("measure-where-unstart");
    put(
        &d,
        ".git/task-starts.jsonl",
        &format!(
            "{}\n{}\n{}\n",
            json!({"feature": "901-s", "task": "T04", "utc": at("06:00:00")}),
            json!({"feature": "901-s", "task": "T05", "utc": at("07:00:00")}),
            json!({"unstart": {"feature": "901-s", "task": "T05"}, "tree": "/t", "utc": at("07:01:00")})
        ),
    );
    let live = starts(&d, "901-s", "").unwrap();
    assert_eq!(
        live.iter().map(|s| s.1.as_str()).collect::<Vec<_>>(),
        ["T04"]
    );
}

// `make where-time` (and `make feature-report` through it) reads a pool tree's `Phase` line by the task the pool's log says held the
// tree. Two builders are each inside a `make builder-checks`; the build line of T05's tree carries T07, a stale start's task, and by
// that alone would tie to the run begun last, T06's.
// Asserts GATE_TIME_ATTRIBUTED.compile_by_crate.
#[test]
fn a_pool_tree_s_phase_is_tied_to_its_holder_s_run() {
    let d = crate::checks::scratch("measure-where-pool");
    karo_gate_core::ci::fixtures::held(&d, &[]);
    task_files(
        &d.join("specs/open/features/901-s"),
        "- [ ] T05\n- [ ] T06\n",
    );
    put(
        &d,
        ".git/builder-pool.log",
        &format!(
            "{}\n",
            json!({"utc": at("07:59:00"), "event": "take", "tree": "/c/pool-a", "detail": "901 T05"})
        ),
    );
    let call = |ev: &str, t: &str, id: &str, by: &str, task: &str| json!({"t": at(t), "sid": "s", "ev": ev, "tool": "Bash", "id": id, "make": "builder-checks", "by": by, "task": task});
    let lines = [
        json!({"t": at("07:59:10"), "sid": "s", "ev": "UserPromptSubmit"}),
        call("PreToolUse", "08:00:00", "toolu_c1", "a1", "T05"),
        call("PreToolUse", "08:00:30", "toolu_c2", "a2", "T06"),
        json!({"t": at("08:02:00"), "sid": "s", "ev": "Phase", "src": "rust", "step": "build", "t0": at("08:01:00"), "t1": at("08:02:00"), "code": 0, "make": "builder-checks", "clone": "/c/pool-a", "task": "T07"}),
        call("PostToolUse", "08:03:00", "toolu_c1", "a1", "T05"),
        call("PostToolUse", "08:03:00", "toolu_c2", "a2", "T06"),
        json!({"t": at("08:04:00"), "sid": "s", "ev": "UserPromptSubmit", "gm": false}),
    ];
    let log: String = lines.iter().map(|l| l.to_string() + "\n").collect();
    put(&d, ".git/karo-events/901-s.jsonl", &log);
    crate::layout_world::coordinator_of(&d);
    let root = d.display().to_string();
    let r = cli(&args(&["901", "--root", &root]), &d.join("home"));
    assert_eq!(r.code, 0, "{}", r.stderr);
    let out = &r.stdout;
    for want in [
        "| T05 | 1 | 3.0 | 0.0 | 1.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.0 | 0.0 |",
        "| T06 | 1 | 2.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.5 | 0.0 |",
        "| all | 2 | 5.5 | 0.0 | 1.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 4.5 | 0.0 |",
    ] {
        assert!(out.contains(want), "{want}\n{out}");
    }
}

// A background run that died with no notice ends at its session's first `Stop` or `SubagentStop` after its launch whose `inflight` list
// leaves it out, never at the window's end; one every such line names, or one no such line follows, stays open to the window's end; a
// line before the launch's `PostToolUse` bounds nothing.
#[test]
fn a_dead_background_run_ends_at_the_first_stop_that_leaves_it_out() {
    let bash = |t: &str, ev: &str, id: &str, bg: &str| json!({"t": at(t), "sid": "s", "ev": ev, "tool": "Bash", "id": id, "bg": bg, "make": "map"});
    let lines = evs(&[
        bash("08:00:00", "PreToolUse", "d", ""),
        json!({"t": at("08:00:00.500"), "sid": "s", "ev": "SubagentStop", "aid": "a0", "inflight": []}),
        bash("08:00:01", "PostToolUse", "d", "bd"),
        bash("08:00:02", "PreToolUse", "k", ""),
        bash("08:00:03", "PostToolUse", "k", "bk"),
        json!({"t": at("08:01:00"), "sid": "s", "ev": "SubagentStop", "aid": "a1", "inflight": [{"id": "bd", "type": "shell"}, {"id": "bk", "type": "shell"}]}),
        json!({"t": at("08:02:00"), "sid": "o", "ev": "Stop", "inflight": []}),
        json!({"t": at("08:03:00"), "sid": "s", "ev": "Stop", "inflight": [{"id": "bk", "type": "shell"}]}),
        json!({"t": at("08:04:00"), "sid": "s", "ev": "Stop"}),
        json!({"t": at("08:05:00"), "sid": "s", "ev": "Stop", "inflight": []}),
        bash("08:06:00", "PreToolUse", "l", ""),
        bash("08:06:01", "PostToolUse", "l", "bl"),
    ]);
    let none = HashMap::new();
    let window = columns::Window {
        stopped: &HashMap::new(),
        queued: &none,
        end: ts(&at("09:00:00")).unwrap(),
        enqueued: &none,
        goal: "",
    };
    let ran = columns::runs(&lines, &[], &[], &window).unwrap();
    let got: Vec<(&str, f64, bool)> = ran
        .runs
        .iter()
        .map(|r| (r.id.as_str(), r.t1 - r.t0, r.open))
        .collect();
    // `d` ends at 08:03 (the first of its session's lists to leave it out), `k` at 08:05, `l` open to 09:00
    assert_eq!(
        got,
        [
            ("d", 180.0, false),
            ("k", 298.0, false),
            ("l", 3240.0, true)
        ]
    );
}

// Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
// Catches a mistyped root answered as a feature that took no time.
#[test]
fn a_root_that_is_not_there_is_refused() {
    let said = cli(
        &args(&["standalone", "--root", "/nonexistent/at/all"]),
        Path::new("/nonexistent"),
    );
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
    assert!(said.stderr.starts_with("FileNotFoundError"));
}
