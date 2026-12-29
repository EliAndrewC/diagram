// The shared names: the lane's directory, a handout's branch by its tasks' own features, and the gate's programs known by name.

use std::path::Path;

use super::{branch_of, is_key, key_of, lane_dir, own};

#[test]
fn the_lane_s_directory_is_in_the_common_one() {
    assert_eq!(
        lane_dir(Path::new("/c/.git")),
        Path::new("/c/.git/karo-lane")
    );
}

#[test]
fn a_branch_names_each_task_by_its_own_feature_and_no_task_by_the_feature_alone() {
    assert_eq!(branch_of("461", &[]), "task/461-");
    assert_eq!(branch_of("461", &["T1", "T2"]), "task/461-T1+T2");
    assert_eq!(branch_of("461", &["T1", "464:T2"]), "task/461-T1+464-T2");
}

// Would catch: an area's program read as no gate process, and the launcher or a test harness read as one.
#[test]
fn the_gate_s_programs_are_known_by_name_and_nothing_else_is() {
    for gate in [
        "karo-gate",
        "/x/tool/karo-gate",
        "/x/tool/karo-gate-rest",
        "karo-gate-measur",
    ] {
        assert!(super::is_gate(gate), "{gate}");
    }
    for other in [
        "",
        "/x/karo-gate.sh",
        "karo-gate-",
        "karo-gate-lane.d",
        "karo-gates",
        "karo-rust",
        "/karo-gate/x",
    ] {
        assert!(!super::is_gate(other), "{other}");
    }
}

// A standalone task's id names its home whatever feature is given with it, and a feature named with it by a colon stands.
#[test]
fn a_standalone_task_is_its_home_s_whatever_feature_is_given() {
    assert_eq!(own("498", "S2"), ("standalone", "S2"));
    assert_eq!(own("498", "T2"), ("498", "T2"));
    assert_eq!(own("498", "490:T2"), ("490", "T2"));
    assert_eq!(key_of("498-x"), "498");
    assert_eq!(key_of("standalone-tasks"), "standalone");
    assert_eq!(key_of("other-tasks"), "");
    assert!(is_key("498") && is_key("standalone"));
    assert!(!is_key("") && !is_key("498-x") && !is_key("main"));
}
