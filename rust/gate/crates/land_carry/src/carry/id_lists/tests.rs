// The lists of a task file's header, merged as sets.

use super::laid;

// A task's file with `fields` after its id.
fn task(fields: &str) -> String {
    format!("---\nid: S1\n{fields}watch: x\n---\n\n### S1 (why)\n")
}

fn merged(base: &str, ours: &str, theirs: &str) -> Option<Vec<String>> {
    laid(&[task(base), task(ours), task(theirs)])
}

// Catches a side's added id lost, one it took out put back, and one laid twice: the lines of F532.T26 and F532.T27 that stopped.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn each_side_s_additions_are_kept_and_its_removals_taken_out() {
    let all = |line: &str| Some(vec![task(line); 3]);
    assert_eq!(
        merged(
            "waits-on: T18 T19 T20\n",
            "waits-on: T18, T19, T20, T23, T24\n",
            "waits-on: T19 T20 T24 T65\n"
        ),
        all("waits-on: T19, T20, T23, T24, T65\n")
    );
    // a side that took the line out took out its ids, and one that has none yet adds its own
    assert_eq!(
        merged("waits-on: T1\n", "", "waits-on: T1, T2\n"),
        all("waits-on: T2\n")
    );
    assert_eq!(
        merged("", "touches: a/ b/\n", "touches: a/ c/\n"),
        all("touches: a/ b/ c/\n")
    );
    // no id left: no line
    assert_eq!(
        merged("waits-on: T1 T2\n", "waits-on: T1\n", "waits-on: T2\n"),
        all("")
    );
}

// Catches a list laid at two places, which the text merge would keep both of.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn a_list_stands_at_one_place_on_every_side_and_the_other_fields_as_they_were() {
    assert_eq!(
        merged(
            "type: a\n",
            "type: b\nwaits-on: T1\n",
            "waits-on: T2\ntype: a\n"
        ),
        Some(vec![
            task("type: a\nwaits-on: T1 T2\n"),
            task("type: b\nwaits-on: T1 T2\n"),
            task("type: a\nwaits-on: T1 T2\n"),
        ])
    );
}

// Catches a file rewritten though its lists need no merge, or one whose header no rule can read.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn sides_with_one_list_or_a_header_that_does_not_read_are_left() {
    assert_eq!(
        merged(
            "waits-on: T1\n",
            "type: b\nwaits-on: T1\n",
            "waits-on: T1\n"
        ),
        None
    );
    assert_eq!(
        laid(&[String::new(), task(""), task("waits-on: T1\n")]),
        None
    );
}
