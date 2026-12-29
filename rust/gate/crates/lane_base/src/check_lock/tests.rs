// The correctness tier's runner's lock, stop request and command line.

use crate::locks::tests::locked;

use super::*;

#[test]
fn the_tier_s_files_stand_in_the_lane_s_directory_and_its_holder_is_the_live_pid() {
    let dir = karo_gate_core::ci::fixtures::scratch("lane-check-lock");
    let common = dir.path();
    assert!(lock_path(common).ends_with("karo-lane/check.lock"));
    assert!(stop_path(common).ends_with("karo-lane/check-stop-request"));
    assert_eq!(holder(common), None);
    let held = locked(&lock_path(common));
    assert_eq!(holder(common), Some(std::process::id()));
    drop(held);
    assert_eq!(
        argv(Path::new("/b/karo-gate"), Path::new("/c/.git")),
        [
            "/b/karo-gate",
            "lane",
            "--work",
            "--tier",
            "check",
            "/c/.git"
        ]
    );
}
