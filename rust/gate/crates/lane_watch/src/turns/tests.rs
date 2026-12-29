// The session's turns: what starts one, what a second reading adds, a day past the bar, and the table.

use std::io::Write as _;
use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::{busy, cause, cli, count, file, kept, local_day, spoke_line, BAR};
use karo_lane_facts::{busy_day, shown};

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
    std::fs::create_dir_all(karo_text::names::lane_dir(&d)).unwrap();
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
    let days = json!({"2026-12-24": {"turns": {"gm": 1}, "tokens": 1023, "words": 0, "lines": 0, "spoke": 0, "held": 0, "hours": {"2026-12-24T12": 0}}, "before": {"turns": {"gm": 1}, "tokens": 0, "words": 0, "lines": 0, "spoke": 0, "held": 0, "hours": {"2026-12-24T03": 0}}});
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
    assert_eq!(
        got,
        &json!({"turns": {"gm": 3}, "tokens": 3046, "words": 0, "lines": 0, "spoke": 0, "held": 0, "hours": {"2026-12-24T12": 0}})
    );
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
    let state = json!({"files": {t.display().to_string(): {"at": 0, "request": ""}}, "ends": true, "hours": true, "judged": true,
        "days": {"2026-12-23": turns(301), "2026-12-22": turns(300), "2026-12-21": turns(9)}});
    let mut state = state;
    state["days"]["2026-12-23"]["quiet"] = json!({"command": 41, "hook": 2});
    state["days"]["2026-12-23"]["marks"] = json!(3);
    std::fs::write(file(&d), state.to_string()).unwrap();
    let said = cli(&d, Some(&t), Some("3"), &day).stdout;
    let rows: Vec<Vec<&str>> = said
        .lines()
        .map(|l| l.split_whitespace().collect())
        .collect();
    assert_eq!(rows.len(), 16, "{said}");
    assert!(said.contains("\nturns the GM did not start, 2026-12-23: 301, - of them showed the GM a text (- words in all)\n"));
    assert_eq!(rows[1][..4], ["2026-12-22", "300", "0", "300"]);
    // a day whose words and lines were never counted
    assert_eq!(rows[1][11..], ["255,000,000", "-", "-"]);
    assert_eq!(rows[2][..2], ["2026-12-23", "301"]);
    assert!(said.lines().nth(2).unwrap().ends_with("  over 300"));
    assert_eq!(rows[3][..3], ["2026-12-24", "1", "1"]);
    assert_eq!(rows[3].last(), Some(&"0"));
    // the same days again, their turns that ended with nothing to tell
    assert!(said.contains(
        "\n\nturns the GM did not start that ended with nothing to tell, by what woke them\n"
    ));
    let quiet = [
        "2026-12-23",
        "43",
        "0",
        "41",
        "0",
        "2",
        "0",
        "0",
        "0",
        "0",
        "0",
        "3",
    ];
    assert_eq!(rows[8], quiet);
    assert_eq!((rows[9][0], rows[9].last()), ("2026-12-24", Some(&"0")));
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

// The reply `request` of the session's, one block to a line: a thought, `said`, and a tool's call.
fn wrote(request: &str, said: &str) -> Vec<Value> {
    let blocks = [
        json!({"type": "thinking", "thinking": "one two three"}),
        json!({"type": "text", "text": said}),
        json!({"type": "tool_use", "input": {"command": "ls -l"}}),
    ];
    let line = |b: &Value| {
        let mut r = reply(request, 0);
        r["message"]["content"] = json!([b]);
        r
    };
    blocks.iter().map(line).collect()
}

// The words and the lines that the day has after `records` are counted into `d`, over two readings of a transcript cut at `cut`.
fn worded_day(records: &[Value], cut: usize) -> Value {
    let (d, t) = scratch("turns-words");
    for part in [&records[..cut], &records[cut..]] {
        put(&t, part);
        count(&d, &t, &day).unwrap();
    }
    let got = &kept(&d)["days"]["2026-12-24"];
    json!([got["words"], got["lines"]])
}

