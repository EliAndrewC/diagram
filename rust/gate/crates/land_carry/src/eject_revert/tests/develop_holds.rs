// An eject never reverts on `staging` what `develop` holds. Such a change is fixed on top, by one `integrate` entry `why` `on-top`, with
// nothing reverted and `staging` unmoved. So no snapshot of `staging` reverts what `develop` holds, and the correctness tier is never
// held red in `reverts-develop`.

use karo_gate_core::ci::fixtures::git;
use karo_lane::repair_type::WHY_ON_TOP as ON_TOP;

use super::super::super::branches::DEVELOP;
use super::super::{eject, Ejected};
use super::{events, units, World, NOW};

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.fixed_on_top_instead.
#[test]
fn a_change_develop_holds_is_fixed_on_top_of_staging_never_reverted() {
    // the hand-in was promoted, so `develop` stands at it; a later hand-in follows on staging; and the red is placed on the first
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
    // staging is unmoved with the change's code standing on it, and the tree is back at its tip
    assert_eq!(w.staging(), tip);
    assert_eq!(w.at(&tip, "rust/c.rs").as_deref(), Some("fn c() { 1 }\n"));
    assert_eq!(git(&w.tree, &["rev-parse", "HEAD"]), tip);
    // one integrate entry fixes the red on top, with the red's units, and the eject line keeps the red's why, a pin of the tripwire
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

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.ejected_by_revert.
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

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.fixed_on_top_instead.
#[test]
fn an_eject_on_develop_itself_still_reverts_there() {
    // on develop, which holds its change by definition, a red is reverted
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

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.fixed_on_top_instead.
#[test]
fn a_change_develop_holds_that_the_tripwire_holds_is_held_for_the_round_arbiter_nothing_reverted() {
    // a fix on top keeps the hold: no repair is filed, and the eject line names the trigger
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
    assert_eq!(line["on_top"], true);
}
