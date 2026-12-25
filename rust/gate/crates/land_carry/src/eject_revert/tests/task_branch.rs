// A hand-in kept on its handout's task branch is read as one kept under a done ref. Carried back, its branch moves where its done ref
// would. Ejected with the failing change, its branch stands.

use l7r_gate_core::ci::fixtures::git;

use super::super::{eject, Back};
use super::{parent, reverted, World, NOW};

// The branch of a two-task handout that keeps the later hand-in, in the form of `task_refs`.
const BRANCH: &str = "refs/heads/task/451-T3+T5";

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.later_work_carried_back.
#[test]
fn a_hand_in_carried_back_moves_its_task_branch() {
    let w = World::new(
        "eject-branch",
        &[("docs/notes.md", "The quick brown fox jumps.\n")],
    );
    let c = w.on_staging(
        "451 T2: c",
        &[("docs/notes.md", "The slow brown fox jumps.\n")],
    );
    let l = w.on_staging(
        "451 T3: l",
        &[("docs/notes.md", "The slow brown fox leaps.\n")],
    );
    git(&w.root, &["update-ref", BRANCH, &l]);
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    let new = &w.staging();
    let back = Back::Carried {
        old: l,
        new: new.clone(),
    };
    assert_eq!(got, Ok(reverted(&parent(&w, new), "r1", vec![back])));
    assert_eq!(git(&w.root, &["rev-parse", BRANCH]), *new);
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.later_work_carried_back.
#[test]
fn a_hand_in_ejected_with_keeps_its_task_branch() {
    let w = World::new("eject-branch-stops", &[("rust/c.rs", "fn c() {}\n")]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() { 1 }\n")]);
    let l = w.on_staging("451 T3: l", &[("rust/c.rs", "fn c() { 2 }\n")]);
    git(&w.root, &["update-ref", BRANCH, &l]);
    eject(&w.tree, NOW, &w.ejection(&c)).unwrap();
    assert_eq!(w.log()[2]["change"], l.as_str());
    assert_eq!(git(&w.root, &["rev-parse", BRANCH]), l);
}
