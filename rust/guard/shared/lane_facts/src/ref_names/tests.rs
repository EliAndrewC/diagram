// The names a done ref and a task branch stand for.

use super::{names, TASK_BRANCHES};
use karo_text::names::{branch_of, DONE_REFS};

// The names a branch reads back as, from the name `branch_of` gives it.
fn back(feature: &str, tasks: &[&str]) -> Vec<String> {
    names(&format!("refs/heads/{}", branch_of(feature, tasks)))
}

// `branch_of` and its inverse round-trip one task, several, another feature's, and a set led by another feature's.
#[test]
fn branch_of_and_names_round_trip() {
    assert_eq!(branch_of("463", &["T148"]), "task/463-T148");
    assert_eq!(back("463", &["T148"]), ["463-T148"]);
    assert_eq!(branch_of("463", &["T148", "T149"]), "task/463-T148+T149");
    assert_eq!(back("463", &["T148", "T149"]), ["463-T148", "463-T149"]);
    assert_eq!(
        branch_of("462", &["T621", "464:T82", "T622"]),
        "task/462-T621+464-T82+T622"
    );
    assert_eq!(
        back("462", &["T621", "464:T82", "T622"]),
        ["462-T621", "464-T82", "462-T622"]
    );
    // another feature's task first: the bare tasks after it stay the hand-in's feature's, named whole
    assert_eq!(
        branch_of("462", &["464:T82", "T621"]),
        "task/464-T82+462-T621"
    );
    assert_eq!(back("462", &["464:T82", "T621"]), ["464-T82", "462-T621"]);
    assert_eq!(back("main", &["r164"]), ["main-r164"]);
    // no task: a name that stands for none
    assert_eq!(branch_of("463", &[]), "task/463-");
    assert!(back("463", &[]).is_empty());
}

// A done ref stands for its one name; a ref under neither prefix, and a malformed branch, for none.
#[test]
fn names_of_a_done_ref_and_of_no_hand_in_ref() {
    assert_eq!(names(&format!("{DONE_REFS}451-T5")), ["451-T5"]);
    assert!(names("refs/heads/main").is_empty());
    assert!(names(&format!("{TASK_BRANCHES}T5")).is_empty());
    assert!(names(&format!("{TASK_BRANCHES}-T5")).is_empty());
    assert!(names(&format!("{TASK_BRANCHES}451-")).is_empty());
    assert!(names(TASK_BRANCHES).is_empty());
    assert_eq!(
        names(&format!("{TASK_BRANCHES}451-T5++T6")),
        ["451-T5", "451-T6"]
    );
}
