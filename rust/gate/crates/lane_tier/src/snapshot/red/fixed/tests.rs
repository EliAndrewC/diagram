// What names a red: a whole word of a subject, and the repair entries a hand-in may answer.

use serde_json::json;

use super::{answers, says, Answered};

// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_subject_names_an_id_or_a_unit_as_a_whole_word() {
    let t74 = "497 T74: check-3370's three reds mended";
    assert!(says(t74, "check-3370"));
    assert!(!says(t74, "check-337"));
    assert!(!says("recheck-3370", "check-3370"));
    assert!(says(
        "recheck-3370 and check-3370, both mended",
        "check-3370"
    ));
    assert!(says(
        "main r9: hooks karo-gate.sh green",
        "hooks karo-gate.sh"
    ));
    assert!(!says("main r9: rust/gate tests", "rust/gate test"));
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_repair_answers_the_red_it_was_filed_for_and_one_it_mends_on_top_but_no_other_change_s() {
    let entry = |id: &str, kind: &str, batch: &str, unit: &str| json!({"repair": id, "kind": kind, "batch": batch, "units": [unit]});
    let entries = [
        entry("r1", "integrate", "check-9", "hooks other.sh"),
        entry("r2", "integrate", "check-8", "hooks karo-gate.sh"),
        entry("r3", "fix", "check-8", "hooks karo-gate.sh"),
        entry("r4", "integrate", "check-8", "hooks other.sh"),
    ];
    let units = ["hooks karo-gate.sh".to_owned()];
    let answered =
        ["r1", "r2", "r3", "r4", "r5"].map(|r| answers(&entries, r, Some("check-9"), &units));
    // a part of the snapshot's red is mended by no repair of the snapshot's other part
    let part = ["r1", "r2", "r3", "r4", "r5"].map(|r| answers(&entries, r, None, &units));
    let on_top = || Some(Answered::Units(units.to_vec()));
    assert_eq!(part, [None, on_top(), None, None, None]);
    // one filed for the snapshot answers its whole red, one it mends on top the units it names
    assert_eq!(answered, [Some(Answered::All), on_top(), None, None, None]);
}
