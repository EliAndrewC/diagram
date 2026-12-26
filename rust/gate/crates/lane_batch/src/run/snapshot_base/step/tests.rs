// The review step's decisions, on descriptions held in memory: no git, no `make`. The step on a real repository is tested in
// `rust/gate/crates/lane_snapshot/src/run/tests/e2e/review.rs`.

use super::*;
use crate::run::seam::drive;
use serde_json::json;

const FIX: &str = "abcdef0123456789abcdef0123456789abcdef01";

fn desc(state: State) -> Desc {
    Desc {
        state,
        said: false,
        fix: None,
        spent: false,
        open: Vec::new(),
        beside: None,
    }
}

fn found(ids: &[&str]) -> Found {
    ids.iter()
        .map(|i| ((*i).to_owned(), Class::Scope))
        .collect()
}

// An open finding on a change of the set.
fn on_change(id: &str) -> Open {
    Open {
        id: id.to_owned(),
        class: Class::Scope,
        change: true,
        ejected: false,
        held: true,
    }
}

fn red(open: Vec<Open>) -> Desc {
    let ids: Vec<&str> = open.iter().map(|o| o.id.as_str()).collect();
    let state = State::Red(found(&ids));
    Desc {
        open,
        ..desc(state)
    }
}

fn arrived(checked: bool, said: bool) -> Arrived {
    let commit = FIX.to_owned();
    Arrived {
        commit,
        checked,
        said,
    }
}

fn gate(n: u64, red: bool) -> Beside {
    Beside { n: Some(n), red }
}

// What the decider asks of `d`, with each call answered as the actor answers it, and the step's end.
fn walk(d: &Desc) -> (Vec<Do>, Fin) {
    let mut asked = Vec::new();
    let end = drive(d, next, |a| {
        asked.push(a.clone());
        Ok(match a {
            Do::Say(of) => Outcome::Said(of),
            Do::Beside(_) => Outcome::Gated,
            Do::Drop => Outcome::Dropped,
        })
    });
    (asked, end.unwrap())
}

#[test]
fn an_owed_review_is_said_once_with_the_gate_run_beside_it_and_holds_the_batch() {
    let (asked, end) = walk(&desc(State::Owed));
    assert_eq!(asked, [Do::Say(None), Do::Beside(None)]);
    assert_eq!(end, Fin::Owed);
    // said before: no second line, no second gate
    let d = Desc {
        said: true,
        ..desc(State::Owed)
    };
    assert_eq!(walk(&d), (Vec::new(), Fin::Owed));
}

#[test]
fn a_clear_reply_lands_on_a_green_gate_beside_it_and_reads_a_red_one_with_no_landing_run() {
    assert_eq!(walk(&desc(State::Green)), (Vec::new(), Fin::Land(None)));
    let beside = |red| Desc {
        beside: Some(gate(1, red)),
        ..desc(State::Green)
    };
    assert_eq!(walk(&beside(false)).1, Fin::Land(Some(1)));
    assert_eq!(walk(&beside(true)).1, Fin::Gate(State::Green));
}

#[test]
fn a_red_review_is_gated_with_its_findings_but_those_on_an_ejected_change() {
    let out = Open {
        ejected: true,
        ..on_change("f2")
    };
    let d = red(vec![on_change("f1"), out.clone()]);
    let red_on = |ids: &[&str]| Fin::Gate(State::Red(found(ids)));
    assert_eq!(walk(&d), (Vec::new(), red_on(&["f1"])));
    // every finding's change ejected: the attempt runs as a green review's
    assert_eq!(walk(&red(vec![out])).1, Fin::Land(None));
    // before the fix-up a finding on no change of the set is the fix-up's too
    let d = red(vec![Open {
        change: false,
        ..on_change("f1")
    }]);
    assert_eq!(walk(&d).1, red_on(&["f1"]));
}

