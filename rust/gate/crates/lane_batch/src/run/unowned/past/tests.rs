// A stop on a stale snapshot, on a bare directory's log, `develop`'s tip given.

use l7r_os::tempdir::TempDir;

use super::*;
use crate::lines::MODE;
use crate::log;
use crate::run::fixup::tests::{lane, of, strings};

// Batch `id` formed over d1, its attempt 1 run.
fn formed(l: &Lane, id: &str) {
    let fields = json!({"batch": id, "mode": MODE, "snapshot": "d1", "changes": ["c1"]});
    l.append("batch", &fields).unwrap();
    l.append("run", &json!({"batch": id, "n": 1, "code": 2}))
        .unwrap();
}

// Batch `id`'s attempt 1 refused, `develop` at `tip` where past its snapshot.
fn stop(l: &Lane, id: &str, tip: Option<&str>) -> Option<String> {
    let rows = strings(&["first-pass plan-gate.sh: PLAN GATE"]);
    let lines = log::read(l.common);
    ended(
        l,
        (id, "d1", 1),
        &Stop::row(&rows, "at"),
        &lines,
        tip.map(str::to_owned),
    )
    .unwrap()
}

fn last(l: &Lane) -> Batch {
    log::batches(&log::read(l.common)).pop().unwrap()
}

// Asserts FOREIGN_RED_EJECTS_NOTHING.stale_snapshot_reforms.
#[test]
fn an_attempt_refused_with_develop_past_its_snapshot_ends_the_batch_to_re_form_on_the_tip() {
    let dir = TempDir::new("lane-stale-attempt");
    let l = lane(dir.path());
    formed(&l, "lane-1");
    let line = stop(&l, "lane-1", Some("d2")).unwrap();
    assert!(line.contains("develop has moved past its snapshot to d2"));
    assert!(line.contains("(first-pass plan-gate.sh: PLAN GATE)"));
    assert!(line.contains(PAST), "{line}");
    let reformed = &of(dir.path(), REFORMED)[0];
    assert_eq!(
        (&reformed["develop"], &reformed["again"]),
        (&json!("d2"), &json!(false))
    );
    assert!(of(dir.path(), STALE).is_empty());
}

// `develop` at the snapshot: the session's stop, its line read at the next start once `develop` has moved - and by no later attempt.
// Asserts FOREIGN_RED_EJECTS_NOTHING.stale_snapshot_reforms.
#[test]
fn a_stop_with_develop_at_the_snapshot_is_ended_at_a_resume_once_develop_has_moved() {
    let dir = TempDir::new("lane-stale-resume");
    let l = lane(dir.path());
    formed(&l, "lane-1");
    assert!(stop_of(&last(&l)).is_none());
    assert_eq!(at_resume(&l, &last(&l)), Ok(false));
    assert_eq!(stop(&l, "lane-1", None), None);
    assert_eq!(of(dir.path(), STALE)[0]["frozen"], "d1");
    let b = last(&l);
    // no tip of `develop` is read here: not past it
    assert_ne!(at_resume(&l, &b), Ok(true));
    assert!(last(&l).open());
    assert_eq!(resumed(&l, &b, stop_of(&b).unwrap(), "d2"), Ok(true));
    assert!(!last(&l).open());
    assert_eq!(of(dir.path(), "landed")[0]["landed"], json!([]));
    let owed = &of(dir.path(), "owed")[0];
    assert_eq!(owed["info"], true, "{owed}");
    // one attempt ran: the resume ran no other
    assert_eq!(of(dir.path(), "run").len(), 1);
}

// Asserts FOREIGN_RED_EJECTS_NOTHING.stale_snapshot_reforms.
#[test]
fn develop_is_past_a_snapshot_only_on_another_tip_that_holds_it() {
    let tip = |t: Option<&str>, holds: bool| moved(t.map(str::to_owned), "d1", &|_| holds);
    assert_eq!(tip(Some("d2"), true).as_deref(), Some("d2"));
    for none in [
        tip(Some("d2"), false),
        tip(Some("d1"), true),
        tip(Some(""), true),
        tip(None, true),
    ] {
        assert_eq!(none, None);
    }
}

