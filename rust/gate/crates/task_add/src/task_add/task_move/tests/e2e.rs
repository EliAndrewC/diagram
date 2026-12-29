// A claim through a real script at the gate's path.

use karo_os::tempdir::TempDir;

use super::super::claim_in;
use super::put;

// A further successor is claimed through the tree's `karo-gate.sh claim` and the directory it made found; a claim that made none is
// said.
#[test]
fn a_further_successor_is_claimed_through_the_gate() {
    let dir = TempDir::new("task-move-claim");
    let root = dir.join("repo");
    let gate = root.join("scripts/gates/karo-gate.sh");
    put(&gate, "#!/bin/sh\n[ \"$3\" = none ] && { echo nothing >&2; exit 2; }\nmkdir -p \"specs/open/features/9100-$3\"\n");
    std::process::Command::new("chmod")
        .arg("+x")
        .arg(&gate)
        .status()
        .unwrap();
    std::fs::create_dir_all(root.join("specs")).unwrap();
    assert_eq!(
        claim_in(&root, "z-3").unwrap(),
        root.join("specs/open/features/9100-z-3")
    );
    assert!(claim_in(&root, "none")
        .unwrap_err()
        .contains("made no directory: nothing"));
    assert!(claim_in(&dir.join("nowhere"), "z").is_err());
    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    karo_os::testkit::tools_elsewhere(&root, &dir.join("kept"));
    assert!(claim_in(&root, "z-4").is_ok(), "the running build's");
}