#[test]
fn a_fix_up_s_arrival_owes_its_check_once_with_the_second_gate_beside_it() {
    let d = |checked, said| Desc {
        fix: Some(arrived(checked, said)),
        spent: true,
        ..red(vec![on_change("f1")])
    };
    let of = Some(FIX.to_owned());
    let (asked, end) = walk(&d(false, false));
    assert_eq!(asked, [Do::Say(of.clone()), Do::Beside(of)]);
    assert_eq!(end, Fin::Owed);
    assert_eq!(walk(&d(false, true)), (Vec::new(), Fin::Owed));
    // its check recorded, the finding left open on a change of the set: gated, placed and ejected, no second fix-up
    let left = Fin::Gate(State::Red(found(&["f1"])));
    assert_eq!(walk(&d(true, true)), (Vec::new(), left));
    // an unchecked fix-up of a review not red owes nothing
    let green = Desc {
        fix: Some(arrived(false, false)),
        ..desc(State::Green)
    };
    assert_eq!(walk(&green).1, Fin::Land(None));
}

#[test]
fn a_stopping_finding_no_ejection_takes_out_ends_the_batch_its_gate_dropped() {
    // on the fix-up's own commit, beside one on a change of the set
    let own = Open {
        change: false,
        ..on_change("f2")
    };
    let spent = |open| Desc {
        spent: true,
        ..red(open)
    };
    let (asked, end) = walk(&spent(vec![on_change("f1"), own.clone()]));
    assert_eq!(asked, [Do::Drop]);
    assert_eq!(end, Fin::Spent(found(&["f2"])));
    // on a change already ejected, or one a hold-out left out of the candidate: nothing held, the attempt lands
    let gone = Open {
        ejected: true,
        ..own.clone()
    };
    let out = Open { held: false, ..own };
    assert_eq!(walk(&spent(vec![gone, out])), (Vec::new(), Fin::Land(None)));
}

#[test]
fn the_gate_beside_is_read_by_its_own_attempt_over_the_same_tree_alone() {
    let line = json!({"event": BESIDE, "batch": "lane-1", "n": 1, "head": "c1", "done": 2});
    let other = json!({"event": BESIDE, "batch": "lane-2", "n": 1, "head": "c1", "done": 0});
    let lane = [line.clone(), other];
    assert_eq!(standing(&lane, "lane-1", 1, "c1"), Some(&line));
    // a later attempt, a tree since moved, a batch with none
    assert_eq!(standing(&lane, "lane-1", 2, "c1"), None);
    assert_eq!(standing(&lane, "lane-1", 1, "c2"), None);
    assert_eq!(standing(&lane, "lane-3", 1, "c1"), None);
    // the last line alone, dropped
    let dropped =
        json!({"event": BESIDE, "batch": "lane-1", "n": 1, "head": "c1", "dropped": true});
    assert_eq!(standing(&[line, dropped], "lane-1", 1, "c1"), None);
}

#[test]
fn an_owed_line_asks_its_own_batch_s_review_or_its_own_fix_up_s_check() {
    let lane = [
        json!({"event": "owed", "batch": "lane-1", "line": "a wake"}),
        json!({"event": "owed", "batch": "lane-2", FIELD: "b.md"}),
        json!({"event": "fixup", "batch": "lane-1", FIELD: "b.md"}),
    ];
    assert!(!said(&lane, "lane-1", None));
    assert!(said(&lane, "lane-2", None));
    assert!(!said(&lane, "lane-2", Some(FIX)));
    let check = [json!({"event": "owed", "batch": "lane-2", FIELD: "b.md", FIXUP: FIX})];
    assert!(said(&check, "lane-2", Some(FIX)));
}