// Asserts FOREIGN_RED_EJECTS_NOTHING.stale_snapshot_reforms.
#[test]
fn a_stale_stop_a_later_attempt_followed_is_spent() {
    let dir = TempDir::new("lane-stale-spent");
    let l = lane(dir.path());
    formed(&l, "lane-1");
    assert_eq!(stop(&l, "lane-1", None), None);
    assert!(stop_of(&last(&l)).is_some());
    l.append("run", &json!({"batch": "lane-1", "n": 2, "code": -1}))
        .unwrap();
    assert!(stop_of(&last(&l)).is_none());
}

// A batch formed again and refused again is formed again on the tip once more, and the session is told.
// Asserts FOREIGN_RED_EJECTS_NOTHING.stale_snapshot_reforms.
#[test]
fn a_re_formed_batch_stopped_so_re_forms_again_and_tells_the_session() {
    let dir = TempDir::new("lane-stale-again");
    let l = lane(dir.path());
    for id in ["lane-1", "lane-2"] {
        formed(&l, id);
        assert_eq!(stop(&l, id, None), None);
        let b = last(&l);
        assert_eq!(resumed(&l, &b, stop_of(&b).unwrap(), "d2"), Ok(true));
    }
    let all = of(dir.path(), REFORMED);
    assert_eq!(
        (&all[0]["again"], &all[1]["again"]),
        (&json!(false), &json!(true))
    );
    let owed = of(dir.path(), "owed").pop().unwrap();
    assert!(owed.get("info").is_none(), "{owed}");
    assert!(owed["line"].as_str().unwrap().contains(AGAIN), "{owed}");
}

// A bisection's stop, some of whose parts landed, says and records what they landed when it is ended at a resume.
// Asserts FOREIGN_RED_EJECTS_NOTHING.stale_snapshot_reforms.
#[test]
fn a_bisection_s_stop_ended_at_a_resume_names_what_its_green_parts_landed() {
    let dir = TempDir::new("lane-stale-parts");
    let l = lane(dir.path());
    formed(&l, "lane-1");
    for fields in [
        json!({"batch": "lane-1", "set": ["c1"], "code": 0}),
        json!({"batch": "lane-1", "set": ["c2"], "failed": true}),
        json!({"batch": "lane-0", "set": ["c2"], "code": 0}),
    ] {
        l.append("push", &fields).unwrap();
    }
    assert_eq!(stop(&l, "lane-1", None), None);
    let b = last(&l);
    assert_eq!(resumed(&l, &b, stop_of(&b).unwrap(), "d2"), Ok(true));
    assert_eq!(of(dir.path(), "landed")[0]["landed"], json!(["c1"]));
    let owed = of(dir.path(), "owed")[0]["line"].to_string();
    assert!(owed.contains("1 change(s) landed in its green parts, nothing ejected"));
}

// Asserts FOREIGN_RED_EJECTS_NOTHING.whole_red_reforms.
#[test]
fn a_whole_red_on_content_no_change_wrote_ends_the_batch_in_its_own_words() {
    let dir = TempDir::new("lane-past-red");
    let l = lane(dir.path());
    formed(&l, "lane-1");
    let rows = strings(&["preflight check-x (docs/a.md)"]);
    let lines = log::read(dir.path());
    let stop = Stop::red(&rows, "at");
    let line = ended(
        &l,
        ("lane-1", "d1", 1),
        &stop,
        &lines,
        Some("d2".to_owned()),
    );
    let line = line.unwrap().unwrap();
    let said = "make done red at attempt 1 on content no change of the batch wrote (preflight check-x (docs/a.md))";
    assert!(line.contains(said), "{line}");
    assert_eq!(of(dir.path(), REFORMED)[0]["red"], true);
}
