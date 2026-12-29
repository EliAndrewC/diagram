// The window figures of a scratch transcript, the forms and the command line.

use serde_json::json;

use super::*;

const OLD_NOTE: &str = "OWED, OPEN - 2 items\n  a one\n  b two\n";
const OLD_HOLD: &str =
    "OWED, STILL OPEN:\n  a one\nDo each now.\nOne line: `make owed` lists them.";

fn prompt(ts: &str, text: &str, side: bool) -> String {
    json!({"timestamp": ts, "isSidechain": side, "attachment": {"type": "hook_success", "hookEvent": "UserPromptSubmit",
           "command": "/x/karo-hook prompt", "stdout": text}})
    .to_string()
}

fn stop(ts: &str, errors: &[&str]) -> String {
    json!({"timestamp": ts, "type": "system", "subtype": "stop_hook_summary", "hookErrors": errors})
        .to_string()
}

fn transcript() -> String {
    [
        prompt("2026-12-03T04:00:00.000Z", OLD_NOTE, false),
        prompt("2026-12-03T05:00:00.000Z", &format!("before\n{OLD_NOTE}after"), false),
        prompt("2026-12-03T05:01:00.000Z", OLD_NOTE, true),
        prompt("2026-12-03T05:02:00.000Z", "owed: 3 open, none due - `make owed`", false),
        prompt("2026-12-03T05:03:00.000Z", "nothing owed", false),
        json!({"timestamp": "2026-12-03T05:04:00Z", "attachment": {"type": "hook_success", "hookEvent": "UserPromptSubmit",
               "command": "/x/karo-hook prompt", "content": "owed: 12 open, none due - `make owed`"}})
        .to_string(),
        json!({"timestamp": "2026-12-03T05:05:00Z", "attachment": {"type": "hook_success", "hookEvent": "UserPromptSubmit",
               "command": "other", "stdout": OLD_NOTE}})
        .to_string(),
        json!({"timestamp": "2026-12-03T05:06:00Z", "attachment": {"type": "hook_additional_context", "hookEvent": "UserPromptSubmit",
               "content": ["no note"]}})
        .to_string(),
        stop("2026-12-03T05:10:00Z", &[&format!("[/x/karo-hook Stop]: {OLD_HOLD}"), "[/x/other Stop]: x"]),
        stop("2026-12-03T05:11:00Z", &[&format!("[/x/karo-hook Stop]: {OLD_HOLD}\nand more besides")]),
        stop("2026-12-03T05:12:00Z", &["[/x/karo-hook Stop]: nothing held"]),
        "{\"timestamp\":\"2026-12-03T05:13:00Z\", not json".to_owned(),
        "no stamp".to_owned(),
        prompt("2026-12-03T07:00:00Z", OLD_NOTE, false),
    ]
    .join("\n")
}

fn window() -> (f64, f64) {
    (
        epoch_iso("2026-12-03T04:30:00"),
        epoch_iso("2026-12-03T06:00:00Z"),
    )
}

#[test]
fn the_window_counts_notes_holds_and_their_forms() {
    let (note, hold) = (
        karo_text::regex::build(NOTE).unwrap(),
        karo_text::regex::build(HOLD).unwrap(),
    );
    let f = tally(transcript().as_bytes(), window(), &note, &hold);
    assert_eq!((f.prompts, f.stop_summaries, f.alone), (5, 3, 1));
    assert_eq!(f.notes.count, 3);
    assert_eq!(f.notes.bytes, OLD_NOTE.len() + 37 + 38);
    assert_eq!(f.notes.forms["OWED, OPEN"], (1, OLD_NOTE.len()));
    assert_eq!(f.notes.forms["owed"], (2, 75));
    assert_eq!(f.holds.count, 2);
    assert_eq!(
        f.holds.forms["OWED, STILL OPEN"],
        (2, 2 * (OLD_HOLD.len() + 1))
    );
    assert_eq!(f.listed.len(), 5);
    assert!(f.listed[3].ends_with(" alone"), "{:?}", f.listed);
    let with = &f.listed[4];
    assert!(with.contains("with: and more besides"), "{with}");
    let text = report(&f, "a", "b");
    assert!(text.contains("notes 3, "), "{text}");
    assert!(text.contains("holds 2 (1 alone), "), "{text}");
    assert!(text.contains("  owed: 2, 75 bytes"), "{text}");
}

#[test]
fn a_block_is_read_as_the_session_reads_it() {
    assert_eq!(bytes("ab"), 3);
    assert_eq!(bytes("ab\n"), 3);
    assert_eq!(form("owed: 3 open"), "owed");
    assert_eq!(form("Hold 12 - x"), "Hold NN");
    assert_eq!(form("plain"), "plain");
    let whole = karo_text::regex::build("x+").unwrap();
    assert_eq!(first(&whole, "axxb"), Some("xx"));
    assert_eq!(stamp("{\"timestamp\":\"t1\"}"), Some("t1"));
    assert_eq!(stamp("{}"), None);
}

#[test]
fn the_command_line_reports_and_refuses() {
    let dir = crate::checks::scratch("hook-output");
    let path = dir.join("t.jsonl");
    std::fs::write(&path, transcript()).unwrap();
    let there = path.display().to_string();
    let ask = |words: &[&str]| cli(&words.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>());
    let base = [
        "--transcript",
        &there,
        "--from",
        "2026-12-03T04:30:00Z",
        "--to",
        "2026-12-03T06:00:00Z",
    ];
    let plain = ask(&base);
    assert_eq!(plain.code, 0);
    let out = &plain.stdout;
    let head = "window 2026-12-03T04:30:00Z .. 2026-12-03T06:00:00Z";
    assert!(out.starts_with(head), "{out}");
    let both = ask(&[&base[..], &["--list", "--json"]].concat());
    let last = both.stdout.lines().last().unwrap();
    let row: Value = serde_json::from_str(last).unwrap();
    assert_eq!(row["notes"]["count"], 3);
    assert_eq!(row["holds"]["forms"]["OWED, STILL OPEN"]["count"], 2);
    assert!(both.stdout.starts_with("note "), "{}", both.stdout);
    let own = ask(&[&base[..], &["--note", "nothing (owed)", "--hold", "held"]].concat());
    assert!(own.stdout.contains("notes 1, 5 bytes"), "{}", own.stdout);
    assert_eq!(ask(&["--nope"]).code, 2);
    assert_eq!(ask(&["--from", "x", "--to", "y"]).code, 2);
    assert_eq!(
        ask(&[
            "--from",
            "2026-12-03T06:00:00Z",
            "--to",
            "2026-12-03T05:00:00Z"
        ])
        .code,
        2
    );
    let bad = ask(&[&base[..], &["--note", "("]].concat());
    assert!(bad.stderr.contains("no regex"), "{}", bad.stderr);
    assert!(ask(&base[2..]).stderr.contains("--transcript"));
    let gone = dir.join("gone.jsonl").display().to_string();
    assert_eq!(
        ask(&["--transcript", &gone, "--from", base[3], "--to", base[5]]).code,
        2
    );
}
