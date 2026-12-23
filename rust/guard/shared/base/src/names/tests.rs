// The names every piece shares: the lane's directory, and a handout's branch by its tasks' own features.

use std::path::Path;

use super::{branch_of, lane_dir};

#[test]
fn the_lane_s_directory_is_in_the_common_one() {
    assert_eq!(
        lane_dir(Path::new("/c/.git")),
        Path::new("/c/.git/l7r-lane")
    );
}

#[test]
fn a_branch_names_each_task_by_its_own_feature_and_no_task_by_the_feature_alone() {
    assert_eq!(branch_of("461", &[]), "task/461-");
    assert_eq!(branch_of("461", &["T1", "T2"]), "task/461-T1+T2");
    assert_eq!(branch_of("461", &["T1", "464:T2"]), "task/461-T1+464-T2");
}

// GUARD_EDIT_OK: feature 501 T45 - the test of the gate's programs known by name
// Catches an area's program read as no gate process, and the launcher or a test harness read as one.
#[test]
fn the_gate_s_programs_are_known_by_name_and_nothing_else_is() {
    for gate in [
        "l7r-gate",
        "/x/tool/l7r-gate",
        "/x/tool/l7r-gate-rest",
        "l7r-gate-measur",
    ] {
        assert!(super::is_gate(gate), "{gate}");
    }
    for other in [
        "",
        "/x/l7r-gate.sh",
        "l7r-gate-",
        "l7r-gate-lane.d",
        "l7r-gates",
        "l7r-rust",
        "/l7r-gate/x",
    ] {
        assert!(!super::is_gate(other), "{other}");
    }
}
