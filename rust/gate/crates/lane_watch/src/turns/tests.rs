// The session's turns: what starts one, what a second reading adds, a day past the bar, and the table.

use std::io::Write as _;
use std::path::{Path, PathBuf};

use l7r_base::tempdir::TempDir;
use serde_json::{json, Value};

use super::{busy, cause, cli, count, file, kept, local_day, BAR};

// The local day five hours behind UTC, with no `date` started.
fn day(hour: &str) -> Option<String> {
    let (d, h) = hour.split_once('T')?;
    let h: u32 = h.parse().ok()?;
    (h >= 5).then(|| d.to_owned()).or(Some("before".to_owned()))
}

// A record of the transcript that opens a turn by a notice with the text `said`.
fn notice(said: &str) -> Value {
    json!({"type": "user", "timestamp": "2026-12-24T12:00:00.1Z", "origin": {"kind": "task-notification"}, "promptSource": "system",
        "message": {"content": format!("<task-notification>\n{said}")}})
}

fn typed() -> Value {
    json!({"type": "user", "timestamp": "2026-12-24T12:00:00.1Z", "origin": {"kind": "human"}, "promptSource": "typed",
        "message": {"content": [{"type": "text", "text": "Go on"}]}})
}

fn reply(request: &str, read: u64) -> Value {
    json!({"type": "assistant", "timestamp": "2026-12-24T12:00:01Z", "requestId": request, "message": {"usage":
        {"cache_read_input_tokens": read, "cache_creation_input_tokens": 20, "input_tokens": 3, "output_tokens": 900}}})
}

// The lines `records` added to the transcript at `at`.
fn put(at: &Path, records: &[Value]) {
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(at)
        .unwrap();
    for r in records {
        writeln!(f, "{r}").unwrap();
    }
}

// A clone's git common directory with the lane's in it, and a transcript's path.
fn scratch(name: &str) -> (TempDir, PathBuf) {
    let d = TempDir::new(name);
    std::fs::create_dir_all(l7r_base::names::lane_dir(&d)).unwrap();
    let transcript = d.join("s.jsonl");
    (d, transcript)
}

// Each record of a shape seen in the session's transcript, and what it says started the turn. Would catch a cause read as another, and a
// record counted that starts no turn.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.busy_day_said.
#[test]
fn each_turn_is_laid_to_what_started_it() {
    let plain = |v: Value| json!({"type": "user", "message": {"content": v}});
    let with = |k: &str, v: Value, said: &str| {
        let mut r = plain(json!(said));
        r[k] = v;
        r
    };
    let stop = "<summary>Stop hook feedback</summary>\n</task-notification>\nblocking error from command \"Stop\": ";
    let of = [
        (typed(), Some("gm")),
        (
            notice("<task-id>boesn310n</task-id>\n<summary>done"),
            Some("command"),
        ),
        (
            notice("<task-id>a28bbc61d3db7f1b1</task-id>"),
            Some("agent"),
        ),
        (notice("no id"), Some("command")),
        (
            notice(&format!("{stop}watchdog: promotion")),
            Some("watchdog"),
        ),
        (notice(&format!("{stop}Memory watch")), Some("hook")),
        (plain(json!("Stop hook feedback:\nheld")), Some("hook")),
        (
            with("origin", json!({"kind": "peer"}), "Another Claude session"),
            Some("session"),
        ),
        (
            with("scheduledTaskId", json!("x"), "PROGRESS CHECK"),
            Some("check"),
        ),
        (
            with("promptSource", json!("system"), "[Cross-session idle"),
            Some("other"),
        ),
        (plain(json!("This session is being continued")), None),
        (
            plain(json!([{"type": "tool_result", "content": "x"}])),
            None,
        ),
    ];
    for (r, want) in of {
        assert_eq!(cause(&r), want, "{r}");
    }
}

// A second reading adds what the transcript has gained and nothing twice; a line not ended waits for its end; a request's several lines
// are one; what is no record, a subagent's or without a time is passed over; and another transcript adds to the same days.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.busy_day_said.
#[test]
fn a_reading_adds_only_what_is_new() {
    let (d, t) = scratch("turns-new");
    let mut side = typed();
    side["isSidechain"] = json!(true);
    let mut early = typed();
    early["timestamp"] = json!("2026-12-24T03:00:00Z");
    let timeless = json!({"type": "user", "message": {"content": "x"}});
    let other = json!({"type": "system", "timestamp": "2026-12-24T12:00:00Z"});
    let summary = json!({"type": "user", "timestamp": "2026-12-24T12:00:00Z", "message": {"content": "This session is"}});
    let two = [reply("r1", 1000), reply("r1", 1000)];
    put(&t, &[typed(), side, early, timeless, other, summary]);
    put(&t, &two);
    let mut f = std::fs::OpenOptions::new().append(true).open(&t).unwrap();
    let last = typed().to_string();
    write!(f, "no record\n{}", &last[..40]).unwrap();
    count(&d, &t, &day).unwrap();
    let days =
        json!({"2026-12-24": {"turns": {"gm": 1}, "tokens": 1023}, "before": {"turns": {"gm": 1}}});
    assert_eq!(kept(&d)["days"], days);
    count(&d, &t, &day).unwrap();
    assert_eq!(kept(&d)["days"], days);
    // the line ends, and the request goes on with one line more before the next
    writeln!(f, "{}", &last[40..]).unwrap();
    put(&t, &[reply("r1", 1000), reply("r2", 2000)]);
    count(&d, &t, &day).unwrap();
    let second = d.join("s2.jsonl");
    put(&second, &[typed()]);
    count(&d, &second, &day).unwrap();
    let got = &kept(&d)["days"]["2026-12-24"];
    assert_eq!(got, &json!({"turns": {"gm": 3}, "tokens": 3046}));
}

