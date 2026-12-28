// The tripwire's hold and its ruling over a lane with no repository, the round arbiter's ask a closure: no git, no `make`. The
// ask's own words are tested in `ask/tests.rs`.

use std::cell::RefCell;
use std::fmt::Write as _;

use super::super::bare::{bare, hand_in, Bare};
use super::super::fixup::tests::{changes, phase, redden, reds, strings};
use super::*;

// Attempt 1 of batch `id`, red in `lib/two`'s test.
fn red(id: &str) -> Redden {
    Redden {
        attempt: format!("/a/{id}-1.log"),
        ..redden(&reds(&[phase("test", "lib/two")], ""), &changes(&[]))
    }
}

// What the arbiter was asked: the spec, the subject, the why and the files.
type Asked = RefCell<Vec<[String; 4]>>;

// The round arbiter's ask, kept in `asked`.
fn asker(asked: &Asked) -> impl Fn(&str, &str, &str, &str) -> String + '_ {
    |spec, subject, why, files| {
        let said = [spec, subject, why, files].map(str::to_owned);
        asked.borrow_mut().push(said);
        "dispatch round-arbiter on /tmp/MANIFEST.md".to_owned()
    }
}

// Each of `hs` handed in, then ejected red in batch `id`.
fn out(b: &Bare, asked: &Asked, id: &str, hs: &[HandIn]) -> Result<Vec<String>, String> {
    for h in hs {
        b.handed_in(h, &[]);
    }
    let group = |h| (vec![h], strings(&["lib/two test"]), "red");
    let groups: Vec<Group> = hs.iter().map(group).collect();
    filed(&b.lane(), id, (&b.tree, &red(id)), &groups, &asker(asked))
}

fn rule(b: &Bare, trigger: &str, what: &str) {
    let row = json!({"trigger": trigger, "kind": "ask", "unit": "", "asked": "q", "ruling": "continue", "why": "w", "what": what});
    let at = b.clone.join("specs/open/features/461-x/arbiter.jsonl");
    let mut text = std::fs::read_to_string(&at).unwrap_or_default();
    let _ = writeln!(text, "{row}");
    std::fs::write(at, text).unwrap();
}

