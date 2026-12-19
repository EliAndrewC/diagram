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