// A reading that fails says why and keeps nothing, so that the next counts the same lines.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.busy_day_said.
#[test]
fn a_reading_that_fails_keeps_nothing() {
    let (d, t) = scratch("turns-fails");
    let no = |t: &Path, by: &super::Day, words: &str| {
        let said = count(&d, t, by).unwrap_err();
        assert!(said.contains(words), "{said}");
        assert!(!file(&d).is_file());
    };
    no(&t, &day, "not read");
    put(&t, &[typed()]);
    no(&t, &|_| None, "`date` did not read 2026-12-24T12");
    std::fs::create_dir(file(&d)).unwrap();
    no(&t, &day, "not written");
    let gone = d.join("none/such");
    std::fs::write(d.join("none"), "").unwrap();
    let said = count(&gone, &t, &day).unwrap_err();
    assert!(said.contains("not locked"), "{said}");
}

// A day at the bar says nothing; one turn more says the day's turns and its three largest causes.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.busy_day_said.
#[test]
fn a_day_past_the_bar_names_its_three_largest_causes() {
    let (d, _) = scratch("turns-bar");
    let with = |command: u64| {
        let turns = json!({"gm": 30, "command": command, "agent": 60, "watchdog": 40});
        let state = json!({"days": {"2026-12-24": {"turns": turns, "tokens": 7}}});
        std::fs::write(file(&d), state.to_string()).unwrap();
    };
    with(BAR - 130);
    assert_eq!(busy(&d, "2026-12-24"), None);
    with(BAR - 129);
    let got = busy(&d, "2026-12-24").unwrap();
    assert_eq!(got.turns, BAR + 1);
    assert_eq!(got.causes, ["171 commands", "60 agents", "40 watchdog"]);
    assert_eq!(busy(&d, "2026-12-25"), None);
}

// The command prints a row a day, the last ones asked for, in the days' order; brings up to date the transcript the watchdog counts and no
// other session's; and refuses a number of days that is none.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.busy_day_said.
#[test]
fn the_command_prints_a_row_a_day() {
    let (d, t) = scratch("turns-table");
    put(&t, &[typed()]);
    // a builder's own transcript, never counted
    let said = cli(&d, Some(&t), None, &day);
    assert_eq!((said.code, said.stdout.lines().count()), (0, 1));
    let turns = |n: u64| json!({"turns": {"command": n}, "tokens": 255_000_000});
    let state = json!({"files": {t.display().to_string(): {"at": 0, "request": ""}},
        "days": {"2026-12-23": turns(301), "2026-12-22": turns(300), "2026-12-21": turns(9)}});
    std::fs::write(file(&d), state.to_string()).unwrap();
    let said = cli(&d, Some(&t), Some("3"), &day).stdout;
    let rows: Vec<Vec<&str>> = said
        .lines()
        .map(|l| l.split_whitespace().collect())
        .collect();
    assert_eq!(rows.len(), 4, "{said}");
    assert_eq!(rows[1][..4], ["2026-12-22", "300", "0", "300"]);
    assert_eq!(rows[1].last(), Some(&"255,000,000"));
    assert_eq!(rows[2][..2], ["2026-12-23", "301"]);
    assert!(said.lines().nth(2).unwrap().ends_with("  over 300"));
    assert_eq!(rows[3][..3], ["2026-12-24", "1", "1"]);
    for bad in ["0", "x"] {
        let said = cli(&d, None, Some(bad), &day);
        assert_eq!(said.code, 2);
        assert!(said.stderr.contains(&format!("DAYS={bad} is no number")));
    }
    let mut more = typed();
    more["timestamp"] = json!("2026-12-24T13:00:00Z");
    put(&t, &[more]);
    let said = cli(&d, Some(&t), Some(" "), &|_| None);
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
}

// The machine's `date` reads an hour as its local day.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.busy_day_said.
#[test]
fn an_hour_reads_as_its_local_day() {
    let got = local_day("2026-12-24T12").unwrap();
    assert!(got.starts_with("2026-12-2") && got.len() == 10, "{got}");
    assert_eq!(local_day("no hour"), None);
}
