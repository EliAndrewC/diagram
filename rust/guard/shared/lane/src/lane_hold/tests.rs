// The lane's hold: its file written whole, read and removed; a file that does not parse, still a hold; its age and words; and the Stop
// rule's reading, the hand-ins waiting under it, stale only with one waiting past the bound.

use std::path::Path;
use std::process::Command;

use serde_json::json;

use super::{path, read, remove, standing_in, write, Hold, FILE, STALE_S};
use crate::lane_wake::Reading;
use l7r_os::tempdir::TempDir;

// 2026-11-28T19:00:00Z, the hold's time in these tests, in seconds since the epoch.
const AT: f64 = 1_795_892_400.0;

fn hold() -> Hold {
    Hold {
        utc: "2026-11-28T19:00:00Z".to_owned(),
        reason: "the hand landing of T101".to_owned(),
        who: "the tree diagram-backlog".to_owned(),
        wind_down: false,
    }
}

// `git -C <repo> <args>`'s trimmed stdout, the repository held in memory (`testkit::git`).
fn git(repo: &Path, args: &[&str]) -> String {
    if args.first() == Some(&"init") {
        assert!(l7r_os::testkit::git::run(&repo.to_string_lossy(), args).ok());
        return String::new();
    }
    let out = l7r_os::spawn::output(Command::new("git").arg("-C").arg(repo).args(args)).unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

#[test]
fn a_hold_is_written_whole_read_back_and_removed_once() {
    let t = TempDir::new("lane-hold-file");
    assert_eq!(read(t.path()), None);
    assert_eq!(remove(t.path()), Ok(false));
    write(t.path(), &hold()).unwrap();
    assert_eq!(path(t.path()), t.path().join("l7r-lane").join(FILE));
    assert_eq!(read(t.path()), Some(hold()));
    // one JSON object, and nothing left beside it
    let text = std::fs::read_to_string(path(t.path())).unwrap();
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        v,
        json!({"utc": "2026-11-28T19:00:00Z", "reason": "the hand landing of T101", "who": "the tree diagram-backlog"})
    );
    assert_eq!(
        std::fs::read_dir(t.path().join("l7r-lane"))
            .unwrap()
            .count(),
        1
    );
    assert_eq!(remove(t.path()), Ok(true));
    assert_eq!(read(t.path()), None);
}

#[test]
fn a_hold_that_cannot_be_written_or_removed_names_its_file() {
    let t = TempDir::new("lane-hold-unwritable");
    // the lane's directory is a file: nothing can be made under it
    std::fs::write(t.path().join("l7r-lane"), "").unwrap();
    let said = write(t.path(), &hold()).unwrap_err();
    assert!(said.starts_with(&format!("lane: {}: ", path(t.path()).display())));
    let said = remove(t.path()).unwrap_err();
    assert!(said.starts_with(&format!("lane: {}: ", path(t.path()).display())));
}

// Asserts LANE_HOLD_RELEASED.unparsed_is_hold.
#[test]
fn a_file_that_does_not_parse_is_a_hold_all_the_same() {
    let t = TempDir::new("lane-hold-torn");
    std::fs::create_dir_all(t.path().join("l7r-lane")).unwrap();
    std::fs::write(path(t.path()), "{\"utc\": \"2026-1").unwrap();
    let h = read(t.path()).unwrap();
    assert_eq!(h.reason, "its file does not parse");
    assert_eq!(h.age_s(AT), None);
    assert_eq!(
        h.said(AT),
        "since an unread time, by an unread holder: its file does not parse"
    );
    // no age: stale as soon as a hand-in waits, never with none
    let r = Reading::new(t.path().to_path_buf());
    let s = standing_in(&r, AT).unwrap();
    assert_eq!((s.waiting(), s.stale(STALE_S)), (0, false));
    let one = Reading::waited(1);
    let waits = super::Standing { reading: &one, ..s };
    assert!(waits.stale(STALE_S));
}

