//! `ALSO=`'s message and its reading back (468 T161).

use super::{into_msg, of, BUILT};

#[test]
fn each_task_is_one_built_here_line_after_the_subject_and_before_the_body() {
    let got = into_msg("470 T122: the fix\n\nDecisions: none\n", "T115,T116 T115").unwrap();
    let want = format!("470 T122: the fix\n\nBuilt here: T115 - {BUILT}\nBuilt here: T116 - {BUILT}\n\nDecisions: none");
    assert_eq!(got, want);
    assert_eq!(
        into_msg("470 T122: the fix", "T115").unwrap(),
        format!("470 T122: the fix\n\nBuilt here: T115 - {BUILT}")
    );
}

#[test]
fn a_task_the_message_names_already_and_no_also_leave_it_as_it_is() {
    let msg = "470 T122: the fix\n\nBuilt here: T115 - its launch flag\n";
    assert_eq!(into_msg(msg, "T115").unwrap(), msg);
    assert_eq!(into_msg(msg, " ").unwrap(), msg);
}

#[test]
fn a_word_that_is_no_task_id_is_refused() {
    for word in ["115", "T", "T11ab", "T11A", "470"] {
        let why = into_msg("s", word).unwrap_err();
        let said = why.contains(&format!("ALSO names {word:?}, no task id"));
        assert!(said, "{why}");
    }
}

#[test]
fn the_body_s_built_here_tasks_less_the_held_ones_each_once() {
    let body = "Built here: T115 - a\nBuilt here: T122 - b\nBuilt here: T115 - c\nBuilt here: T7 and T8 - d";
    assert_eq!(of(body, &["T122".to_owned()]), ["T115", "T7", "T8"]);
}

/// 477 T161: a late note's box `T<n><letter>` (481 T07a) is a task ALSO may name, read back as one.
#[test]
fn a_late_note_s_lettered_box_is_a_task_also_names() {
    let got = into_msg("481 T07: the fix", "T07a").unwrap();
    assert_eq!(
        got,
        format!("481 T07: the fix\n\nBuilt here: T07a - {BUILT}")
    );
    assert_eq!(of(&got, &[]), ["T07a"]);
}
