// The fix-up as its batch's lines and its ref's reading have it (491 T06, plan D1, D4): no git, no `make`.

use std::cell::Cell;

use serde_json::json;

use super::*;

const ID: &str = "lane-1";

fn line() -> Value {
    json!({"event": "fixup", "batch": ID, "repair": "r1", "base": "b0", "ref": "refs/l7r/batch/lane-1"})
}

fn fixed(commit: &str, code: i32) -> Value {
    json!({"event": "fixed", "batch": ID, "commit": commit, "code": code})
}

fn at(tip: &str, parent: &str) -> At {
    At {
        tip: tip.to_owned(),
        parent: parent.to_owned(),
    }
}

// A ref holding the arrived commit `f1`, each reading of it counted in `asked`.
fn counted(asked: &Cell<usize>) -> impl Fn(&Value) -> Option<At> + '_ {
    |_| {
        asked.set(asked.get() + 1);
        Some(at("f1", "b0"))
    }
}

#[test]
fn a_commit_arrived_only_where_its_parent_is_the_batch_as_carried() {
    assert_eq!(taken(&line(), at("f1", "b0")), Some("f1".to_owned()));
    // nothing on it yet (the batch as carried itself), a ref moved to another commit, no ref, and a line with no base
    assert_eq!(taken(&line(), at("b0", "a0")), None);
    assert_eq!(taken(&line(), at("", "")), None);
    assert_eq!(taken(&line(), at("", "b0")), None);
    assert_eq!(taken(&json!({}), at("f1", "b0")), None);
}

#[test]
fn the_fix_up_s_commit_is_the_last_fixed_line_s_before_the_ref_s() {
    let asked = Cell::new(0);
    let held = counted(&asked);
    assert_eq!(commit(&[], ID, &line(), &held), Some("f1".to_owned()));
    assert_eq!(commit(&[], ID, &line(), &|_| None), None);
    let lines = [
        fixed("f2", 0),
        json!({"event": "fixed", "batch": "lane-2", "commit": "f9"}),
    ];
    assert_eq!(commit(&lines, ID, &line(), &held), Some("f2".to_owned()));
    // a commit a `fixed` line records is never asked of the ref
    assert_eq!(asked.get(), 1);
}

#[test]
fn a_batch_s_fix_up_is_spent_once_asked_and_its_commit_gone_once_dropped() {
    let reads = Cell::new(0);
    let held = counted(&reads);
    let none = fix(&[], ID, &held);
    assert!(!none.spent && !none.waiting && none.commit.is_none());
    let asked = fix(&[line()], ID, &held);
    assert!(asked.spent && !asked.waiting);
    assert_eq!(asked.commit.as_deref(), Some("f1"));
    let waiting = fix(&[line()], ID, &|_| Some(at("b0", "a0")));
    assert!(waiting.spent && waiting.commit.is_none());
    let lines = [line(), fixed("f1", 2)];
    assert!(dropped(&lines, ID) && !dropped(&lines, "lane-2"));
    let gone = fix(&lines, ID, &held);
    assert!(gone.spent && gone.commit.is_none());
    // nor is the ref asked for a commit a run dropped
    assert_eq!(reads.get(), 1);
}

#[test]
fn a_carry_is_the_lane_s_own_stop_only_where_refused_with_no_conflict() {
    let refused = "carry: refused - nothing carried; /t holds unfinished work:";
    assert_eq!(carried(0, "", ""), Carry::Carried);
    assert_eq!(carried(2, refused, "\n"), Carry::Stopped);
    assert_eq!(carried(-1, "", ""), Carry::Stopped);
    assert_eq!(carried(2, refused, "a.txt\n"), Carry::Dropped);
    assert_eq!(
        carried(1, "the carry did not end verified", ""),
        Carry::Dropped
    );
}
