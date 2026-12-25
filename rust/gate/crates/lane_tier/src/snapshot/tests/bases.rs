// The waits of a hand-in whose `done` line names the commit its tree's base stood at (`base_at`) and no list of commits.

use serde_json::json;

use super::carry::{eject, keep};
use super::direct::handed_in;
use super::*;
use crate::snapshot::waits;

// The wait of the chain `develop`..`staging`: its change, or the error.
fn waiting(w: &World) -> Result<Option<String>, String> {
    let (d, at) = (w.tip(DEVELOP), w.tip(STAGING));
    let chain = crate::snapshot::chain(&w.root, &d, &at);
    let (pool, lane) = (crate::log::pool(&w.common), crate::log::read(&w.common));
    waits::first(&w.common, &w.root, &at, &chain, &pool, &lane).map(|x| x.map(|x| x.change))
}

// A change `develop` and main hold already is ejected on `staging` by the lane. A hand-in whose base held it waits for its repair, though
// the base held nothing `develop` lacks; one whose base held the revert too, or stood before the change, waits for nothing.
#[test]
fn a_dependent_of_a_change_develop_held_when_it_was_ejected_waits_for_its_repair() {
    let (w, _origin) = super::direct::world("waits-base-at");
    handed_in(&w, "T01", "- [ ] T01 a task", "");
    let before = w.tip(STAGING);
    let x = keep(&w, "T18", "t18.txt", &json!({}));
    for r in [DEVELOP, MAIN] {
        git(&w.root, &["update-ref", r, STAGING]);
    }
    let revert = eject(&w, &x, "T18", "t18.txt", "r1");
    keep(&w, "T50", "t50.txt", &json!({"base_at": revert}));
    keep(&w, "T51", "t51.txt", &json!({"base_at": before}));
    assert_eq!(waiting(&w), Ok(None));
    let d = keep(&w, "T66", "t66.txt", &json!({"base_at": x}));
    assert_eq!(waiting(&w), Ok(Some(d)));
    keep(
        &w,
        "T18",
        "t18.txt",
        &json!({"base_at": revert, "repair_of": "r1"}),
    );
    assert_eq!(waiting(&w), Ok(None));
}

// A base git cannot read stops the tier with the error: the hand-in is never read as built on nothing.
#[test]
fn a_hand_in_whose_base_is_gone_is_an_error_and_not_a_hand_in_built_on_nothing() {
    let (w, _origin) = super::direct::world("waits-base-gone");
    handed_in(&w, "T01", "- [ ] T01 a task", "");
    let x = keep(&w, "T18", "t18.txt", &json!({}));
    git(&w.root, &["update-ref", DEVELOP, STAGING]);
    eject(&w, &x, "T18", "t18.txt", "r1");
    keep(&w, "T50", "t50.txt", &json!({"base_at": "ab".repeat(20)}));
    let said = waiting(&w).unwrap_err();
    assert!(said.contains("could not be read"), "{said}");
}
