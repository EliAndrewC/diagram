//! A log read for a window drops by its time read raw what the loader drops, and only that (462 T608).

use super::super::{load_cut, s, Event};
use super::{dropped, text};

const W: (&str, &str) = ("2026-11-01T08", "");

#[test]
fn a_line_is_dropped_by_its_raw_time_where_every_value_agrees() {
    // before the window, empty, or past the stream's end on a line no set-aside kind's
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
    // a set-aside kind's line past the stream's end is kept, as one that might be (its word written) is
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
    // inside: kept, read raw or whole
    assert!(!dropped(
        r#"{"t":"2026-11-01T08:30Z","ev":"Stop"}"#,
        W,
        "2026-11-01T09"
    ));
    assert!(!dropped(r#"{"t": "2026-11-01T08:30Z"}"#, W, ""));
}

#[test]
fn a_line_the_raw_values_do_not_settle_is_read_by_its_top_level_time() {
    // a nested value of the key that disagrees: the top-level one decides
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
    // an escaped text, and a time that is no text, read whole: the second kept for the loader's raise
    assert!(dropped(r#"{"t":"2026-11-01T07\"Z"}"#, W, ""));
    assert!(!dropped(r#"{"t":"2026-11-01T08\"Z"}"#, W, ""));
    assert!(!dropped(r#"{"t":5,"ev":"Stop"}"#, W, ""));
    assert!(!dropped(r#"{"n":{"t":"2026-11-01T07Z"},"t":5}"#, W, ""));
    // no key written: kept for the loader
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
        // a stream line that names a set-aside kind in its text: read by the window, cut by the loader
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
    // already UTF-8 with no carriage return: the bytes themselves
    assert_eq!(text(b"{\"t\":\"a\"}\n{}".to_vec()), "{\"t\":\"a\"}\n{}");
    // each \r\n and \r a \n, invalid UTF-8 replaced, as `universal` over `from_utf8_lossy`
    assert_eq!(text(b"a\r\nb\rc".to_vec()), "a\nb\nc");
    assert_eq!(text(b"a\xff\r\nb".to_vec()), "a\u{fffd}\nb");
}
