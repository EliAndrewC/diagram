// A red's ejections on a bare directory, where the lines written are the case: which changes are ejected, and what each end of `eject`
// writes. The hold-out and the round arbiter's ask are handed in, so none starts git or `make`.

use std::cell::RefCell;

use super::super::*;
use crate::run::bare::strings;
use crate::run::bare::{bare, hand_ins, sha, Bare, ID};

const D: &str = "0123456789abcdef";

fn snap(b: &Bare) -> Snap<'_> {
    Snap {
        id: ID,
        d: D,
        tree: &b.tree,
    }
}

// A change an earlier ejection held out with its own is not ejected again, and a fix-up one drops stays dropped.
#[test]
fn a_change_held_out_with_an_earlier_one_is_not_ejected_again() {
    let all = hand_ins("abc");
    let todo: Vec<&HandIn> = all.iter().collect();
    let placed: Vec<(usize, Vec<String>)> = (0..3).map(|i| (i, strings(&["row"]))).collect();
    let mut asked = Vec::new();
    let out = each_placed(&todo, &placed, false, |h, units, spent| {
        assert_eq!(units, ["row"]);
        asked.push((h.commit.clone(), spent));
        Ok(Out {
            gone: if h.commit == sha("a") {
                vec![sha("a"), sha("b")]
            } else {
                vec![h.commit.clone()]
            },
            dropped: h.commit == sha("a"),
            ..Out::default()
        })
    });
    assert_eq!(asked, [(sha("a"), false), (sha("c"), true)]);
    let out = out.unwrap();
    assert_eq!(out.gone, [sha("a"), sha("b"), sha("c")]);
    assert!(out.dropped && out.end.is_none());
}

#[test]
fn a_refusal_s_record_files_are_those_its_rows_name() {
    let names =
        "specs/open/features/461-x/notes.md\nspecs/open/features/461-x/other.md\nlib/x.rs\n";
    let rows =
        strings(&["T01: owes its claims round (specs/open/features/461-x/notes.md, lib/x.rs)"]);
    assert_eq!(
        record_files(names, &rows),
        ["specs/open/features/461-x/notes.md"]
    );
}

#[test]
fn a_merge_tree_s_first_line_is_its_tree_and_the_rest_the_conflicts() {
    assert_eq!(conflicting("7ree\na.txt\nb.txt\n"), ["a.txt", "b.txt"]);
    assert!(conflicting("").is_empty());
}

// What the stand-in acts were asked: the changes held out, and the round arbiter's subject, why and files.
#[derive(Default)]
struct Asked {
    held: RefCell<Vec<Vec<String>>>,
    asked: RefCell<Vec<[String; 3]>>,
}

// The ejection of T01 (the commit `a`) red in `lib/two test`, come to `what`, its earlier pin `trips`; its hold-out builds `c` on what it
// holds out, and the round arbiter's ask is said dispatched on `m.json`.
fn came_to(
    b: &Bare,
    trips: &[tripwire::Trip],
    what: Ejected,
    asked: &Asked,
) -> Result<Out, String> {
    let ejection = ejection_of(b);
    came_to_by(b, &ejection, trips, what, asked)
}

// [`came_to`]'s ejection.
fn ejection_of(b: &Bare) -> Ejection {
    let h = &hand_ins("a")[0];
    Ejection {
        branch: STAGING.to_owned(),
        change: h.commit.clone(),
        feature: "461-x".to_owned(),
        tasks: h.tasks.clone(),
        snapshot: D.to_owned(),
        batch: ID.to_owned(),
        why: "red".to_owned(),
        units: strings(&["lib/two test"]),
        attempt: b.dir.path().join("at").to_string_lossy().into_owned(),
        record_red: Vec::new(),
        hold: None,
        repair: None,
    }
}

// [`came_to`] of the ejection given.
fn came_to_by(
    b: &Bare,
    ejection: &Ejection,
    trips: &[tripwire::Trip],
    what: Ejected,
    asked: &Asked,
) -> Result<Out, String> {
    let h = &hand_ins("a")[0];
    b.handed_in(h, &[]);
    let hold = |held: &[String]| {
        asked.held.borrow_mut().push(held.to_vec());
        Ok(HeldOut {
            built_on: vec![sha("c")],
            dropped: true,
        })
    };
    let ask = |subject: &str, why: &str, files: &str| {
        let words = [subject, why, files].map(str::to_owned);
        asked.asked.borrow_mut().push(words);
        "dispatch round-arbiter on m.json".to_owned()
    };
    let acts = Acts {
        hold: &hold,
        ask: &ask,
    };
    ejected_as(&b.lane(), &snap(b), h, ejection, trips, what, &acts)
}

// A change fixed on top is held out of the candidate, the owed line naming its repair, and the batch does not end.
#[test]
fn a_change_fixed_on_top_is_held_out_and_the_batch_goes_on() {
    let b = bare("lane-eject-on-top");
    let what = Ejected::Cannot {
        repair: "r7".to_owned(),
        stops: strings(&["develop holds it"]),
    };
    let asked = Asked::default();
    let out = came_to(&b, &[], what, &asked).unwrap();
    // the change and what its hold-out built on it are gone, the fix-up it dropped said
    assert_eq!(out.gone, [sha("a"), sha("c")]);
    assert!(out.dropped && out.end.is_none());
    assert_eq!(*asked.held.borrow(), [[sha("a")]]);
    assert!(asked.asked.borrow().is_empty());
    assert_eq!(b.events(), ["owed"]);
    let said = &b.lines()[0]["line"];
    let said = said.as_str().unwrap();
    for words in [
        "red in lib/two test on 461-x T01 (aaaaaaaaaa), nothing reverted (develop holds it)",
        "filed as integrate repair r7",
        "held out of the candidate",
    ] {
        assert!(said.contains(words), "{said}");
    }
}

