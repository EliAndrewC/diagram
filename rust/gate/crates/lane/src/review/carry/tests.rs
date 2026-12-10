//! The carry's own pieces, tested beside it (477 T343: `review/tests.rs` at the 1,000-line bar).

/// 477 T343 (its plan review): a carried finding is filed with a kind tag - a local fix in the domain of the change it names, else
/// the tooling's - so it counts under a kind once it lands; a title already tagged is kept as it is.
#[test]
fn a_carried_finding_is_filed_tagged_a_local_fix_in_the_domain_of_its_change() {
    let dir = l7r_gate_core::ci::fixtures::scratch("tier-review-kinded");
    let tree = dir.path();
    l7r_gate_core::ci::fixtures::put(
        tree,
        "specs/477-x/tasks.md",
        "- [ ] T5 [kind: speed/map] x\n",
    );
    assert_eq!(
        super::kinded(tree, "[bugfix] a slip (edge, on abc, 477 T5)"),
        "[bugfix] [kind: local/map] a slip (edge, on abc, 477 T5)"
    );
    assert_eq!(
        super::kinded(tree, "a slip (edge, on abc, 477 T6)"),
        "[kind: local/tooling] a slip (edge, on abc, 477 T6)"
    );
    assert_eq!(
        super::kinded(tree, "[kind: docs/map] a slip (477 T5)"),
        "[kind: docs/map] a slip (477 T5)"
    );
}
