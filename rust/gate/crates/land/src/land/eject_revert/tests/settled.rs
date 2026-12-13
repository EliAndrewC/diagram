//! An eject of a change an earlier ejection already reverted (477 T467): settled, never an error - lane-444's runner stopped three
//! times on "7237f27e26 changes nothing outside the record - nothing to revert", 483 T59 reverted from staging by db397c48e7 (r488).

use super::super::{eject, Ejected};
use super::{events, World, NOW};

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
    // nothing reverted, filed or logged: staging unmoved, the repairs and the log as the first eject left them
    assert_eq!(w.staging(), tip);
    assert_eq!(events(&w), logged);
    assert_eq!(w.repairs().len(), 1);
}

#[test]
fn a_change_reverted_by_hand_is_settled_and_one_no_message_names_is_settled_with_none() {
    let w = World::new("eject-settled-hand", &[("rust/c.rs", "fn c() {}\n")]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() { 1 }\n")]);
    // git's own revert message names the change whole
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
