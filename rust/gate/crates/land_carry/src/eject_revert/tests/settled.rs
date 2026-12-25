// An eject of a change that an earlier ejection already reverted is settled. An error here would stop the lane's runner.

use super::super::{eject, Ejected};
use super::{events, World, NOW};

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.ejected_by_revert.
#[test]
fn an_eject_of_a_change_already_reverted_is_settled_naming_the_revert() {
    let w = World::new("eject-settled", &[("rust/c.rs", "fn c() {}\n")]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() { 1 }\n")]);
    w.on_staging("451 T3: d", &[("rust/d.rs", "fn d() {}\n")]);
    let Ok(Ejected::Reverted { revert, .. }) = eject(&w.tree, NOW, &w.ejection(&c)) else {
        panic!("the first eject reverts");
    };
    let (tip, logged) = (w.staging(), events(&w));
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    assert_eq!(
        got,
        Ok(Ejected::Settled {
            revert: Some(revert)
        })
    );
    // nothing is reverted, filed or logged: staging is unmoved, and the repairs and the log are as the first eject left them
    assert_eq!(w.staging(), tip);
    assert_eq!(events(&w), logged);
    assert_eq!(w.repairs().len(), 1);
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.ejected_by_revert.
#[test]
fn a_change_reverted_by_hand_is_settled_and_one_no_message_names_is_settled_with_none() {
    let w = World::new("eject-settled-hand", &[("rust/c.rs", "fn c() {}\n")]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() { 1 }\n")]);
    // git's own revert message names the change by its whole sha
    let by_git = w.on_staging(
        &format!("Revert c\n\nThis reverts commit {c}."),
        &[("rust/c.rs", "fn c() {}\n")],
    );
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    assert_eq!(
        got,
        Ok(Ejected::Settled {
            revert: Some(by_git)
        })
    );
    let e = w.on_staging("451 T4: e", &[("rust/e.rs", "fn e() { 1 }\n")]);
    w.on_staging("451 T5: undone", &[("rust/e.rs", "")]);
    let got = eject(&w.tree, NOW, &w.ejection(&e));
    assert_eq!(got, Ok(Ejected::Settled { revert: None }));
    assert!(w.log().is_empty());
}
