// `ALSO=`'s message and its reading back (468 T161).

use super::{into_msg, of, BUILT};
use crate::builder_done::{found, tests::held};
use crate::builder_tree::tests::words;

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

// 477 T161: a late note's box `T<n><letter>` (481 T07a) is a task ALSO may name, read back as one.
#[test]
fn a_late_note_s_lettered_box_is_a_task_also_names() {
    let got = into_msg("481 T07: the fix", "T07a").unwrap();
    assert_eq!(
        got,
        format!("481 T07: the fix\n\nBuilt here: T07a - {BUILT}")
    );
    assert_eq!(of(&got, &[]), ["T07a"]);
}

// Review f373 of lane-300: another feature's task, `481:T22` - a fix-up's `done` line spans features (lane-283's r342 named
// `481:T05` beside 477's) - is a task ALSO may name, written and read back so; a bare feature or a word after the id is none.
#[test]
fn another_feature_s_task_is_one_also_names_written_with_its_feature() {
    let got = into_msg("fix-up of lane-283", "481:T22 T7").unwrap();
    assert_eq!(
        got,
        format!("fix-up of lane-283\n\nBuilt here: 481:T22 - {BUILT}\nBuilt here: T7 - {BUILT}")
    );
    assert_eq!(of(&got, &["T7".to_owned()]), ["481:T22"]);
    assert_eq!(into_msg(&got, "481:T22").unwrap(), got);
    for word in ["481:", "x:T22", "481:T22ab", "481:T22's"] {
        assert!(into_msg("s", word).is_err(), "{word}");
    }
}

// 494 T79: a task a plan section names as built inside its host is named as `ALSO=` names one, above the Decisions list; one the message
// or the hold names already, or named twice, adds no line.
#[test]
fn a_task_a_section_names_is_added_once_and_one_named_already_is_left() {
    let (_dir, _root, _e, b1) = held("also-builds", "T01");
    let msg = "9001 T01: x\n\nBuilt here: T02 - a\n\nDecisions: none";
    let mut f = found(&words(&["T01", "9001"]), &b1, msg, "").unwrap();
    let named = |t: &str| (t.to_owned(), "T01".to_owned());
    let before = f.message();
    f.builds(&[named("T01"), named("T02")]);
    assert_eq!(f.message(), before);
    assert_eq!(f.also, ["T02"]);
    f.builds(&[named("T03"), named("481:T22"), named("T03")]);
    assert_eq!(f.also, ["T02", "T03", "481:T22"]);
    assert_eq!(f.body, "Built here: T03 - as T01's plan section says\nBuilt here: 481:T22 - as T01's plan section says\n\nBuilt here: T02 - a\n\nDecisions: none");
}
