// The bundle on the real git, whose own patch-ids say which commits carry one change.

use karo_gate_core::ci::fixtures::repo;

#[test]
fn the_real_git_finds_a_carried_change_by_its_patch_id() {
    super::carried_onto_a_new_base(repo("lane-review-patch-id-real").path());
}
