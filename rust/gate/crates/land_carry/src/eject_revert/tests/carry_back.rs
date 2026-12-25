// A later hand-in reverted with the failing change and carried back: a lost swap is carried again on the new tip, and given up where it
// is lost every time; a carry that is refused is said and the tree put back; and an apply whose end did not verify is read as a
// conflict.

use std::rc::Rc;

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::{eject, Back};
use super::{parent, reverted, seam, unseam, World, NOW, STAGING};

// The world of a later hand-in that is reverted with the failing change and carried back clean, with the change and the hand-in.
fn carried_world(tag: &str) -> (Rc<World>, String, String) {
    let w = World::new(tag, &[("docs/notes.md", "The quick brown fox jumps.\n")]);
    let c = w.on_staging(
        "451 T2: c",
        &[("docs/notes.md", "The slow brown fox jumps.\n")],
    );
    let l = w.on_staging(
        "451 T3: l",
        &[("docs/notes.md", "The slow brown fox leaps.\n")],
    );
    (Rc::new(w), c, l)
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.later_work_carried_back.
#[test]
fn a_carry_back_whose_swap_is_lost_is_carried_again_on_the_tip_that_stands() {
    let (w, c, l) = carried_world("eject-carry-lost");
    let world = Rc::clone(&w);
    seam(move |n| {
        if n == 2 {
            world.race();
        }
    });
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    unseam();
    let new = w.staging();
    // the carried commit stands on the tip that the other writer left, which stands on the revert
    let raced = parent(&w, &new);
    let revert = parent(&w, &raced);
    let back = Back::Carried { old: l, new };
    assert_eq!(got, Ok(reverted(&revert, "r1", vec![back])));
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s", &raced]),
        "another hand-in"
    );
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.later_work_carried_back.
#[test]
fn a_carry_back_whose_swap_is_lost_every_time_is_given_up() {
    let (w, c, l) = carried_world("eject-carry-lost-all");
    let world = Rc::clone(&w);
    seam(move |n| {
        if n > 1 {
            world.race();
        }
    });
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    unseam();
    let said = format!(
        "the swap of {STAGING} was lost 3 times running while {} was carried back",
        &l[..10]
    );
    assert_eq!(got, Err(said));
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.later_work_carried_back.
#[test]
fn a_carry_back_the_carry_refuses_is_said_and_the_tree_put_back() {
    // A file that the change added and the hand-in changed stands untracked once the revert removed it, so the pick that would carry
    // the hand-in back does not start. The hand-in changes only the change's own files, or it would not be reverted with it.
    let w = Rc::new(World::new(
        "eject-carry-refused",
        &[("docs/notes.md", "The quick brown fox jumps.\n")],
    ));
    let c = w.on_staging(
        "451 T2: c",
        &[
            ("docs/notes.md", "The slow brown fox jumps.\n"),
            ("docs/l.md", "c\n"),
        ],
    );
    let l = w.on_staging(
        "451 T3: l",
        &[
            ("docs/notes.md", "The slow brown fox leaps.\n"),
            ("docs/l.md", "l\n"),
        ],
    );
    let tree = w.tree.clone();
    seam(move |n| {
        if n == 1 {
            put(&tree, "docs/l.md", "mine\n");
        }
    });
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    unseam();
    let why = got.unwrap_err();
    let opens = format!(
        "the carry back of {} was refused: git cherry-pick -n said: ",
        &l[..10]
    );
    assert!(why.starts_with(&opens), "{why}");
    assert_eq!(git(&w.tree, &["rev-parse", "HEAD"]), w.staging());
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.later_work_carried_back.
#[test]
fn an_apply_whose_end_did_not_verify_stops_its_carry_back_as_a_conflict_does() {
    // no `-n` pick in a scratch repository reaches an end that does not verify, so its answer is handed in
    use super::super::super::carry::apply::Applied;
    let fails = vec!["docs/l.md is not in the working tree".to_owned()];
    let applied = Applied::NotVerified {
        fails: fails.clone(),
        resolved: Vec::new(),
    };
    assert_eq!(super::super::stopped(applied), Ok(Some(fails)));
}
