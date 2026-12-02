//! The event log's command line: a hook payload appended in a scratch clone, a transcript converted, the usage.

use l7r_shared::env::Rooted;

// Each test reads its own environment, never the session's exports (feature 451 T38): this `cli` shadows the crate's.
fn cli(args: &[String], stdin: &mut dyn std::io::Read) -> crate::Reply {
    super::cli_in(args, stdin, Rooted::with(".", &[]).reader())
}

#[test]
fn the_process_reader_answers_the_usage_as_its_own() {
    let r = super::cli(&args(&["nonsense"]), &mut &b""[..]);
    assert_eq!(r.code, cli(&args(&["nonsense"]), &mut &b""[..]).code);
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn a_hook_payload_is_appended_and_never_refused() {
    let d = crate::checks::scratch("measure-event-log");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let payload = format!(
        r#"{{"hook_event_name": "Stop", "session_id": "s", "cwd": "{}"}}"#,
        d.display()
    );
    let r = cli(&args(&["hook"]), &mut payload.as_bytes());
    assert_eq!((r.code, r.stdout.as_str(), r.stderr.as_str()), (0, "", ""));
    // a log, beside it at most the soft cap's record of what it wrote (471 T15: the session's own cap state, read through `HOME`)
    let logs = std::fs::read_dir(d.join(".git/l7r-events"))
        .unwrap()
        .filter(|e| {
            e.as_ref()
                .unwrap()
                .path()
                .extension()
                .is_some_and(|x| x == "jsonl")
        })
        .count();
    assert_eq!(logs, 1);
    for input in [&b"not json"[..], b"", b"\xff", b"[1]"] {
        assert_eq!(cli(&args(&["hook"]), &mut &input[..]).code, 0);
    }
}

#[test]
fn a_transcript_prints_as_events() {
    let d = crate::checks::scratch("measure-event-log-transcript");
    let t = d.join("t.jsonl");
    std::fs::write(&t, r#"{"type": "user", "timestamp": "2026-11-01T08:00:00Z", "sessionId": "s", "message": {"content": "hi"}}"#).unwrap();
    let r = cli(
        &args(&["from-transcript", &t.display().to_string()]),
        &mut &b""[..],
    );
    assert_eq!(
        r.stdout,
        "{\"t\":\"2026-11-01T08:00:00Z\",\"sid\":\"s\",\"ev\":\"UserPromptSubmit\",\"gm\":true}\n"
    );
    assert_eq!(
        cli(&args(&["from-transcript", "/nonexistent"]), &mut &b""[..]).code,
        1
    );
    std::fs::write(&t, "[1]\n").unwrap();
    assert!(cli(
        &args(&["from-transcript", &t.display().to_string()]),
        &mut &b""[..]
    )
    .stderr
    .starts_with("Traceback"));
    assert_eq!(cli(&args(&["from-transcript"]), &mut &b""[..]).code, 2);
    assert_eq!(cli(&[], &mut &b""[..]).code, 2);
}
