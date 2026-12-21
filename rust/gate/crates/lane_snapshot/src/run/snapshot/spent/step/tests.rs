// The spent end's decisions on descriptions held in memory (491 T04, plan D1, D4): no git, no `make`.

use super::super::EVENT;
use super::*;
use crate::run::seam::drive;
use serde_json::json;

// Lane-169's end (468 T157): f2 stopping on the fix-up's own commit.
fn spent() -> Desc {
    let f2 = Finding {
        id: "f2".to_owned(),
        class: Class::Scope,
        on: "abcdef0123456789".to_owned(),
        text: "the fix-up's own empty case".to_owned(),
    };
    Desc {
        id: "lane-1".to_owned(),
        d: "0123456789abcdef".to_owned(),
        found: vec![f2],
        ..Desc::default()
    }
}

// The step's walk, its repair r2, its builder `started`: what was asked and the end line.
fn walk(d: &Desc, started: bool) -> (Vec<Do>, String) {
    let mut asked = Vec::new();
    let end = drive(d, next, |a| {
        asked.push(a.clone());
        Ok(match a {
            Do::File(_) => Outcome::Filed("r2".to_owned()),
            Do::Line(repair) => Outcome::Line(repair),
            Do::Owe { repair, .. } => Outcome::Owed { repair, started },
        })
    });
    (asked, end.unwrap())
}

#[test]
fn a_spent_end_files_its_findings_as_one_repair_writes_its_line_and_says_so() {
    let (asked, end) = walk(&spent(), false);
    let units = vec!["review f2 scope".to_owned()];
    assert_eq!(asked, [Do::File(units), Do::Line("r2".to_owned())]);
    for said in [
        "lane: batch lane-1 (develop's snapshot 0123456789)",
        "review f2 (scope, on abcdef0123): the fix-up's own empty case",
        "ended, nothing landed, nothing ejected",
        "filed as integrate repair r2; no snapshot batch forms until its commit is on develop",
    ] {
        assert!(end.contains(said), "{said}: {end}");
    }
}

#[test]
fn where_the_runner_dispatches_the_repair_s_builder_is_owed_and_the_end_says_how_it_stands() {
    let d = Desc {
        dispatches: true,
        ..spent()
    };
    let (_, plain) = walk(&spent(), false);
    for (started, how) in [(true, STARTED), (false, APART)] {
        let (asked, end) = walk(&d, started);
        let repair = "r2".to_owned();
        let line = plain.clone();
        assert_eq!(asked[2], Do::Owe { repair, line });
        assert!(end.contains(&format!("repair r2, {how};")), "{end}");
    }
}

// 477 T29: a kept carry the end filed as a repair of its own is named as that repair's, never picked a second time; one not filed
// is taken first, as before.
#[test]
fn a_filed_carry_is_named_never_taken_twice() {
    let kept = "refs/l7r/fixup-ended/lane-1";
    let d = |apart: Option<&str>| Desc {
        kept: Some((kept.to_owned(), "abc".to_owned())),
        apart: apart.map(str::to_owned),
        ..spent()
    };
    let filed =
        "carry refs/l7r/fixup-ended/lane-1: filed apart as repair r2, whose hand-in carries it";
    let first = "carry refs/l7r/fixup-ended/lane-1: take it first, git cherry-pick -n abc";
    for (apart, unit) in [(Some("r2"), filed), (None, first)] {
        let (asked, end) = walk(&d(apart), false);
        let units = vec!["review f2 scope".to_owned(), unit.to_owned()];
        assert_eq!(asked[0], Do::File(units));
        assert!(end.contains(unit), "{end}");
    }
}

#[test]
fn the_last_spent_end_holds_until_a_snapshot_batch_forms_after_it() {
    let spent = |r: &str| json!({"event": EVENT, "batch": "lane-1", "repair": r});
    let batch = |mode: &str| json!({"event": "batch", "batch": "lane-2", "mode": mode});
    assert_eq!(last(&[], EVENT), None);
    assert_eq!(last(&[batch(MODE), spent("r2")], EVENT), Some("r2"));
    assert_eq!(last(&[spent("r2"), spent("r3")], EVENT), Some("r3"));
    // a batch of another mode is no snapshot's
    assert_eq!(last(&[spent("r2"), batch("origin")], EVENT), Some("r2"));
    assert_eq!(last(&[spent("r2"), batch(MODE)], EVENT), None);
}

#[test]
fn its_repair_holds_the_next_snapshot_while_open_or_answered_off_develop() {
    let (open, closed) = (|| true, || false);
    assert!(holds(None, &open));
    // closed with no done line (`make repair-moot`)
    assert!(!holds(None, &closed));
    // answered on `staging` alone, then on `develop`
    assert!(holds(Some(false), &closed));
    assert!(!holds(Some(true), &open));
}
