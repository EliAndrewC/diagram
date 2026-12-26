// The changes asked ejected by hand, read from a log's lines and each ejected by a function handed in: no git.

use serde_json::json;

use super::*;
use crate::run::bare::{bare, hand_ins, sha, strings, ID};

const TRIGGER: &str = "ask:lane-1-record-gate";

fn ask(batch: &str, c: &str) -> Value {
    json!({"event": EVENT, "batch": batch, "change": sha(c), "ruling": TRIGGER, "units": ["continue: Eject it."]})
}

// An ask is the batch's own, of a change still in its set: one of another batch, or of a change that left, is none, so that no ask
// is carried out twice. It carries the ruling's trigger and units.
#[test]
fn a_ruling_s_ask_names_a_change_still_in_the_batch_s_set() {
    let all = hand_ins("ab");
    let set: Vec<&HandIn> = all.iter().collect();
    let lane = [
        ask("lane-9", "a"),
        ask(ID, "c"),
        json!({"event": "eject", "batch": ID, "change": sha("a")}),
        ask(ID, "b"),
    ];
    let want = Ask {
        at: 1,
        trigger: TRIGGER.to_owned(),
        units: strings(&["continue: Eject it."]),
    };
    assert_eq!(asks(&lane, ID, &set), [want]);
    // the change ejected, a resumed batch's set holds it no more
    assert!(asks(&lane, ID, &set[..1]).is_empty());
}

// Each change asked is ejected once, one that left with an earlier one not again, and the later ejection is told that the fix-up was
// dropped. With no ask nothing is ejected, and an ejection's error is the step's.
#[test]
fn each_change_asked_is_ejected_once_and_none_where_none_is_asked() {
    let all = hand_ins("abc");
    let set: Vec<&HandIn> = all.iter().collect();
    let lane = ["a", "b", "c"].map(|c| ask(ID, c));
    let asked = asks(&lane, ID, &set);
    let mut made = Vec::new();
    let out = each_ask(&set, &asked, |a, dropped| {
        made.push((a.at, dropped));
        // `b` is built on `a` and leaves with it
        let gone = if a.at == 0 { vec!["a", "b"] } else { vec!["c"] };
        Ok(Out {
            gone: gone.into_iter().map(sha).collect(),
            dropped: true,
            ..Out::default()
        })
    });
    let out = out.unwrap().unwrap();
    assert_eq!(made, [(0, false), (2, true)]);
    assert_eq!(out.gone, ["a", "b", "c"].map(sha));
    assert!(out.dropped);
    let fails = |_: &Ask, _: bool| Err("no".to_owned());
    assert_eq!(each_ask(&set, &asked, fails), Err("no".to_owned()));
    assert_eq!(each_ask(&set, &[], fails), Ok(None));
}

// An ask that the lane's tree cannot carry out, being no repository, is the step's error and files nothing.
#[test]
fn an_ask_that_cannot_be_carried_out_is_the_step_s_error() {
    let b = bare("lane-asked-ejected");
    let all = hand_ins("ab");
    let set: Vec<&HandIn> = all.iter().collect();
    let s = Snap {
        id: ID,
        d: "0123456789abcdef",
        tree: &b.tree,
    };
    assert_eq!(eject(&b.lane(), &s, &set), Ok(None));
    let fields = json!({"batch": ID, "change": sha("b"), "ruling": TRIGGER, "units": ["continue: Eject it."]});
    b.append(EVENT, &fields);
    let err = eject(&b.lane(), &s, &set).unwrap_err();
    assert!(err.contains("is no git tree"), "{err}");
    assert!(b.entries().is_empty());
}
