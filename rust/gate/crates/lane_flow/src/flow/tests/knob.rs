// A KNOB SET, FILED BY ITS OWN COMMAND, THEN `staging` CHECKED OUT BY HAND in the coordinator's tree. The knob stands: committed there
// alone and left on no branch, it was dropped by that checkout, and nothing said so (527 T31).

use karo_gate_core::ci::fixtures::git;

use super::{World, STAGING};

// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn a_knob_set_in_the_coordinator_s_tree_outlives_the_next_checkout_of_staging() {
    let w = World::new("flow-filing-knob");
    let c = &w.coordinator;
    git(c, &["add", "-A"]);
    git(c, &["commit", "-q", "--allow-empty", "-m", "what stood"]);
    let stood = git(c, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &stood]);
    let now = "2026-12-25T01:41:24Z";
    let set = crate::tiers::set(&w.common, c, "research-trees=1", "a loop", now);
    assert_eq!(set.code, 0, "{}", set.stderr);
    // the step's own door a stand-in, then the same filing run for real
    let gate = w.root.parent().unwrap().join("gate.sh");
    karo_gate_core::write_executable(&gate, "#!/bin/sh\nexit 0\n");
    let msg = "chore: tiers research-trees=1 - a loop";
    let said = crate::review::setting::filed(c, msg, true, &gate);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let said = karo_gate_land_filing::file_staged::file_committed(c, None);
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    git(c, &["checkout", "-q", "--detach", STAGING]);
    assert_eq!(karo_lane::tiers::research_trees(&w.common), 1);
}
