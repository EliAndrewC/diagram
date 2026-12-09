//! 461 T247's reading of a hand-in's `Completes:` and `Leaves open:` lines, on 22a0b96ac6's message.

use super::{ids, ticked};

fn tasks(t: &[&str]) -> Vec<String> {
    t.iter().map(|s| (*s).to_owned()).collect()
}

/// 461 T247 on 22a0b96ac6's message: T202 on both lines, T198 left open - neither ticked; a fix's message ticks every task.
#[test]
fn a_hand_in_ticks_what_its_message_completes_and_leaves_none_open() {
    let both = tasks(&["T198", "T202"]);
    let said = "461 T198,T202: no window\n\nCompletes: neither task's rerun; T202's r34 trace is done (T114 fixed it).\nLeaves open: T198 and T202's reruns - filed as 461 T242.\n\nDecisions:\n- one";
    assert!(ticked(&both, said).is_empty());
    assert_eq!(
        ticked(&both, "461 T198,T202: fixed\n\nDecisions: none"),
        both
    );
    let one = "s\n\nCompletes: 461:T198\nLeaves open: T202 -> T242";
    assert_eq!(
        ticked(&tasks(&["461:T198", "T202"]), one),
        tasks(&["461:T198"])
    );
    assert_eq!(ticked(&both, "s\n\nCompletes: T202"), tasks(&["T202"]));
}

// GUARD_EDIT_OK: feature 477 T161 - a late note's lettered box (T2a) is an id now
/// The ids of a line: `T` and digits, a late note's one letter after them allowed (477 T161), a feature's prefix dropped; `To`,
/// `T2ab` and a bare `T` are no id.
#[test]
fn the_ids_of_a_line_are_its_task_words() {
    assert_eq!(
        ids(" T148 (ARISEN) -> 461:T206, To T2a T2ab T"),
        tasks(&["T148", "T206", "T2a"])
    );
}

// GUARD_EDIT_OK: feature 477 T271 (review f424 of lane-363) - each side's id with its own feature
/// 477 T261: a `Leaves open:` line's tasks before its `->` and the rest filed after it; prose with no `->`, or a side with no id,
/// names no rest. Each id keeps its own feature (477 T271): `461:T206` is 461's, a bare id the hand-in's (`477`).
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
