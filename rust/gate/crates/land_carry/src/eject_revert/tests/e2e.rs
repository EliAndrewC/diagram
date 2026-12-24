// The ejection where a hook of the clone's acts, on the real git: the repository in memory runs no hook.

use l7r_gate_core::ci::fixtures::git;
use l7r_gate_land_base::testkit::{hook, repo};

use super::super::eject;
use super::{World, NOW};

#[test]
fn a_revert_whose_end_does_not_verify_moves_nothing() {
    // a hook leaves a path staged once the revert is committed, so the end does not verify
    let w = World::of(repo("eject-not-verified"), &[]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    let act = "echo staged > rust/staged.rs && git add rust/staged.rs";
    hook(&w.root, "post-commit", "standing", act);
    std::fs::write(w.common().join("standing"), "").unwrap();
    let tip = w.staging();
    let why = eject(&w.tree, NOW, &w.ejection(&c)).unwrap_err();
    let opens = format!(
        "NOT VERIFIED - the revert of {} on {}: ",
        &c[..10],
        &tip[..10]
    );
    let said = why.starts_with(&opens) && why.contains("staged path(s)");
    assert!(said, "{why}");
    assert_eq!(
        (w.staging(), git(&w.tree, &["rev-parse", "HEAD"])),
        (tip.clone(), tip)
    );
}
