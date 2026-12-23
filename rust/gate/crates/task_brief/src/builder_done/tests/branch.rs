// A hand-in kept on a task branch: at `hand-in-ref` `branch` one branch named by the hold's tasks takes the commit in place of their
// done refs. What the handout does with that branch is tested in the `task_tree` crate (`builder_tree/tests/branch.rs`), and the two
// together on real git in `e2e.rs`.

use std::path::Path;

use super::{world, SHA, T01, T02};

// The clone's knob `hand-in-ref` set to `branch`, as `make tiers SET=` sets it; unset, it is `done-ref`.
pub fn at_branch(root: &Path) {
    let by = l7r_lane::tiers::By {
        why: "463 T158's test",
        who: "test",
        utc: "2026-12-05T04:00:00Z",
    };
    l7r_lane::tiers::set(root, l7r_lane::tiers::HAND_IN_REF, "branch", by).unwrap();
}

#[test]
fn at_branch_a_bundle_s_commit_is_kept_on_its_one_branch_and_at_done_ref_under_each_task_s_ref() {
    let kept = |branch: bool| {
        let w = world("done-at", "T01,T02");
        if branch {
            at_branch(&w.coord);
        }
        let f = w.found("T01,T02", "9001 T01: kept").ok().unwrap();
        assert_eq!(f.kept(SHA, None).code, 0);
        let mut acts = w.acts();
        assert_eq!(acts.pop().unwrap(), "release 9001 T01,T02");
        acts
    };
    let at = |refname: &str| format!("update-ref {refname} {SHA}");
    assert_eq!(kept(true), [at("refs/heads/task/9001-T01+T02")]);
    assert_eq!(kept(false), [at(T01), at(T02)]);
}
