// AN EJECT NEVER REVERTS ON `staging` WHAT `develop` HOLDS (477 T644): the change `develop` already took is fixed on top - one
// `integrate` entry `why` `on-top`, nothing reverted, `staging` unmoved - so no snapshot of `staging` reverts what `develop` holds
// and the correctness tier is never held red in `reverts-develop` (T620's lane-554 eject c777b03d6a froze it from 16:19Z).

use l7r_gate_core::ci::fixtures::git;
use l7r_shared::builder_queue::repairs::staged::WHY_ON_TOP as ON_TOP;

use super::super::super::branches::DEVELOP;
use super::super::{eject, Ejected};
use super::{events, units, World, NOW};

#[test]
fn a_change_develop_holds_is_fixed_on_top_of_staging_never_reverted() {
    // T620's shape: the hand-in promoted (develop at it), a later hand-in on staging after it, the landing tier's red placed on it
    let w = World::new("eject-develop-holds", &[("rust/c.rs", "fn c() {}\n")]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() { 1 }\n")]);
    git(&w.root, &["update-ref", DEVELOP, &c]);
    w.on_staging("451 T3: l", &[("rust/l.rs", "fn l() {}\n")]);
    let tip = w.staging();
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    let stops = vec![format!(
        "{} (develop holds it - an eject never reverts on staging what develop holds)",
        &c[..10]
    )];
    let repair = "r1".to_owned();
    assert_eq!(got, Ok(Ejected::Cannot { repair, stops }));
    // staging unmoved, the change's code standing on it, the tree back at its tip
    assert_eq!(w.staging(), tip);
    assert_eq!(w.at(&tip, "rust/c.rs").as_deref(), Some("fn c() { 1 }\n"));
    assert_eq!(git(&w.tree, &["rev-parse", "HEAD"]), tip);
    // one integrate entry fixing the red on top, its units the red's, and an eject line keeping the red's why (a tripwire pin)
    assert_eq!(w.repairs()[0]["why"], ON_TOP);
    assert_eq!(w.repairs()[0]["kind"], "integrate");
    assert_eq!(units(&w, 0), ["rust/c.rs test"]);
    let attempt = w.repairs()[0]["attempt"].as_str().unwrap().to_owned();
    assert!(
        attempt.contains("nothing reverted: fix the red on top of"),
        "{attempt}"
    );
    assert!(attempt.contains("develop holds it"), "{attempt}");
    assert_eq!(events(&w), ["eject"]);
    assert_eq!(w.log()[0]["why"], "red");
}

#[test]
fn a_change_develop_lacks_is_reverted_on_staging_as_before() {
    let w = World::new("eject-develop-lacks", &[("rust/c.rs", "fn c() {}\n")]);
    let base = w.staging();
    git(&w.root, &["update-ref", DEVELOP, &base]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() { 1 }\n")]);
    let got = eject(&w.tree, NOW, &w.ejection(&c)).unwrap();
    assert!(matches!(got, Ejected::Reverted { .. }), "{got:?}");
    assert_eq!(
        w.at(&w.staging(), "rust/c.rs").as_deref(),
        Some("fn c() {}\n")
    );
}

#[test]
fn an_eject_on_develop_itself_still_reverts_there() {
    // develop's own red (a branch that holds its change by definition) is reverted on develop, as before
    let w = World::new("eject-on-develop", &[("rust/c.rs", "fn c() {}\n")]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() { 1 }\n")]);
    git(&w.root, &["update-ref", DEVELOP, &c]);
    let mut e = w.ejection(&c);
    e.branch = DEVELOP.to_owned();
    let got = eject(&w.tree, NOW, &e).unwrap();
    assert!(matches!(got, Ejected::Reverted { .. }), "{got:?}");
    let tip = git(&w.root, &["rev-parse", DEVELOP]);
    assert_eq!(w.at(&tip, "rust/c.rs").as_deref(), Some("fn c() {}\n"));
}

#[test]
fn a_change_develop_holds_that_the_tripwire_holds_is_held_for_the_round_arbiter_nothing_reverted() {
    // 461 T180's hold kept on a fix on top: no repair filed, the eject line naming the trigger
    let w = World::new("eject-develop-holds-held", &[("rust/c.rs", "fn c() {}\n")]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() { 1 }\n")]);
    git(&w.root, &["update-ref", DEVELOP, &c]);
    let tip = w.staging();
    let mut e = w.ejection(&c);
    e.hold = Some("ask:lane-451-T2".to_owned());
    let got = eject(&w.tree, NOW, &e);
    let held = Ejected::Held {
        revert: String::new(),
        trigger: "ask:lane-451-T2".to_owned(),
        with: Vec::new(),
    };
    assert_eq!(got, Ok(held));
    assert_eq!(w.staging(), tip);
    assert!(w.repairs().is_empty());
    let line = &w.log()[0];
    assert_eq!(line["arbiter"], "ask:lane-451-T2");
    assert!(line["repair"].is_null());
    assert_eq!(line["why"], "red");
}