// Words, and the lines they stand in, count where the GM did not start the turn: none of a turn of theirs, one a held Stop goes on with, or one they write into; and a
// second reading goes on with the turn the first ended in.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.busy_day_said.
#[test]
fn the_words_of_a_turn_the_gm_did_not_start_are_counted() {
    let held = json!({"type": "user", "timestamp": "2026-12-24T12:00:02Z", "message": {"content": "Stop hook feedback:\nno"}});
    let queued = |by: &str| json!({"type": "attachment", "timestamp": "2026-12-24T12:00:02Z", "attachment": {"type": "queued_command", "origin": {"kind": by}}});
    let ended = notice("<task-id>b1</task-id>");
    let woke = notice("<summary>Stop hook feedback</summary>");
    let turn = |opens: &Value, then: &Value| {
        let mut all = vec![opens.clone()];
        all.extend(wrote("r1", "a b"));
        all.push(then.clone());
        all.extend(wrote("r2", "c d\ne"));
        all
    };
    for (opens, then, n) in [
        (&typed(), &held, [0, 0]),
        (&typed(), &queued("task-notification"), [0, 0]),
        (&typed(), &ended, [3, 1]),
        (&ended, &held, [5, 2]),
        (&woke, &queued("task-notification"), [5, 2]),
        (&ended, &queued("human"), [2, 1]),
        (&ended, &typed(), [2, 1]),
    ] {
        let all = turn(opens, then);
        for cut in [0, 1, 5, all.len()] {
            assert_eq!(worded_day(&all, cut), json!(n), "{opens} {then} {cut}");
        }
    }
    // the lone mark that ends a silent turn is no line
    let silent = [vec![ended.clone()], wrote("r1", ".")].concat();
    assert_eq!(worded_day(&silent, 1), json!([0, 0]));
}

// Counts kept before the lines were are made again from every transcript, once; with one of them gone, they stand, and both are counted
// from there on.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.busy_day_said.
#[test]
fn counts_kept_without_the_lines_are_made_again() {
    let (d, t) = scratch("turns-again");
    let ended = notice("<task-id>b1</task-id>");
    put(&t, std::slice::from_ref(&ended));
    put(&t, &wrote("r1", "a b"));
    let size = std::fs::metadata(&t).unwrap().len();
    let old = |files: Value| {
        let state =
            json!({"files": files, "days": {"2026-12-24": {"turns": {"command": 9}, "tokens": 5}}});
        std::fs::write(file(&d), state.to_string()).unwrap();
    };
    let place = json!({"at": size, "request": "r1"});
    let name = t.display().to_string();
    old(json!({ &name: place }));
    for _ in 0..2 {
        count(&d, &t, &day).unwrap();
        let got = &kept(&d)["days"]["2026-12-24"];
        assert_eq!(
            got,
            &json!({"turns": {"command": 1}, "tokens": 23, "words": 2, "lines": 1, "spoke": 1, "held": 0, "hours": {"2026-12-24T12": 1}})
        );
    }
    old(json!({ &name: place, "/gone.jsonl": place }));
    put(&t, &[ended]);
    put(&t, &wrote("r2", "c"));
    count(&d, &t, &day).unwrap();
    let got = &kept(&d)["days"]["2026-12-24"];
    assert_eq!(
        got,
        &json!({"turns": {"command": 10}, "tokens": 28, "words": 1, "lines": 1, "spoke": 1, "held": 0, "hours": {"2026-12-24T12": 1}})
    );
    // counts kept before the verdicts below a first line were read are made again too
    let state = json!({"files": { &name: place }, "ends": true, "hours": true, "days": {"2026-12-24": {"tokens": 5}}});
    std::fs::write(file(&d), state.to_string()).unwrap();
    count(&d, &t, &day).unwrap();
    assert_eq!(kept(&d)["days"]["2026-12-24"]["words"], 3);
    assert_eq!(kept(&d)["judged"], true);
    // a transcript that cannot be read again fails the reading, and the counts stand
    old(json!({ &name: place }));
    let said = count(&d, &t, &|_| None).unwrap_err();
    assert!(said.contains("did not read"), "{said}");
    assert_eq!(kept(&d)["ends"], Value::Null);
}

