// `make tiers` and `make lane-eject` through the lane's command line. The knobs' own tests are in the crate `lane_tier`.

use super::{ask, ask_as};
use crate::asks::tests::{openable, repo};
use crate::log;

// Neither the coordinator's tree nor the main checkout holds a record, and the lane's log has no line.
pub(super) fn unwritten(checkout: &std::path::Path, coordinator: &std::path::Path) -> bool {
    let record = "docs/settings/switches.json";
    let none = !coordinator.join(record).exists() && !checkout.join(record).exists();
    none && log::read(&checkout.join(".git")).to_vec().is_empty()
}

// `make lane-eject` reads its batch, change and reason from the environment: a ruling it cannot find is named back.
#[test]
fn the_eject_verb_reads_batch_change_and_reason_from_the_environment() {
    let dir = repo("lane-eject-cli");
    let vars = [
        ("BATCH", "lane-1"),
        ("C", "abc"),
        ("REASON", "as ask:gone says"),
    ];
    let env = |k: &str| vars.iter().find(|v| v.0 == k).map(|v| v.1.to_owned());
    let said = ask_as(&["eject"], dir.path(), &env);
    let want = "no ruling of the round arbiter holds the trigger ask:gone";
    assert_eq!(said.code, 1);
    assert!(said.stderr.contains(want), "{}", said.stderr);
}

// `make tiers`, `make tiers-staged` and `make tiers-origin` reach the tier crate's own functions: the record shown, the switch
// refused with its grounds where nothing it needs stands, and the way back refused where both bases are origin already.
#[test]
fn the_tiers_verbs_are_asked_of_the_clone() {
    let dir = repo("lane-tiers-verbs");
    let tree = dir.path();
    // the tree a knob is set in is asked of `git` by the tier crate
    openable(tree);
    let shown = ask(&["tiers"], tree);
    assert_eq!(shown.code, 0);
    assert!(shown.stdout.contains("hand-in-base       origin"));
    let staged = ask(&["tiers", "staged", "--why", "go"], tree);
    assert_ne!(staged.code, 0);
    let back = ask(&["tiers", "origin", "--why", "go"], tree);
    let said = "both bases are origin already";
    assert!(back.stderr.contains(said), "{}", back.stderr);
    assert!(unwritten(dir.path(), tree));
}
