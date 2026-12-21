// The read mark (feature 461 T20) on a scratch common directory: each owed line taken once, the mark moved past complete lines
// only, a mark past the log's end or no number read from the start, nothing created where there is no log, and a reader that cannot
// get the lock taking nothing.

use std::io::Write as _;
use std::path::Path;

use super::{from_mark, owes, take_unread, take_unread_split, unread, wake_lines, MARK, MARK_LOCK};
use l7r_base::names::lane_dir;
use l7r_base::names::LANE_LOG;
use l7r_base::tempdir::TempDir;

fn append(common: &Path, text: &str) {
    std::fs::create_dir_all(lane_dir(common)).unwrap();
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(lane_dir(common).join(LANE_LOG))
        .unwrap();
    f.write_all(text.as_bytes()).unwrap();
}

fn owed(line: &str) -> String {
    format!(
        "{}\n",
        serde_json::json!({"utc": "2026-11-28T03:00:00Z", "event": "owed", "batch": "461-1", "line": line})
    )
}

#[test]
fn each_owed_line_past_the_mark_is_taken_once_and_the_mark_moved() {
    let t = TempDir::new("lane-wake-once");
    append(t.path(), "{\"event\": \"batch\", \"batch\": \"461-1\"}\n");
    append(t.path(), &owed("lane: batch 461-1 landed"));
    append(t.path(), "not json\n");
    assert!(unread(t.path()));
    assert_eq!(take_unread(t.path()), ["lane: batch 461-1 landed"]);
    let len = std::fs::metadata(lane_dir(t.path()).join(LANE_LOG))
        .unwrap()
        .len();
    assert_eq!(
        std::fs::read_to_string(lane_dir(t.path()).join(MARK)).unwrap(),
        len.to_string()
    );
    assert!(!unread(t.path()));
    assert!(take_unread(t.path()).is_empty());
    append(t.path(), &owed("lane: batch 461-2 landed"));
    append(t.path(), &owed("lane: the runner is not running"));
    assert_eq!(
        take_unread(t.path()),
        [
            "lane: batch 461-2 landed",
            "lane: the runner is not running"
        ]
    );
}

#[test]
fn a_torn_last_line_is_left_until_it_is_whole() {
    let t = TempDir::new("lane-wake-torn");
    let whole = owed("lane: batch 461-1 landed");
    let (head, tail) = whole.split_at(20);
    append(t.path(), head);
    assert!(take_unread(t.path()).is_empty());
    assert!(!lane_dir(t.path()).join(MARK).exists());
    append(t.path(), tail);
    assert_eq!(take_unread(t.path()), ["lane: batch 461-1 landed"]);
}

#[test]
fn a_mark_past_the_end_or_no_number_reads_from_the_start() {
    let t = TempDir::new("lane-wake-past");
    append(t.path(), &owed("lane: one"));
    std::fs::write(lane_dir(t.path()).join(MARK), "999999").unwrap();
    assert_eq!(take_unread(t.path()), ["lane: one"]);
    std::fs::write(lane_dir(t.path()).join(MARK), "x").unwrap();
    assert_eq!(take_unread(t.path()), ["lane: one"]);
}

// 501 T20: only the bytes past the mark are read, never the log's head (the lane's log was 15 MB, the prompt reading it whole).
#[test]
fn only_the_bytes_past_the_mark_are_read() {
    let t = TempDir::new("lane-wake-from");
    let (head, tail) = (owed("lane: one"), owed("lane: two"));
    append(t.path(), &head);
    append(t.path(), &tail);
    let log = lane_dir(t.path()).join(LANE_LOG);
    let at = head.len() as u64;
    assert_eq!(
        from_mark(&log, Some(at)).unwrap(),
        (tail.clone().into_bytes(), at)
    );
    assert_eq!(from_mark(&log, Some(999_999)).unwrap().1, 0);
    assert_eq!(
        from_mark(&log, None).unwrap().0,
        format!("{head}{tail}").into_bytes()
    );
    assert!(from_mark(&t.path().join("none"), None).is_none());
}

#[test]
fn no_log_takes_nothing_and_creates_nothing() {
    let t = TempDir::new("lane-wake-none");
    assert!(!unread(t.path()));
    assert!(take_unread(t.path()).is_empty());
    assert!(!lane_dir(t.path()).exists());
}

#[test]
fn a_reader_that_cannot_get_the_lock_takes_nothing() {
    let t = TempDir::new("lane-wake-locked");
    append(t.path(), &owed("lane: one"));
    // the lock's path a directory: no reader can open it, as none can get a lock another holds past LOCK_S
    std::fs::create_dir_all(lane_dir(t.path()).join(MARK_LOCK)).unwrap();
    assert!(take_unread(t.path()).is_empty());
    assert!(unread(t.path()));
}

// 464 T168: an `owed` line written `shown` - the heartbeat the Stop rule's block already showed - is passed over, never taken; the
// mark still moves past it, and the lines around it are taken as ever.
#[test]
fn an_owed_line_written_shown_is_never_taken() {
    let t = TempDir::new("lane-wake-shown");
    append(t.path(), &owed("lane: before"));
    let shown = serde_json::json!({"utc": "2026-11-28T03:00:00Z", "event": "owed", "why": "heartbeat", "shown": true, "line": "lane: shown"});
    append(t.path(), &format!("{shown}\n"));
    append(t.path(), &owed("lane: after"));
    assert_eq!(take_unread(t.path()), ["lane: before", "lane: after"]);
    assert!(!unread(t.path()));
}

#[test]
fn an_owed_line_the_runner_moved_is_never_taken_but_its_wake_is() {
    // 468 T78: the lane's runner dispatched the agent itself, so its line is no wake; the line it writes once that agent ended with
    // no reply recorded carries no mark and is taken
    let t = TempDir::new("lane-wake-moved");
    let moved = serde_json::json!({"utc": "2026-12-02T03:00:00Z", "event": "owed", "batch": "468-1", "review": "/r.md", "moved": true, "line": "lane: moved"});
    append(t.path(), &format!("{moved}\n"));
    append(t.path(), &owed("lane: woke"));
    assert_eq!(take_unread(t.path()), ["lane: woke"]);
}

// RED FIRST (468 T129): an `owed` line written `info` owes the session nothing - [`owes`] is false over it alone - and is taken
// with the next owed line, summed up before it by [`wake_lines`]; the prompt's reader ([`take_unread`]) still shows it whole.
#[test]
fn an_info_line_owes_nothing_and_is_summed_up_with_the_next() {
    let t = TempDir::new("lane-wake-info");
    let info = serde_json::json!({"utc": "2026-12-03T11:11:45Z", "event": "owed", "batch": "lane-130", "info": true, "line": "lane: batch lane-130 landed"});
    append(t.path(), &format!("{info}\n"));
    assert!(unread(t.path()));
    assert!(!owes(t.path()));
    append(t.path(), &owed("lane: r1 owed"));
    assert!(owes(t.path()));
    let taken = take_unread_split(t.path());
    assert_eq!(
        wake_lines(taken),
        [
            "lane: meanwhile, owing nothing: batch lane-130 landed",
            "lane: r1 owed"
        ]
    );
    assert!(!owes(t.path()));
    append(t.path(), &format!("{info}\n"));
    assert_eq!(take_unread(t.path()), ["lane: batch lane-130 landed"]);
}