#[test]
fn a_hold_s_age_and_words_are_read_at_the_time_given() {
    let h = hold();
    assert_eq!(h.age_s(AT + 754.0), Some(754.0));
    // a clock behind the hold's time is no negative age
    assert_eq!(h.age_s(AT - 5.0), Some(0.0));
    assert_eq!(
        h.said(AT + 754.0),
        "12 min, by the tree diagram-backlog: the hand landing of T101"
    );
}

// Asserts LANE_HOLD_RELEASED.stale_bound.
// Asserts LANE_HOLD_RELEASED.named_at_prompt.
#[test]
fn the_stop_rule_reads_the_hand_ins_waiting_under_the_hold_and_its_bound() {
    let t = TempDir::new("lane-hold-standing");
    git(t.path(), &["init", "-q"]);
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let what = ["commit", "-q", "--allow-empty", "-m", "one"];
    git(t.path(), &[&who[..], &what[..]].concat());
    let sha = git(t.path(), &["rev-parse", "HEAD"]);
    let common = t.path().join(".git");
    // no hold: nothing stands, whatever waits
    let r = Reading::new(common.clone());
    assert!(standing_in(&r, AT).is_none());
    write(&common, &hold()).unwrap();
    let s = standing_in(&r, AT + 3600.0).unwrap();
    assert_eq!(
        (s.hold.clone(), s.age_s, s.waiting()),
        (hold(), Some(3600.0), 0)
    );
    assert_eq!(s.said, hold().said(AT + 3600.0));
    // the one line every hook names it by: its age, holder, reason, what waits and the clone's release command
    assert_eq!(
        s.line(t.path()),
        format!("the lane is HELD ({}), 0 hand-in(s) waiting under it - no runner starts until: make -C {} lane-release", s.said, t.path().display())
    );
    // an old hold with nothing waiting under it holds no Stop
    assert!(!s.stale(STALE_S));
    git(t.path(), &["update-ref", "refs/l7r/done/461-T12", &sha]);
    let done = json!({"event": "done", "handed_in": true, "detail": "461 T12", "commit": sha, "utc": "2026-11-28T19:05:00Z"});
    std::fs::write(common.join("builder-pool.log"), format!("{done}\n")).unwrap();
    // a later Stop's reading
    let r = Reading::new(common);
    let young = standing_in(&r, AT + STALE_S - 1.0).unwrap();
    assert_eq!(young.waiting(), 1);
    assert!(!young.stale(STALE_S));
    assert!(standing_in(&r, AT + STALE_S).unwrap().stale(STALE_S));
}

// The wind-down: a hold written with it reads it back, and `winding` says it; a plain hold is no wind-down unless the pool is paused beside
// it; a pause with no hold winds nothing down; a hold's file without the field is a plain hold.
// Asserts LANE_HOLD_RELEASED.wind_down_parks.
#[test]
fn a_wind_down_is_a_hold_that_says_so_or_one_standing_under_the_pool_s_pause() {
    let t = TempDir::new("lane-hold-wind-down");
    let common = t.path();
    assert_eq!(super::winding(common), None);
    // the pool's pause alone winds nothing down: no hold stands
    crate::pool_hold::pause(common, "the GM's cutover", "2026-12-17T16:00:00Z").unwrap();
    assert_eq!(super::winding(common), None);
    // a plain hold under the pause winds the lane down, naming both
    write(common, &hold()).unwrap();
    assert_eq!(
        super::winding(common).as_deref(),
        Some("the lane is held (by the tree diagram-backlog: the hand landing of T101) under the pool's pause (the GM's cutover)")
    );
    crate::pool_hold::resume(common).unwrap();
    // a plain hold with no pause: the batch in flight finishes
    assert_eq!(super::winding(common), None);
    let wound = Hold {
        wind_down: true,
        ..hold()
    };
    write(common, &wound).unwrap();
    assert_eq!(read(common), Some(wound));
    let text = std::fs::read_to_string(path(common)).unwrap();
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["wind_down"], json!(true));
    assert_eq!(
        super::winding(common).as_deref(),
        Some("the lane is wound down by make lane-hold WIND_DOWN=1 (by the tree diagram-backlog: the hand landing of T101)")
    );
}