// A turn that the GM did not start is quiet where its last request says nothing in words, laid to what woke it, however the reading is cut;
// a lone mark is counted beside. Would catch the three messages of one period of 2026-12-25 left uncounted, a turn whose words came before
// its last command taken as told, and one still at work or cut short taken as ended.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.busy_day_said.
#[test]
fn a_turn_that_ended_with_nothing_to_tell_is_counted_by_what_woke_it() {
    let says = |stop: &str, block: Value| {
        let mut r = reply("r1", 0);
        r["message"]["content"] = json!([block]);
        r["message"]["stop_reason"] = json!(stop);
        r
    };
    let end = |said: &str| says("end_turn", json!({"type": "text", "text": said}));
    let thought = || says("end_turn", json!({"type": "thinking", "thinking": "a"}));
    let call = || says("tool_use", json!({"type": "tool_use", "input": {}}));
    let over =
        json!({"type": "system", "subtype": "turn_duration", "timestamp": "2026-12-24T12:00:03Z"});
    let held = json!({"type": "user", "timestamp": "2026-12-24T12:00:02Z", "message": {"content": "Stop hook feedback:\nno"}});
    let queued = json!({"type": "attachment", "timestamp": "2026-12-24T12:00:02Z", "attachment": {"type": "queued_command", "origin": {"kind": "human"}}});
    let job = || notice("<task-id>b1</task-id>");
    let quiet = |records: &[Value], cut: usize| {
        let (d, t) = scratch("turns-quiet");
        for part in [&records[..cut], &records[cut..]] {
            put(&t, part);
            count(&d, &t, &day).unwrap();
        }
        let got = &kept(&d)["days"]["2026-12-24"];
        json!([got["quiet"], got["marks"]])
    };
    for (records, want) in [
        (
            vec![job(), thought(), end("."), over.clone()],
            json!([{"command": 1}, 1]),
        ),
        (
            vec![job(), end("The news"), call(), thought(), over.clone()],
            json!([{"command": 1}, 0]),
        ),
        // the end of one turn is the next one's start, where the harness left no mark; a held Stop sends the GM's own turn on
        (
            vec![
                job(),
                thought(),
                typed(),
                end("Yes, done"),
                held,
                end("."),
                over.clone(),
            ],
            json!([{"command": 1, "hook": 1}, 1]),
        ),
        (
            vec![job(), thought(), end("The news"), end("."), over.clone()],
            json!([null, null]),
        ),
        // a line that says there is nothing to tell, and lines that open so and tell something
        (
            vec![job(), end("Nothing for you yet."), over.clone()],
            json!([{"command": 1}, 0]),
        ),
        (
            vec![job(), end("Done."), over.clone()],
            json!([{"command": 1}, 0]),
        ),
        (
            vec![job(), end("Noted."), over.clone()],
            json!([{"command": 1}, 0]),
        ),
        (
            vec![job(), end("Nothing landed today."), over.clone()],
            json!([null, null]),
        ),
        (
            vec![job(), end("Noted, and S9 waits."), over.clone()],
            json!([null, null]),
        ),
        (vec![typed(), end("."), over.clone()], json!([null, null])),
        (
            vec![job(), queued, end("."), over.clone()],
            json!([null, null]),
        ),
        // at work still, and cut short in a thought
        (vec![job(), end("."), call()], json!([null, null])),
        (
            vec![
                job(),
                says("tool_use", json!({"type": "thinking"})),
                typed(),
            ],
            json!([null, null]),
        ),
    ] {
        for cut in 0..records.len() {
            assert_eq!(quiet(&records, cut), want, "{records:?} {cut}");
        }
    }
}

