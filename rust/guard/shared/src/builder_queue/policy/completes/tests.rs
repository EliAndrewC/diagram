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

/// The ids of a line: `T` and digits, a feature's prefix dropped; `To`, `T2a` and a bare `T` are no id.
#[test]
fn the_ids_of_a_line_are_its_task_words() {
    assert_eq!(
        ids(" T148 (ARISEN) -> 461:T206, To T2a T"),
        tasks(&["T148", "T206"])
    );
}
