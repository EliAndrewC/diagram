// The order of a hold-out's calls, on chains held in memory: no git.

use super::*;
use crate::run::bare::strings;

// The chain of `names`, each commit its own change; the changes `held`.
fn desc(names: &[&str], held: &[&str]) -> Desc {
    let link = |n: &&str| Link {
        sha: (*n).to_owned(),
        from: (*n).to_owned(),
        held: held.contains(n),
        bare: false,
    };
    Desc {
        chain: names.iter().map(link).collect(),
        held: strings(held),
    }
}

// The calls made over `d`, and what came of them: the pick of a commit in `stops` stops as it says and any other is copied as
// `<sha>'`, `hunks` whether hunks can be taken, `reverts` whether a revert can be made.
fn walk(
    d: &Desc,
    stops: &[(&str, Stopped)],
    (hunks, reverts): (Option<&str>, bool),
) -> (Vec<Do>, Result<Made, String>) {
    let (mut calls, mut outs) = (Vec::new(), Vec::new());
    loop {
        let a = match next(d, &outs) {
            Action::Do(a) => a,
            Action::End(end) => return (calls, end),
        };
        outs.push(match &a {
            Do::Pick(c) => stops.iter().find(|(s, _)| s == c).map_or_else(
                || Outcome::Picked(format!("{c}'")),
                |(_, s)| Outcome::Stopped(s.clone()),
            ),
            Do::Hunks(_) => Outcome::Hunks(hunks.map(str::to_owned)),
            Do::Revert(_) => Outcome::Reverted(reverts),
        });
        calls.push(a);
    }
}

fn pick(c: &str) -> Do {
    Do::Pick(c.to_owned())
}

fn pair(a: &str, b: &str) -> [String; 2] {
    [a.to_owned(), b.to_owned()]
}

// The held change is left out with those built on it, the rest picked in the chain's order; a merge that brings a held change
// leaves with it.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.built_on_leaves_too.
#[test]
fn the_held_change_and_those_built_on_it_leave_and_the_rest_is_picked_in_order() {
    let mut d = desc(&["a", "b", "m", "c", "d"], &["b"]);
    d.chain[2].held = true;
    let (calls, made) = walk(&d, &[("c", Stopped::Change)], (None, true));
    assert_eq!(calls, [pick("a"), pick("c"), pick("d")]);
    let made = made.unwrap();
    assert_eq!(made.out.built_on, ["m", "c"]);
    assert_eq!(made.picked, [pair("a", "a'"), pair("d", "d'")]);
    assert!(!made.out.dropped);
}

// A copy that an earlier hold-out picked is held, and named built on, as the change it was picked from.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.built_on_leaves_too.
#[test]
fn a_copy_is_held_and_built_on_as_its_change() {
    let mut d = desc(&["a2", "b2"], &["a"]);
    d.chain[0].from = "a".to_owned();
    d.chain[0].held = true;
    d.chain[1].from = "b".to_owned();
    let (calls, made) = walk(&d, &[("b2", Stopped::Change)], (None, true));
    assert_eq!(calls, [pick("b2")]);
    assert_eq!(made.unwrap().out.built_on, ["b"]);
}

// A fix-up whose pick stops is taken by its hunks, dropped where none can be taken, and never read as built on.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.built_on_leaves_too.
#[test]
fn a_stopped_fix_up_is_taken_by_hunks_or_dropped() {
    let d = desc(&["a", "f"], &["a"]);
    let hunks = Do::Hunks("f".to_owned());
    for (of, picked) in [(Some("f'"), vec![pair("f", "f'")]), (None, Vec::new())] {
        let (calls, made) = walk(&d, &[("f", Stopped::Fix)], (of, true));
        assert_eq!(calls, [pick("f"), hunks.clone()]);
        let made = made.unwrap();
        assert_eq!((made.out.dropped, &made.picked), (of.is_none(), &picked));
        assert!(made.out.built_on.is_empty());
    }
}

// A fix-up that touches what a held change made is not picked, since a clean pick would lay those paths. It goes straight to its
// hunks, and the commits after it are picked as ever.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.built_on_leaves_too.
#[test]
fn a_bare_fix_up_is_taken_by_hunks_without_a_pick() {
    let mut d = desc(&["a", "f", "z"], &["a"]);
    d.chain[1].bare = true;
    let (calls, made) = walk(&d, &[], (Some("f'"), true));
    assert_eq!(calls, [Do::Hunks("f".to_owned()), pick("z")]);
    assert_eq!(made.unwrap().picked, [pair("f", "f'"), pair("z", "z'")]);
}

// A stopped revert is passed by where its change left, held or built on a held one. Else it is made again, and where it cannot be,
// the hold-out ends on its change with nothing more picked.
#[test]
fn a_stopped_revert_is_passed_by_made_again_or_the_hold_out_s_error() {
    let revert = |of: &str| Stopped::Revert(of.to_owned());
    let d = desc(&["h", "b", "r", "z"], &["h"]);
    for gone in ["h", "b"] {
        let stops = [("b", Stopped::Change), ("r", revert(gone))];
        let (calls, made) = walk(&d, &stops, (None, false));
        assert_eq!(calls, [pick("b"), pick("r"), pick("z")]);
        assert_eq!(made.unwrap().out.built_on, ["b"]);
    }
    let again = Do::Revert("e".to_owned());
    let (calls, made) = walk(&d, &[("r", revert("e"))], (None, true));
    assert_eq!(calls, [pick("b"), pick("r"), again.clone(), pick("z")]);
    assert_eq!(made.unwrap().picked, [pair("b", "b'"), pair("z", "z'")]);
    let (calls, made) = walk(&d, &[("r", revert("e"))], (None, false));
    assert_eq!(calls, [pick("b"), pick("r"), again]);
    assert_eq!(made, Err("e".to_owned()));
}