// The line of a prompt that says its turn's texts are held, as the transcript has it.
fn told() -> Value {
    let said = format!("owed: 1\nThe turn: {}, except.", shown::HELD_WORDS);
    json!({"type": "attachment", "timestamp": "2026-12-24T12:00:02Z",
        "attachment": {"type": "hook_success", "hookEvent": "UserPromptSubmit", "content": said}})
}

// Would catch a text the GM never saw counted as shown, a shown one missed, a turn of two texts counted as two that spoke, and a turn before
// the texts were held counted as quiet. A second reading goes on where the first ended.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.busy_day_said.
#[test]
fn a_held_text_is_no_word_to_the_gm() {
    let woke = notice("<task-id>b1</task-id>");
    let says = |r: &str, t: &str| vec![wrote(r, t)[1].clone()];
    let all = [
        vec![woke.clone(), told()],
        says("r1", "Queued as one."),
        says("r2", "CHANGED: a b"),
        says("r3", "FAULT: c"),
        vec![woke.clone(), told()],
        says("r4", "Queued."),
        // no line of the prompt's: shown as it stands
        vec![woke],
        says("r5", "d e"),
        vec![typed()],
        says("r6", "f g h"),
    ]
    .concat();
    for cut in [0, 1, 2, 3, 6, all.len()] {
        let (d, t) = scratch("turns-held");
        for part in [&all[..cut], &all[cut..]] {
            put(&t, part);
            count(&d, &t, &day).unwrap();
        }
        let got = &kept(&d)["days"]["2026-12-24"];
        let n = ["words", "lines", "spoke", "held"].map(|k| got[k].as_u64().unwrap());
        assert_eq!(n, [7, 3, 2, 2], "{cut}");
        assert_eq!(
            spoke_line(&kept(&d), "2026-12-24"),
            "turns the GM did not start, 2026-12-24: 3, 2 of them showed the GM a text (7 words in all), 2 texts held back\n"
        );
    }
    assert_eq!(spoke_line(&json!({}), "2026-12-24"), "");
}

// Would catch a verdict on a wake counted as a text shown or held, one lost from the day's count, and a turn whose prompt hook also showed the
// GM a line, its own text then being added context, taken for one that shows everything.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.busy_day_said.
#[test]
fn the_verdicts_on_wakes_are_counted_apart() {
    let (d, t) = scratch("turns-judged");
    let mut told = told();
    let said = told["attachment"]["content"].take();
    told["attachment"] = json!({"type": "hook_additional_context", "hookEvent": "UserPromptSubmit", "content": [said]});
    let woke = notice("<summary>Stop hook feedback</summary>");
    let mut all = Vec::new();
    for (r, text) in [
        ("r1", "NEEDED: a tree filled"),
        ("r2", "NOT NEEDED: said before"),
        ("r3", "**NOT NEEDED:** a job does it"),
        // under a message that opens with a mark, shown whole
        ("r4", "CHANGED: a b\n\nNEEDED: c"),
    ] {
        all.extend([woke.clone(), told.clone(), wrote(r, text)[1].clone()]);
    }
    put(&t, &all);
    count(&d, &t, &day).unwrap();
    assert_eq!(
        spoke_line(&kept(&d), "2026-12-24"),
        "turns the GM did not start, 2026-12-24: 4, 1 of them showed the GM a text (5 words in all); a hook's wakes, by the \
         session's own word: 2 needed, 2 not\n"
    );
}