// A change ejected on the round arbiter's ruling is held out as a red one is, its owed line naming the ruling and its words and no red.
#[test]
fn a_change_asked_ejected_is_said_by_its_ruling_and_never_as_a_red() {
    let b = bare("lane-eject-ruled");
    let ruled = Ejection {
        why: ARBITER.to_owned(),
        units: strings(&["continue: Eject it."]),
        attempt: "ask:lane-1-record-gate".to_owned(),
        ..ejection_of(&b)
    };
    let what = Ejected::Cannot {
        repair: "r7".to_owned(),
        stops: strings(&["develop holds it"]),
    };
    let out = came_to_by(&b, &ruled, &[], what, &Asked::default()).unwrap();
    assert_eq!(out.gone, [sha("a"), sha("c")]);
    let said = b.lines()[0]["line"].to_string();
    let by = "asked ejected on the round arbiter's ruling ask:lane-1-record-gate (continue: Eject it.) on 461-x T01";
    assert!(said.contains(by) && !said.contains("red in"), "{said}");
}

// A change pinned red before asks the round arbiter and files no repair; its stop is the change's, marked open, so the batch never
// reads stopped by it.
#[test]
fn a_change_pinned_red_before_is_held_for_the_round_arbiter() {
    let b = bare("lane-eject-held");
    let trip = tripwire::Trip {
        task: "T01".to_owned(),
        n: 2,
        before: tripwire::Pin {
            batch: "lane-0".to_owned(),
            attempt: "/a/lane-0-1.log".to_owned(),
        },
    };
    let what = Ejected::Held {
        revert: String::new(),
        trigger: "ask:lane-461-T01".to_owned(),
        with: Vec::new(),
    };
    let asked = Asked::default();
    let out = came_to(&b, &[trip], what, &asked).unwrap();
    assert_eq!(out.gone, [sha("a"), sha("c")]);
    assert_eq!(*asked.held.borrow(), [[sha("a")]]);
    let [subject, why, files] = asked.asked.borrow()[0].clone();
    assert_eq!(subject, "lane-461-T01");
    assert!(
        why.starts_with("461-x T01 (aaaaaaaaaa) was ejected red again"),
        "{why}"
    );
    assert!(files.starts_with("/a/lane-0-1.log "), "{files}");
    let lines = b.lines();
    let stop = &lines[0];
    assert_eq!(
        (&stop["event"], &stop["why"], &stop["trigger"]),
        (
            &json!("stop"),
            &json!("arbiter"),
            &json!("ask:lane-461-T01")
        )
    );
    assert_eq!(stop["held"], json!([sha("a")]));
    assert!(stop["attempts"]
        .as_str()
        .unwrap()
        .starts_with("/a/lane-0-1.log "));
    assert_ne!(
        karo_lane::lane_log::state_of(&lines),
        karo_lane::lane_log::BatchState::Stopped
    );
    let said = lines.last().unwrap()["line"].as_str().unwrap();
    let owed = "the round arbiter is owed ask:lane-461-T01 - dispatch round-arbiter on m.json";
    assert!(said.contains(owed), "{said}");
    assert!(b.entries().is_empty());
}

// A landing batch's change reverted on `staging`, or found already reverted there, is the runner's error, nothing held out.
#[test]
fn a_landing_batch_s_change_reverted_on_staging_is_the_runner_s_error() {
    let b = bare("lane-eject-reverted");
    for what in [
        Ejected::Settled { revert: None },
        Ejected::Held {
            revert: sha("f"),
            trigger: String::new(),
            with: Vec::new(),
        },
    ] {
        let asked = Asked::default();
        let err = came_to(&b, &[], what, &asked).unwrap_err();
        assert!(
            err.contains("never reverted on staging (477 T644)"),
            "{err}"
        );
    }
    assert!(b.lines().is_empty());
}

// A push that failed twice is one `integrate` entry over every change, with no `eject` line.
#[test]
fn a_push_failed_twice_is_one_entry_over_the_batch_s_changes() {
    let b = bare("lane-push-twice");
    let all = hand_ins("ab");
    let todo: Vec<&HandIn> = all.iter().collect();
    let said = push_failed(&b.lane(), &snap(&b), &todo, "rejected", "at").unwrap();
    assert!(said.contains("its push failed twice (rejected)"), "{said}");
    let entries = b.entries();
    assert_eq!(entries.len(), 1);
    let e = &entries[0];
    assert_eq!(
        (&e["kind"], &e["why"]),
        (&json!("integrate"), &json!("push"))
    );
    assert_eq!(
        (&e["tasks"], &e["ejected"]),
        (&json!(["T01", "T02"]), &json!([]))
    );
    assert!(b.lines().is_empty());
}
