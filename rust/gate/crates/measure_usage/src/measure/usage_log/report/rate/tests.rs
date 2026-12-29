// The week's points risen an hour, over logs written here.

use karo_os::iso::utc;
use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::super::super::tests::{put, NOW};
use super::super::super::FILE;
use super::*;

// The week that resets a day after NOW, and one that began an hour before it.
const DAY: u64 = 86_400;
const RUNNING: u64 = NOW + DAY;
const BEGUN: u64 = NOW - 3600 + 7 * DAY;

// A reading `ago` seconds before NOW, of `name`'s week that resets at `resets`.
fn at(ago: u64, name: &str, resets: u64, percent: u64) -> Value {
    json!({"utc": utc(NOW - ago), "read": utc(NOW - ago), "percent": percent, "resets": utc(resets), "account": {"name": name}})
}

fn task(ago: u64, id: &str) -> Value {
    json!({"utc": utc(NOW - ago), "feature": "standalone", "tasks": [id]})
}

fn with(mut row: Value, key: &str, v: Value) -> Value {
    row[key] = v;
    row
}

// The report of the last `hours` of the log `each`, and why it has no number.
fn over(hours: u64, each: &[Value]) -> (String, Option<String>) {
    let rows: Vec<Row> = each
        .iter()
        .map(|r| r.as_object().unwrap().clone())
        .collect();
    render(&rows, (secs(NOW - hours * 3600), secs(NOW)))
}

fn number(hours: u64, each: &[Value]) -> String {
    let (out, why) = over(hours, each);
    assert_eq!(why, None);
    out.lines().next_back().unwrap().to_owned()
}

// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn every_accounts_rise_is_added_and_a_reset_neither_hides_nor_makes_one() {
    let eli = |ago, percent| at(ago, "Eli", RUNNING, percent);
    let julie = |ago, percent| at(ago, "Julie", RUNNING + 60, percent);
    let new = |ago, percent| at(ago, "Eli", BEGUN, percent);
    let old = |ago, percent| at(ago, "Eli", NOW - 3600, percent);
    let cases: &[(&str, &[Value], &str)] = &[
        (
            "two accounts, turn about",
            &[
                eli(15_000, 10),
                julie(14_900, 50),
                eli(9000, 14),
                julie(5000, 53),
                eli(60, 15),
            ],
            "NUMBER 2.00 WORK 0",
        ),
        (
            "a week that ended in the stretch and one that began in it, at 0",
            &[old(15_000, 90), old(4000, 96), new(3000, 2), new(60, 6)],
            "NUMBER 3.00 WORK 0",
        ),
        (
            "an account's week named for another's login by its fewest lines",
            &[at(15_000, "Julie", RUNNING, 10), eli(9000, 12), eli(60, 14)],
            "NUMBER 1.00 WORK 0",
        ),
        (
            "two sessions' figures, the old one far below, turn about past half an hour",
            &[
                eli(15_000, 40),
                eli(12_000, 30),
                eli(8000, 37),
                eli(7990, 40),
                eli(7980, 30),
                eli(7000, 41),
                eli(6990, 30),
                eli(60, 44),
            ],
            "NUMBER 1.00 WORK 0",
        ),
        (
            "a week set back before its end: 98 to 100, then 0 to 6",
            &[eli(15_000, 98), eli(9000, 100), eli(8000, 0), eli(60, 6)],
            "NUMBER 2.00 WORK 0",
        ),
        (
            "a line written out of its turn counts when it was read",
            &[
                eli(15_000, 10),
                eli(60, 20),
                with(eli(14_500, 18), "utc", json!(utc(NOW - 30))),
            ],
            "NUMBER 0.50 WORK 0",
        ),
        (
            "nothing read past the end, of a line written before it",
            &[
                eli(15_000, 10),
                eli(60, 14),
                with(eli(0, 90), "read", json!(utc(NOW + 1))),
            ],
            "NUMBER 1.00 WORK 0",
        ),
        (
            "a filled line's percentage and one not known are no readings",
            &[
                eli(15_000, 10),
                with(eli(600, 90), "filled", json!(true)),
                with(eli(500, 0), "percent", json!("unknown")),
                with(eli(400, 80), "read", json!("unknown")),
                eli(60, 14),
            ],
            "NUMBER 1.00 WORK 0",
        ),
    ];
    for (what, log, wanted) in cases {
        assert_eq!(number(4, log), *wanted, "{what}");
    }
}

// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_finished_task_counts_once_however_often_its_line_was_written() {
    let log = [
        at(15_000, "Eli", RUNNING, 10),
        at(60, "Eli", RUNNING, 10),
        task(14_401, "S0"),
        task(500, "S0"),
        task(9000, "S1"),
        with(task(9000, "S1"), "filled", json!(true)),
        task(8000, "S1"),
        with(task(7000, "S2"), "after", json!(utc(NOW - 16_000))),
        task(100, "S3"),
    ];
    assert_eq!(number(4, &log), "NUMBER 0.00 WORK 2");
}

// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_stretch_with_no_reading_or_none_near_its_end_has_no_number() {
    let early = at(15_000, "Eli", RUNNING, 10);
    let cases: &[(&[Value], &str)] = &[
        (&[], "holds no reading"),
        (&[early.clone()], "holds no reading"),
        (
            &[early, at(3601, "Eli", RUNNING, 20)],
            "is over an hour before the end",
        ),
    ];
    for (log, wanted) in cases {
        let (out, why) = over(4, log);
        assert!(why.unwrap().contains(wanted) && !out.contains("NUMBER"));
    }
}

// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_report_says_what_each_hour_and_week_did_and_how_sure_the_rate_is() {
    let source = |fresh: u64| json!({"claude-opus-5-5": {"turns": 1, "fresh": fresh}});
    let hour = json!({
        "utc": utc(NOW - 3600), "hour": utc(NOW - 7200),
        "sources": {"builders": source(3_000_000), "coordinator": source(1_000_000), "other": {"claude-opus-5-7": {"turns": 1, "fresh": 1_000_000}}},
    });
    let log = [
        at(15_000, "Eli", RUNNING, 10),
        at(5000, "Eli", RUNNING, 13),
        at(4000, "Kim", RUNNING + 60, 70),
        at(3700, "Kim", RUNNING + 60, 71),
        // read as the hour ends
        at(3600, "Eli", RUNNING, 14),
        at(60, "Eli", RUNNING, 15),
        task(5000, "S1"),
        hour,
    ];
    let (out, why) = over(2, &log);
    assert_eq!(why, None);
    let (first, second) = (utc(NOW - 7200), utc(NOW - 3600));
    for wanted in [
        "The whole account's, other projects' use with it".to_owned(),
        format!("| {first} | 5 | 1 | {} | {} |", millions(3e6), millions(2e6)),
        format!("| {second} | 1 | 0 | - | - |\nNo price is known for claude-opus-5-7: weighed as claude-opus-5-6.\n"),
        format!("Eli: 10% to 15% of the week that resets {}, 5 points risen.\n  Last read before the stretch at {}: some", utc(RUNNING), utc(NOW - 15_000)),
        "1 points risen.\n  Nothing was read of it before the stretch".to_owned(),
        "\n3.00 points an hour over 2.0 hours, up to 1.00 off either way".to_owned(),
        "A week spread evenly is 0.60.\nWARNING: under 3 hours".to_owned(),
        "At that rate Eli's week would stand at 87% when it resets, in 24.0 hours.\nNUMBER 3.00 WORK 1\n".to_owned(),
    ] {
        assert!(out.contains(&wanted), "{wanted}\n{out}");
    }
    // three hours or more bring no warning, a week set back is said, and one that has ended has nowhere to stand
    let ended = |ago, percent| at(ago, "Eli", NOW - 30, percent);
    let log = [ended(15_000, 50), ended(9000, 0), ended(60, 4)];
    let (out, _) = over(4, &log);
    assert!(out.contains("50% to 4%") && out.contains("It was set back in the stretch"));
    assert!(!out.contains("WARNING") && !out.contains("At that rate"));
}

// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_command_reads_the_repositorys_log_and_says_what_it_lacks() {
    let dir = TempDir::new("week-usage");
    let root = dir.join("repo");
    let log = [at(9000, "Eli", RUNNING, 10), at(60, "Eli", RUNNING, 12)];
    let log = log.map(|r| r.to_string()).join("\n");
    put(&root.join(".git").join(FILE), &log);
    put(&root.join(".git/HEAD"), "ref: refs/heads/main\n");
    std::fs::create_dir_all(dir.join("none")).unwrap();
    let ask = |at: &str, args: &[&str]| {
        let root = dir.join(at).display().to_string();
        let args = ["--root", &root].into_iter().chain(args.iter().copied());
        cli(&args.map(str::to_owned).collect::<Vec<_>>(), NOW)
    };
    let (hour, two, late) = (utc(NOW - 3600), utc(NOW - 7200), utc(NOW + 1));
    let got = ask("repo", &["--since", &two]);
    assert!(got.code == 0 && got.stdout.ends_with("NUMBER 1.00 WORK 0\n"));
    let cases: &[(&str, &[&str], i32, &str)] = &[
        (
            "repo",
            &["--since", &two, "--until", &hour],
            1,
            "no reading",
        ),
        ("repo", &[], 1, "SINCE=<utc> is wanted"),
        ("repo", &["--since", "soon"], 1, "Invalid isoformat"),
        (
            "repo",
            &["--since", &two, "--until", "soon"],
            1,
            "Invalid isoformat",
        ),
        (
            "repo",
            &["--since", &hour, "--until", &two],
            1,
            "is not before",
        ),
        (
            "repo",
            &["--since", &hour, "--until", &late],
            1,
            "still to come",
        ),
        ("none", &["--since", &two], 1, "is in no repository"),
        ("repo", &["--nope"], 2, "--nope"),
    ];
    for (at, args, code, why) in cases {
        let got = ask(at, args);
        assert!(got.code == *code && got.stderr.starts_with("week-usage: "));
        assert!(got.stderr.contains(why), "{}", got.stderr);
    }
}