#[test]
fn a_task_pinned_twice_files_no_second_repair_and_its_ruling_s_repair_is_filed_once_a_third_pin_asked_anew(
) {
    let b = bare("lane-eject-trip");
    let (l, asked) = (b.lane(), Asked::default());
    let first = hand_in("461", &["T02"], "a");
    assert_eq!(
        out(&b, &asked, "lane-1", &[first.clone()]),
        Ok(vec![first.commit])
    );
    assert_eq!((b.entries().len(), asked.borrow().len()), (1, 0));
    // the second pin: beside another task's red, which is filed
    let again = hand_in("461", &["T02"], "b");
    let other = hand_in("461", &["T01"], "c");
    let before = b.lines().len();
    let both = [again.clone(), other.clone()];
    let err = out(&b, &asked, "lane-2", &both).unwrap_err();
    assert_eq!(
        b.events()[before..],
        ["eject", "owed", "eject", "stop", "owed"]
    );
    let lines = b.lines()[before..].to_vec();
    assert_eq!(
        (&lines[0]["change"], &lines[0]["repair"]),
        (&json!(other.commit), &json!("r2"))
    );
    let held = &lines[2];
    assert_eq!(
        (&held["change"], &held["repair"], &held["why"]),
        (&json!(again.commit), &json!(null), &json!("red"))
    );
    assert_eq!(
        (&held["arbiter"], &held["attempt"]),
        (&json!("ask:lane-461-T02"), &json!("/a/lane-2-1.log"))
    );
    let stop = &lines[3];
    assert_eq!(
        (&stop["why"], &stop["trigger"], &stop["spec"]),
        (
            &json!("arbiter"),
            &json!("ask:lane-461-T02"),
            &json!("461-x")
        )
    );
    assert_eq!(
        (&stop["tasks"], &stop["held"]),
        (&json!(["T02"]), &json!([again.commit]))
    );
    assert_eq!(lines[4][crate::lines::STOPPED], true);
    assert_eq!(lines[4]["line"], err);
    assert_eq!(
        err,
        "lane: batch lane-2 stopped at attempt 1 - 461 T02 red again (red: lib/two test; pinned before in batch lane-1), no repair filed: the round arbiter is owed ask:lane-461-T02 - dispatch round-arbiter on /tmp/MANIFEST.md; once make arbiter-ruled records its ruling, make lane-start files its repair (why arbiter)"
    );
    let why = "461 T02 was ejected red by the landing lane again (pin 2): batch lane-1, then batch lane-2 at attempt 1 (red: lib/two test). The lane filed no second repair. Rule: continue (the work its repair then does), accept, or a process fault.";
    let files = "/a/lane-1-1.log /a/lane-2-1.log";
    let said = ["461-x", "lane-461-T02", why, files].map(str::to_owned);
    assert_eq!(asked.borrow()[..], [said]);
    // no ruling, or one on another trigger, files nothing
    assert_eq!(file_ruled(&l), Ok(false));
    rule(&b, "ask:lane-461-T09", "x");
    assert_eq!(file_ruled(&l), Ok(false));
    // the ruling, read in the coordinator's tree, files one repair, once
    rule(&b, "ask:lane-461-T02", "fix the test");
    let before = b.lines().len();
    assert_eq!(file_ruled(&l), Ok(true));
    assert_eq!(file_ruled(&l), Ok(false));
    assert_eq!(b.events()[before..], ["eject", "owed"]);
    let lines = b.lines()[before..].to_vec();
    assert_eq!(
        (&lines[0]["of_batch"], &lines[0]["batch"], &lines[0]["why"]),
        (&json!("lane-2"), &json!(null), &json!("arbiter"))
    );
    assert_eq!(
        lines[1]["line"],
        "lane: the round arbiter ruled ask:lane-461-T02 continue - 461 T02 of batch lane-2 filed as repair r3 (arbiter: continue: fix the test) - make builder-next hands it to a fresh builder"
    );
    assert_eq!(
        b.entries()[2],
        json!({"repair": "r3", "feature": "461-x", "tasks": ["T02"], "kind": "fix", "ejected": [again.commit], "batch": "lane-2",
            "why": "arbiter", "units": ["continue: fix the test"], "attempt": "ask:lane-461-T02"})
    );
    // its repair red again: a subject of its own, which the stale ruling answers with nothing
    let third = hand_in("461", &["T02"], "d");
    let err = out(&b, &asked, "lane-3", &[third]).unwrap_err();
    assert!(err.contains("is owed ask:lane-461-T02-3 - "), "{err}");
    assert_eq!(asked.borrow()[1][3], "/a/lane-2-1.log /a/lane-3-1.log");
    assert_eq!(file_ruled(&l), Ok(false));
    assert_eq!(b.entries().len(), 3);
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.fixed_on_top_instead.
// Catches a ruling's repair filed as a plain fix for a change nothing reverted, whose handout applies the change onto a `staging` that
// holds it; and one filed as a fix on top because another batch left the change standing.
#[test]
fn the_ruling_on_a_change_left_standing_files_a_repair_on_top_and_on_one_reverted_a_fix() {
    let b = bare("lane-eject-ruled-stands");
    let l = b.lane();
    rule(&b, "ask:lane-461-T02", "fix the test");
    let hold = |batch: &str, change: &str, on_top: bool| {
        let mut out = json!({"batch": batch, "change": change, "repair": null, "why": "red", "arbiter": "ask:lane-461-T02"});
        if on_top {
            out["on_top"] = json!(true);
        }
        l.append("eject", &out).unwrap();
    };
    let stop = |batch: &str, change: &str| {
        let line = json!({"batch": batch, "why": "arbiter", "trigger": "ask:lane-461-T02", "spec": "461-x", "tasks": ["T02"], "held": [change]});
        l.append("stop", &line).unwrap();
    };
    hold("check-1", "aaaa", true);
    stop("check-1", "aaaa");
    hold("check-2", "aaaa", false);
    stop("check-2", "aaaa");
    assert_eq!(file_ruled(&l), Ok(true));
    let kinds: Vec<_> = b
        .entries()
        .iter()
        .map(|e| (e["batch"].clone(), e["kind"].clone(), e["why"].clone()))
        .collect();
    let of = |batch: &str, kind: &str| (json!(batch), json!(kind), json!("arbiter"));
    assert_eq!(kinds, [of("check-1", "integrate"), of("check-2", "fix")]);
}

// A batch whose held changes are of two features asks once for each, under its own spec, and stops once.
#[test]
fn second_pins_of_two_features_ask_the_arbiter_under_each_and_stop_the_batch_once() {
    let b = bare("lane-eject-trip-mixed");
    let asked = Asked::default();
    let of = |a, c| [hand_in("461", &["T02"], a), hand_in("462", &["T02"], c)];
    out(&b, &asked, "lane-1", &of("a", "b")).unwrap();
    let before = b.lines().len();
    let err = out(&b, &asked, "lane-2", &of("c", "d")).unwrap_err();
    assert_eq!(
        b.events()[before..],
        ["eject", "stop", "eject", "stop", "owed"]
    );
    let asked = asked.borrow();
    let to: Vec<[&str; 2]> = asked.iter().map(|a| [&a[0][..], &a[1][..]]).collect();
    assert_eq!(to, [["461-x", "lane-461-T02"], ["462-y", "lane-462-T02"]]);
    assert!(err.contains("461 T02 red again") && err.contains(" | lane: batch lane-2"));
    assert_eq!(b.entries().len(), 2);
}

// A refusal pins nothing: met again, its task has a second repair and no ask.
#[test]
fn a_refusal_met_again_is_a_second_repair_never_a_trip() {
    let b = bare("lane-eject-refusal");
    let asked = Asked::default();
    for (id, c) in [("lane-1", "a"), ("lane-2", "b")] {
        let h = hand_in("461", &["T02"], c);
        b.handed_in(&h, &[]);
        let group: Group = (vec![&h], strings(&["T02: not started"]), REFUSAL);
        let gone = filed(&b.lane(), id, (&b.tree, &red(id)), &[group], &asker(&asked));
        assert_eq!(gone, Ok(vec![h.commit.clone()]));
    }
    assert_eq!(b.events(), ["eject", "owed", "eject", "owed"]);
    assert!(asked.borrow().is_empty());
}

#[test]
fn a_group_whose_units_the_record_does_not_name_says_so() {
    let h = hand_in("461", &["T01"], "a");
    assert_eq!(
        said(&(vec![&h], Vec::new(), "red")),
        "red: the record names none"
    );
}

// A placed red's second pin asks the arbiter by `make arbiter-ask` in the lane's tree, which holds no Makefile here.
#[test]
fn a_placed_red_s_second_pin_is_asked_by_the_lane_s_own_make() {
    let b = bare("lane-eject-ask");
    let units = strings(&["lib/two test"]);
    let mut came = Vec::new();
    for (id, c) in [("lane-1", "a"), ("lane-2", "b")] {
        let h = hand_in("461", &["T02"], c);
        b.handed_in(&h, &[]);
        let placed = [(0, units.clone())];
        came.push(eject(&b.lane(), id, &b.tree, &[&h], &red(id), &placed));
    }
    assert_eq!(came[0], Ok(vec![hand_in("461", &["T02"], "a").commit]));
    let err = came.pop().unwrap().unwrap_err();
    let asked = "make arbiter-ask SUBJECT=lane-461-T02 ";
    assert!(err.contains(asked), "{err}");
    assert_eq!(b.lines()[0]["how"], "record");
}

// Two held changes of one feature are one ask of the arbiter, naming both.
#[test]
fn two_held_changes_of_one_feature_are_asked_of_the_arbiter_once() {
    let b = bare("lane-eject-two-held");
    let asked = Asked::default();
    let set = |c: [&str; 2]| {
        [
            hand_in("461", &["T01"], c[0]),
            hand_in("461", &["T02"], c[1]),
        ]
    };
    assert_eq!(
        out(&b, &asked, "lane-1", &set(["a", "b"])).unwrap().len(),
        2
    );
    out(&b, &asked, "lane-2", &set(["c", "d"])).unwrap_err();
    assert_eq!((b.entries().len(), asked.borrow().len()), (2, 1));
    let stops = b.events().iter().filter(|e| *e == "stop").count();
    assert_eq!(stops, 1);
}

#[test]
fn a_carry_s_stop_lines_are_its_own_and_the_landing_s_alone() {
    let output = "Auto-merging a.txt\n  carry: a.txt conflicts\nland: the carry did not end\nmake: *** [x]\n";
    let own = ["carry: a.txt conflicts", "land: the carry did not end"];
    assert_eq!(stop_lines(output), own);
}
