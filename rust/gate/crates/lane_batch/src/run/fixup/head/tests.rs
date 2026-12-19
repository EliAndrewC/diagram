// The head start's actor where there is no repository to act on (491 T07, plan D4): nothing made, nothing taken, no line written.
// Its decisions are `step/tests.rs`'s; the commit, its ref and the side tree are the kept end-to-end test's
// (`run::tests::stream::e2e`).

use l7r_base::tempdir::TempDir;
use serde_json::json;

use super::super::tests::{entry, lane, of as lines, strings};
use super::*;
use crate::log::BatchState;

#[test]
fn no_red_crate_or_no_side_tree_makes_no_head_start() {
    let t = TempDir::new("lane-head-none");
    let l = lane(t.path());
    let none = Ok(Head::Words(String::new()));
    let on = |lint: &Lint| {
        let at = t.path().join("land");
        (
            start(&l, ("lane-9", "r1"), (&at, &Lint::default()), "/a/x", true),
            beside(&l, ("lane-9", "r1"), (&at, lint), "/a/x", true),
        )
    };
    let red = Lint {
        crates: strings(&["lib"]),
        ..Lint::default()
    };
    assert_eq!(on(&Lint::default()), (none.clone(), none.clone()));
    assert_eq!(on(&red), (none.clone(), none));
    assert!(log::read(t.path()).is_empty());
}

// Batch lane-9 awaiting its fix-up, as its log under `common` has it.
fn batch() -> log::Batch {
    log::Batch {
        id: "lane-9".to_owned(),
        changes: Vec::new(),
        lines: Vec::new(),
        state: BatchState::Fixing,
    }
}

#[test]
fn a_held_head_start_is_the_batch_s_turn_while_its_gate_runs_and_none_where_its_ref_cannot_move() {
    let t = TempDir::new("lane-head-held");
    let l = lane(t.path());
    assert_eq!(held(&l, &batch()), Ok(false));
    let r = entry(t.path(), &["x lint"]);
    let at = "/a/lane-9.beside-1.log";
    let early = json!({"batch": "lane-9", "repair": r, "early": true, "attempt": at});
    l.append(super::super::KIND, &early).unwrap();
    let kept = json!({"batch": "lane-9", "repair": r, "held": true, "units": ["x lint"], "commit": "c1", "base": "b0"});
    l.append(EVENT, &kept).unwrap();
    assert_eq!(held(&l, &batch()), Ok(true));
    let end = json!({"batch": "lane-9", "attempt": at});
    l.append("beside", &end).unwrap();
    assert_eq!(held(&l, &batch()), Ok(false));
    assert_eq!(lines(t.path(), EVENT).len(), 1);
}
