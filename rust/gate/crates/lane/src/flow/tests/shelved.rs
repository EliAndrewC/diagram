// A FEATURE'S DIRECTORY FOLLOWS ITS STATE (498 FR-012): the hand-in of its last open box takes it to `specs/closed/features/` in the one
// commit that ticks it, and the ejection of that hand-in brings it back to `specs/open/features/` with its box open.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_land_carry::eject_revert::{eject, Ejection};

use super::{handed, World, SPEC, STAGING, WORK};

const OPEN: &str = "specs/open/features/900-flow";
const CLOSED: &str = "specs/closed/features/900-flow";

// Feature 900 in the new layout on `staging`, T01 its one open box, and the builder's tree at that tip.
fn world(tag: &str) -> World {
    let w = World::new(tag);
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    std::fs::create_dir_all(w.tree.join("specs/open/features")).unwrap();
    git(&w.tree, &["mv", SPEC, OPEN]);
    let tasks = std::fs::read_to_string(w.tree.join(OPEN).join("tasks.md")).unwrap();
    let tasks = tasks.replace("- [ ] T02", "- [x] T02");
    put(&w.tree, &format!("{OPEN}/tasks.md"), &tasks);
    git(&w.tree, &["add", "-A"]);
    git(&w.tree, &["commit", "-qm", "the new layout"]);
    let tip = git(&w.tree, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &tip]);
    w
}

fn specs(root: &Path) -> String {
    git(root, &["ls-tree", "-r", "--name-only", STAGING, "specs/"])
}

#[test]
fn a_hand_in_that_closes_its_feature_moves_it_and_its_ejection_brings_it_back() {
    let w = world("flow-shelved");
    let was = w.tip(STAGING);
    let said = w.hand_in();
    handed(&said);
    let moved = "hand-in: 900-flow is closed, so moved to specs/closed/features/\n";
    assert!(said.stdout.contains(moved), "{}", said.stdout);
    let tip = w.tip(STAGING);
    assert_eq!(w.tip(&format!("{tip}^")), was);
    let all = specs(&w.root);
    assert!(all.contains(&format!("{CLOSED}/report.md")), "{all}");
    assert!(!all.contains(OPEN), "{all}");
    assert!(w.changed(&tip).contains(&WORK.to_owned()));

    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    let e = Ejection {
        branch: STAGING.to_owned(),
        change: tip.clone(),
        feature: "900-flow".to_owned(),
        tasks: vec!["T01".to_owned()],
        snapshot: tip,
        batch: "check-498".to_owned(),
        why: "red".to_owned(),
        ..Ejection::default()
    };
    eject(&lane, "2026-12-24T11:11:46Z", &e).unwrap();
    let all = specs(&w.root);
    assert!(!all.contains(CLOSED), "{all}");
    let tasks = git(&w.root, &["show", &format!("{STAGING}:{OPEN}/tasks.md")]);
    assert!(tasks.contains("- [ ] T01"), "{tasks}");
}
