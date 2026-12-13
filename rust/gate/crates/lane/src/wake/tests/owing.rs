//! RED FIRST (477 T494): the watchdog reads the lane's owed lines past the read mark by the wait's own filter - a line owing an
//! action, none that owes nothing, none while an appended red's window holds - and takes them as the wait does, the mark moved.

use l7r_shared::tempdir::TempDir;
use serde_json::json;

use super::super::{owing, take_owing, SETTLE_S};
use super::{line, owed};

#[test]
fn the_watchdog_reads_the_owing_lines_past_the_mark_and_takes_them_as_the_wait_does() {
    let t = TempDir::new("lane-wake-owing");
    let common = t.path().join(".git");
    let never = || false;
    // no log, nothing owed
    assert!(owing(&common, 1_000.0, &never).is_empty());
    // a line owing nothing alone: none, and its take is no wake
    line(
        &common,
        "owed",
        &json!({"line": "lane: lane-9 landed", "info": true}),
    );
    assert!(owing(&common, 1_000.0, &never).is_empty());
    assert!(take_owing(&common).is_empty());
    // one that owes: read, the mark not moved, then taken with the info line summed up ahead
    line(
        &common,
        "owed",
        &json!({"line": "lane: lane-10 landed", "info": true}),
    );
    owed(&common, "lane: repair r5 filed");
    assert_eq!(owing(&common, 1_000.0, &never), ["lane: repair r5 filed"]);
    assert_eq!(owing(&common, 1_000.0, &never).len(), 1);
    let taken = take_owing(&common);
    assert_eq!(
        taken,
        [
            "lane: meanwhile, owing nothing: lane-10 landed",
            "lane: repair r5 filed"
        ]
    );
    assert!(owing(&common, 1_000.0, &never).is_empty());
    // an appended red inside its window is held, as the wait holds it
    let at = l7r_shared::iso::parse("2026-11-28T03:00:00Z").unwrap();
    let appended = json!({"line": "lane: r6 appended", "appended": ["abc"]});
    line(&common, "owed", &appended);
    assert!(owing(&common, at + SETTLE_S / 2.0, &never).is_empty());
    assert_eq!(
        owing(&common, at + SETTLE_S * 2.0, &never),
        ["lane: r6 appended"]
    );
}
