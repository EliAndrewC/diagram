//! A hand-in kept on its handout's task branch reads as one kept under a done ref (463 T154, step 9's unit B2g): carried back, its
//! branch moves where its done ref would; ejected with, its branch's tasks name the repair.

use l7r_gate_core::ci::fixtures::git;

use super::super::{eject, Back};
use super::{parent, reverted, units, World, NOW};

/// The two-task branch the later hand-in is kept on (`builder_queue::task_refs`' form).
const BRANCH: &str = "refs/heads/task/451-T3+T5";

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

#[test]
fn a_hand_in_ejected_with_names_its_task_branch_s_tasks() {
    let w = World::new("eject-branch-stops", &[("rust/c.rs", "fn c() {}\n")]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() { 1 }\n")]);
    let l = w.on_staging("451 T3: l", &[("rust/c.rs", "fn c() { 2 }\n")]);
    git(&w.root, &["update-ref", BRANCH, &l]);
    eject(&w.tree, NOW, &w.ejection(&c)).unwrap();
    assert!(!units(&w, 1).is_empty());
    let entry = &w.repairs()[1];
    assert_eq!(entry["tasks"], serde_json::json!(["T3", "T5"]));
    assert_eq!(git(&w.root, &["rev-parse", BRANCH]), l);
}