// Would catch a wake's verdict left uncounted, or not counted among the words, since the prompt's line no longer says that a text is held.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.busy_day_said.
#[test]
fn a_verdict_the_gm_is_shown_is_counted_as_one_and_as_words() {
    let (d, t) = scratch("turns-shown-verdict");
    let woke = notice("<summary>Stop hook feedback</summary>");
    let of_gm = wrote("r2", "NEEDED: no wake")[1].clone();
    put(
        &t,
        &[
            woke,
            wrote("r1", "NOT NEEDED: said before")[1].clone(),
            typed(),
            of_gm,
        ],
    );
    count(&d, &t, &day).unwrap();
    assert_eq!(
        spoke_line(&kept(&d), "2026-12-24"),
        "turns the GM did not start, 2026-12-24: 1, 1 of them showed the GM a text (4 words in all); a hook's wakes, by the session's own word: \
         0 needed, 1 not\n"
    );
}

// Would catch an ended day's figure never kept for the GM's next prompt, or kept while the day still runs.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.busy_day_said.
#[test]
fn an_ended_day_keeps_its_figure_once() {
    let (d, t) = scratch("turns-day");
    let on = |date: &str| {
        let mut r = notice("<task-id>b1</task-id>");
        r["timestamp"] = json!(format!("{date}T12:00:00Z"));
        r
    };
    for (date, said) in [
        ("2026-12-24", None),
        ("2026-12-24", None),
        (
            "2026-12-25",
            Some("turns the GM did not start, 2026-12-24: 2, 0 of them"),
        ),
    ] {
        put(&t, &[on(date)]);
        count(&d, &t, &|h| Some(h[..10].to_owned())).unwrap();
        let got = shown::day_said(&d);
        assert_eq!(got.is_some(), said.is_some(), "{date}");
        assert!(got
            .unwrap_or_default()
            .starts_with(said.unwrap_or_default()));
    }
    assert_eq!(shown::day_said(&d), None);
}

// Would catch a call of a tool uncounted or counted by its message, an ended day past either line not kept, one below both kept, and a day
// that still runs held to them.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.busy_day_filed.
#[test]
fn an_ended_day_past_either_line_waits_to_be_filed() {
    let ended = |name: &str, wakes: usize, calls: usize| {
        let (d, t) = scratch(name);
        let on = |mut r: Value, at: &str| {
            r["timestamp"] = json!(at);
            r
        };
        let wake = || on(notice("<task-id>b1</task-id>"), "2026-12-24T12:00:00Z");
        let mut ran = reply("r1", 5);
        ran["message"]["content"] = json!(vec![json!({"type": "tool_use", "id": "u"}); calls]);
        let mut all = vec![wake(); wakes];
        // a wake that brings the GM news is held against no line
        let news =
            "<summary>Stop hook feedback</summary> \"Stop\": watchdog: news for the GM: it is live";
        all.push(on(notice(news), "2026-12-24T12:10:00Z"));
        all.push(on(typed(), "2026-12-24T12:30:00Z"));
        all.push(on(ran, "2026-12-24T13:00:00Z"));
        put(&t, &all);
        let local = |h: &str| Some(h[..10].to_owned());
        count(&d, &t, &local).unwrap();
        assert_eq!(busy_day::waiting(&d), None);
        let next = on(notice("<task-id>b1</task-id>"), "2026-12-25T12:00:00Z");
        put(&t, &[next]);
        count(&d, &t, &local).unwrap();
        busy_day::waiting(&d)
    };
    // two hours at work: 8 wakes and 160 commands stand at the lines
    assert_eq!(ended("turns-pace-at", 8, 160), None);
    let [day, said, figures] = ended("turns-pace-wakes", 9, 3).unwrap();
    assert_eq!(day, "2026-12-24");
    assert_eq!(said, "was woken 4.5 times an hour by neither the GM nor news for them and ran 1.5 commands an hour (the lines: 4 and 80)");
    let rows: Vec<Vec<&str>> = figures
        .lines()
        .map(|l| l.split_whitespace().collect())
        .collect();
    assert_eq!(
        rows[2][..8],
        ["2026-12-24", "2", "9", "4.5", "3", "1.5", "1", "9"]
    );
    let [_, said, _] = ended("turns-pace-commands", 1, 161).unwrap();
    assert!(said.contains("ran 80.5 commands an hour"), "{said}");
}
