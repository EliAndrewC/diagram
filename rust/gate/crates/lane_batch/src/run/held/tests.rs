// A held change put off, on lines held in memory (491 T08, plan D4; 461 T123): no git, no `make`. The end's lines are `sets/tests.rs`'s.

use super::super::bare::{bare, hand_ins, ID};
use super::super::fixup::tests::strings;
use super::*;

fn landed(held: &[&str], main: &str, at: f64) -> Value {
    json!({"event": "landed", "hold": {"held": held, "main": main, "at": at}})
}

#[test]
fn a_held_change_is_put_off_until_main_moves_or_its_recheck_is_due() {
    let lane = [landed(&["a", "b"], "m1", 1000.0)];
    let at = |main: &str, now: f64| off(&lane, main, now).into_iter().collect::<Vec<_>>();
    assert_eq!(at("m1", 1000.0), ["a", "b"]);
    assert_eq!(at("m1", 999.0 + HOLD_RECHECK_S), ["a", "b"]);
    assert!(at("m1", 1000.0 + HOLD_RECHECK_S).is_empty());
    assert!(at("m2", 1000.0).is_empty());
}

// The last hold of a change alone counts; a landed line with no hold, or one with no main, none.
#[test]
fn a_change_held_again_is_put_off_by_its_last_hold_alone() {
    let lane = [
        landed(&["a"], "m2", 1000.0),
        landed(&["a"], "m1", 1000.0),
        json!({"event": "landed"}),
        json!({"event": "landed", "hold": {"held": ["b"]}}),
    ];
    assert!(off(&lane, "m2", 1000.0).is_empty());
    assert_eq!(off(&lane, "m1", 1000.0).len(), 1);
    let b = bare("lane-held-off");
    assert!(put_off(&b.lane(), &lane).is_empty());
}

// 462 T636: a hold a filing ends names the filing, not a task's landing; one whose rows name no command says none.
#[test]
fn a_hold_a_filing_ends_is_said_as_such_and_one_naming_no_command_names_none() {
    let b = bare("lane-held-say");
    let (l, one) = (b.lane(), hand_ins("a"));
    let waited = [&one[0]];
    let said = |commands: &[&str]| {
        let words = Words {
            rows: strings(&["T01: no report"]),
            commands: strings(commands),
            attempt: "at".to_owned(),
        };
        let hold = record(&l, &[], (&waited, &words)).unwrap();
        assert_eq!(hold["again"], false);
        say(&l, ID, (&waited, &words), &hold).unwrap();
        let line = b.lines().pop().unwrap();
        line["line"].as_str().unwrap().to_owned()
    };
    let filing = said(&["make feature-report F=461 WRITE=1"]);
    let reaches = "the hold ends once the filing it names reaches main - run (make feature-report F=461 WRITE=1); the runner goes on";
    assert!(filing.contains(reaches), "{filing}");
    let bare = said(&[]);
    let lands = "the hold ends when the task holding it lands, beside them; the runner goes on";
    assert!(bare.contains(lands), "{bare}");
    assert_eq!(record(&l, &[], (&[], &Words::default())), None);
}
