// What the window leaves unparsed must be exactly what the loader would have dropped, or the report changes.

use super::super::{load_cut, s, Event};
use super::{dropped, text};

const W: (&str, &str) = ("2026-11-01T08", "");

#[test]
fn a_line_is_dropped_by_its_raw_time_where_every_value_agrees() {
    // Before the window, with no time, or past the stream's end on a line of no set-aside kind.
    assert!(dropped(r#"{"t":"2026-11-01T07:00Z","ev":"Stop"}"#, W, ""));
    assert!(dropped(r#"{"t":"","ev":"Stop"}"#, W, ""));
    assert!(dropped(
        r#"{"t":"2026-11-01T10Z","ev":"Stop"}"#,
        W,
        "2026-11-01T09"
    ));
    assert!(dropped(
        r#"{"t":"2026-11-01T10Z"}"#,
        ("", "2026-11-01T09"),
        ""
    ));
    // Past the stream's end, a line of a set-aside kind is kept, and so is one that only holds the kind's name somewhere: the loader
    // decides on it.
    assert!(!dropped(
        r#"{"t":"2026-11-01T10Z","ev":"Phase"}"#,
        W,
        "2026-11-01T09"
    ));
    assert!(!dropped(
        r#"{"t":"2026-11-01T10Z","ev":"BgEnd"}"#,
        W,
        "2026-11-01T09"
    ));
    assert!(!dropped(
        r#"{"t":"2026-11-01T10Z","note":"Phase"}"#,
        W,
        "2026-11-01T09"
    ));
    assert!(!dropped(
        r#"{"t":"2026-11-01T08:30Z","ev":"Stop"}"#,
        W,
        "2026-11-01T09"
    ));
    assert!(!dropped(r#"{"t": "2026-11-01T08:30Z"}"#, W, ""));
}

#[test]
fn a_line_the_raw_values_do_not_settle_is_read_by_its_top_level_time() {
    // A nested `t` disagrees with the line's own, and the line's own decides.
    assert!(dropped(
        r#"{"n":{"t":"2026-11-01T08:30Z"},"t":"2026-11-01T07Z"}"#,
        W,
        ""
    ));
    assert!(!dropped(
        r#"{"n":{"t":"2026-11-01T07Z"},"t":"2026-11-01T08:30Z"}"#,
        W,
        ""
    ));
    // An escaped time and one that is no text are read by serde. The one that is no text is kept, so that the loader raises its error.
    assert!(dropped(r#"{"t":"2026-11-01T07\"Z"}"#, W, ""));
    assert!(!dropped(r#"{"t":"2026-11-01T08\"Z"}"#, W, ""));
    assert!(!dropped(r#"{"t":5,"ev":"Stop"}"#, W, ""));
    assert!(!dropped(r#"{"n":{"t":"2026-11-01T07Z"},"t":5}"#, W, ""));
    // A line with no time at all is kept for the loader.
    assert!(!dropped(r#"{"ev":"Stop"}"#, W, ""));
}

#[test]
fn the_stream_is_cut_at_its_end_and_the_set_aside_lines_read_on() {
    let d = crate::checks::scratch("measure-events-window");
    let p = d.join("a.jsonl");
    let lines = [
        r#"{"t":"2026-11-01T08:00:00Z","sid":"s","ev":"Stop"}"#,
        r#"{"t":"2026-11-01T10:00:00Z","sid":"s","ev":"Stop"}"#,
        r#"{"t":"2026-11-01T10:00:00Z","sid":"s","ev":"Phase","step":"end"}"#,
        r#"{"t":"2026-11-01T10:00:01Z","sid":"s","ev":"BgEnd","id":"b"}"#,
        // A stream line that only mentions a set-aside kind passes the window and is cut by the loader.
        r#"{"t":"2026-11-01T10:00:02Z","sid":"s","ev":"Stop","note":"Phase"}"#,
    ];
    std::fs::write(&p, lines.join("\n")).unwrap();
    let got = load_cut(&[p], &[], ("", ""), "2026-11-01T09").unwrap();
    let evs = |list: &[Event]| list.iter().map(|e| s(e, "t")).collect::<Vec<_>>();
    assert_eq!(evs(&got.stream), ["2026-11-01T08:00:00Z"]);
    assert_eq!(
        evs(&got.aside),
        ["2026-11-01T10:00:00Z", "2026-11-01T10:00:01Z"]
    );
}

#[test]
fn a_log_is_read_as_read_jsonl_reads_it_copied_only_where_that_changes_it() {
    // Nothing to change: the bytes are taken as they are.
    assert_eq!(text(b"{\"t\":\"a\"}\n{}".to_vec()), "{\"t\":\"a\"}\n{}");
    assert_eq!(text(b"a\r\nb\rc".to_vec()), "a\nb\nc");
    assert_eq!(text(b"a\xff\r\nb".to_vec()), "a\u{fffd}\nb");
}