// Batch lane-1 in `state`, its last `owed` line naming the fix-up `fixup` (none: the review's own).
fn batch(state: BatchState, fixup: Option<&str>) -> Batch {
    let owed = json!({"event": "owed", "batch": "lane-1", FIELD: "b.md", FIXUP: fixup});
    Batch {
        id: "lane-1".to_owned(),
        changes: Vec::new(),
        lines: vec![json!({"event": "batch", "batch": "lane-1"}), owed],
        state,
    }
}

// The findings log of a reply: f1 on `one`, f2 on `two`.
fn replied() -> Vec<Value> {
    let finding = |id: &str, on: &str| json!({"event": "finding", "batch": "lane-1", "id": id, "class": "scope", "commit": on, "text": "t"});
    vec![
        finding("f1", "1111111111"),
        finding("f2", "2222222222"),
        json!({"event": "reviewed", "batch": "lane-1"}),
    ]
}

#[test]
fn a_held_batch_waits_for_the_reply_its_owed_line_asks() {
    let review = batch(BatchState::Reviewing, None);
    assert!(waiting(&review, &[]));
    assert!(!waiting(&review, &replied()));
    let check = batch(BatchState::Reviewing, Some(FIX));
    assert!(waiting(&check, &replied()));
    let fixed = json!({"event": "fixed", "batch": "lane-1", "commit": FIX, "ids": ["f1"]});
    assert!(!waiting(&check, &[replied(), vec![fixed]].concat()));
    // awaiting a fix-up owed beside its review: the last line is the review's own and the review is still owed
    assert!(waiting(&batch(BatchState::Fixing, None), &[]));
    assert!(!waiting(&batch(BatchState::Fixing, None), &replied()));
    assert!(!waiting(&batch(BatchState::Fixing, Some(FIX)), &[]));
    assert!(!waiting(&batch(BatchState::Halving, None), &[]));
}

#[test]
fn a_red_reply_joins_the_fix_up_owed_beside_it_but_for_an_ejected_change_s_findings() {
    let fixing = batch(BatchState::Fixing, None);
    let both = ["review f1 scope", "review f2 scope"];
    assert_eq!(reply(&fixing, &replied(), &[]), both);
    let eject = json!({"event": "eject", "batch": "lane-1", "change": "2222222222"});
    assert_eq!(reply(&fixing, &replied(), &[eject]), both[..1]);
    // a reply not recorded, a check's own line, a batch not awaiting its fix-up
    assert!(reply(&fixing, &[], &[]).is_empty());
    assert!(reply(&batch(BatchState::Fixing, Some(FIX)), &replied(), &[]).is_empty());
    assert!(reply(&batch(BatchState::Reviewing, None), &replied(), &[]).is_empty());
}

// Each reader passes over the lines beside its own: another event's, another batch's, another finding's.
#[test]
fn a_finding_s_commit_a_gate_s_line_and_the_line_asked_are_read_past_every_other_line() {
    let mut log = replied();
    log.insert(
        0,
        json!({"event": "answered", "batch": "lane-1", "id": "f2", "commit": "3"}),
    );
    log.insert(
        0,
        json!({"event": "finding", "batch": "lane-2", "id": "f2", "commit": "4"}),
    );
    let two = Some("2222222222".to_owned());
    assert_eq!(commit_of(&log, "lane-1", "f2"), two);
    assert_eq!(commit_of(&log, "lane-1", "f9"), None);
    let line = json!({"event": BESIDE, "batch": "lane-1", "n": 1, "head": "c1"});
    let run = json!({"event": "run", "batch": "lane-1", "n": 1, "head": "c1"});
    let lane = [line.clone(), run];
    assert_eq!(standing(&lane, "lane-1", 1, "c1"), Some(&line));
    let mut b = batch(BatchState::Fixing, None);
    b.lines
        .push(json!({"event": "taken", "batch": "lane-1", FIELD: "c.md"}));
    b.lines
        .push(json!({"event": "owed", "batch": "lane-1", "line": "a wake"}));
    assert_eq!(asked(&b).unwrap()[FIELD], "b.md");
}
