// 461 T247's reading of a hand-in's `Completes:` and `Leaves open:` lines, on 22a0b96ac6's message.

use super::{ids, ticked};

fn tasks(t: &[&str]) -> Vec<String> {
    t.iter().map(|s| (*s).to_owned()).collect()
}

// 461 T247 on 22a0b96ac6's message: T202 on both lines, T198 left open - neither ticked; a fix's message ticks every task.
#[test]
fn a_hand_in_ticks_what_its_message_completes_and_leaves_none_open() {
    let both = tasks(&["T198", "T202"]);
    let said = "461 T198,T202: no window\n\nCompletes: neither task's rerun; T202's r34 trace is done (T114 fixed it).\nLeaves open: T198 and T202's reruns - filed as 461 T242.\n\nDecisions:\n- one";
    assert!(ticked("461", &both, said).is_empty());
    assert_eq!(
        ticked("461", &both, "461 T198,T202: fixed\n\nDecisions: none"),
        both
    );
    let one = "s\n\nCompletes: 461:T198\nLeaves open: T202 -> T242";
    assert_eq!(
        ticked("461", &tasks(&["461:T198", "T202"]), one),
        tasks(&["461:T198"])
    );
    assert_eq!(
        ticked("461", &both, "s\n\nCompletes: T202"),
        tasks(&["T202"])
    );
}

// GUARD_EDIT_OK: feature 477 T161 - a late note's lettered box (T2a) is an id now
// The ids of a line: `T` and digits, a late note's one letter after them allowed (477 T161), a feature's prefix dropped; `To`,
// `T2ab` and a bare `T` are no id.
#[test]
fn the_ids_of_a_line_are_its_task_words() {
    assert_eq!(
        ids(" T148 (ARISEN) -> 461:T206, To T2a T2ab T"),
        tasks(&["T148", "T206", "T2a"])
    );
}

// GUARD_EDIT_OK: feature 477 T271 (review f424 of lane-363) - each side's id with its own feature
// 477 T261: a `Leaves open:` line's tasks before its `->` and the rest filed after it; prose with no `->`, or a side with no id,
// names no rest. Each id keeps its own feature (477 T271): `461:T206` is 461's, a bare id the hand-in's (`477`).
#[test]
fn a_leaves_open_line_names_its_task_and_the_rest_filed_by_its_arrow() {
    let said = "s\n\nCompletes: T250\nLeaves open: T250 -> T254\n  Leaves open: T148 (ARISEN) -> 461:T206\nLeaves open: T198's rerun - filed as 461 T242.\nLeaves open: nothing -> T9\nLeaves open: T7 -> later";
    let at = |f: &str, t: &str| vec![(f.to_owned(), t.to_owned())];
    assert_eq!(
        super::rests(said, "477"),
        [
            (at("477", "T250"), at("477", "T254")),
            (at("477", "T148"), at("461", "T206"))
        ]
    );
}

// 477 T275: a spanning hand-in (462 T5,464:T5) reads a bare id as its own feature's, a prefixed one as the prefix's: `Completes: T5`
// ticks 462 T5 alone, and `Leaves open: T5` keeps 462 T5 open, not 464:T5.
#[test]
fn a_spanning_hand_in_s_bare_id_is_its_own_feature_s() {
    let span = tasks(&["T5", "464:T5"]);
    assert_eq!(ticked("462", &span, "s\n\nCompletes: T5"), tasks(&["T5"]));
    assert_eq!(
        ticked(
            "462",
            &span,
            "s\n\nCompletes: T5, 464:T5\nLeaves open: T5 -> T9"
        ),
        tasks(&["464:T5"])
    );
    assert_eq!(
        ticked("462", &span, "s\n\nCompletes: 464:T5"),
        tasks(&["464:T5"])
    );
}

// 499 T49: `make task-add` files a capped feature's rest in its successor and prints `499 T46`; 497 T51's `Leaves open: T51 -> 499
// T46` read that id as 497's own. A feature number standing alone before an id (three digits or more, a space between) is its
// feature; a short number, a prefixed id or a later word of the same chunk is not.
#[test]
fn an_id_after_its_feature_number_is_that_feature_s() {
    let at = |f: &str, t: &str| (f.to_owned(), t.to_owned());
    assert_eq!(
        super::owned(
            "T51 -> 499 T46, T47 (case 3) T9 12 T8 499 461:T2 499 T3a/T4",
            "497"
        ),
        [
            at("497", "T51"),
            at("499", "T46"),
            at("497", "T47"),
            at("497", "T9"),
            at("497", "T8"),
            at("461", "T2"),
            at("499", "T3a"),
            at("497", "T4")
        ]
    );
    assert_eq!(
        super::rests("s\n\nLeaves open: T51 -> 499 T46", "497"),
        [(vec![at("497", "T51")], vec![at("499", "T46")])]
    );
}
