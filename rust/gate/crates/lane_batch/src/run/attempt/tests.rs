// A red attempt's first-pass refusal read on reds held in memory (491 T06, plan D4): no git, no `make`.

use l7r_base::tempdir::TempDir;

use super::super::fixup::tests::{changes, lane, redden, reds, row};
use super::*;

const CLAIM: &str = "claims-gate.sh: a claim owed (b.txt::reach#the-reach): make claims-owed";

// The reading of a refusal on [`CLAIM`] over T01 (`a.txt`) and T02 (`b.txt`), `own` the units the fix-up's delta holds.
fn read(tag: &str, own: Vec<String>) -> Attempt {
    let t = TempDir::new(tag);
    let set = changes(&["a.txt", "b.txt"]);
    let text = row(CLAIM);
    let red = reds(&[], &text);
    let refused = attribute::refusal(&red, &set);
    let mut out = redden(&red, &set);
    out.own = own;
    let of = ("lane-9", t.path());
    read_refusal(&lane(t.path()), of, (2, false), &text, refused, out).unwrap()
}

// 461 T168: a row over the fix-up's own delta is its red, which drops it, though a change holds the file too; a row naming only a
// change's file is that change's refusal.
#[test]
fn a_row_the_fix_up_s_delta_holds_is_its_red_and_any_other_its_change_s_refusal() {
    let unit = format!("first-pass {CLAIM}");
    let red = read("lane-attempt-own-row", vec![unit]);
    assert!(matches!(red, Attempt::Red(r) if r.own.len() == 1));
    let routed = read("lane-attempt-row", Vec::new());
    assert!(matches!(routed, Attempt::Refused(_, named) if named.len() == 1 && named[0].0 == 1));
}

// 468 T18: the fix-up owed while its gate ran answers the attempt, so a refusal that names a change is read as its red and waits.
#[test]
fn a_refusal_of_an_attempt_whose_fix_up_is_owed_early_is_its_red() {
    let t = TempDir::new("lane-attempt-early");
    let l = lane(t.path());
    let set = changes(&["a.txt", "b.txt"]);
    let text = row(CLAIM);
    let red = reds(&[], &text);
    let out = redden(&red, &set);
    let early = serde_json::json!({"batch": "lane-9", "n": 2, "repair": "r1", "early": true, "attempt": out.attempt});
    l.append(fixup::KIND, &early).unwrap();
    let refused = attribute::refusal(&red, &set);
    let read = read_refusal(&l, ("lane-9", t.path()), (2, false), &text, refused, out);
    assert!(matches!(read, Ok(Attempt::Red(r)) if r.own.is_empty()));
}
