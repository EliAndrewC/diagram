// A HAND-IN IS NOT EJECTED FOR A RED A LATER CHANGE BROUGHT: promotion's snapshot of T01's hand-in, a check altered after it, and one more
// change. The altered check finds T01's file red, so the record places the red on T01. The prefix that ends with T01 is green, so the
// altered check is ejected and T01 is promoted (check-4258, 2026-12-27).

use std::path::Path;

use karo_gate_core::ci::fixtures::git;

use super::promotion::onto_staging;
use super::{handed, World, DEVELOP, STAGING, WORK};

// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_hand_in_a_later_change_turns_red_is_promoted_and_the_later_one_ejected() {
    let w = World::new("flow-promotion-later");
    handed(&w.hand_in());
    onto_staging(&w, &["notes/rule.txt"], "900: a check altered");
    onto_staging(&w, &["notes/after.txt"], "900: a change after both");
    let red = |tree: &Path, _: &str| {
        let red = tree.join("notes/rule.txt").exists();
        let said = format!("pipe-race: {WORK}:6: x\nhooks-test FAILED: pipe-race\n");
        (i32::from(red), if red { said } else { String::new() })
    };
    assert!(w.promote_saying(&red));
    w.promote_saying(&red);
    let log = crate::log::read(&w.common).to_vec();
    assert!(
        log.iter()
            .any(|l| l["event"] == "spared" && l["later"] == true),
        "{log:#?}"
    );
    assert!(w.ticked_at(STAGING, "T01"), "T01 not ejected: {log:#?}");
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING), "{log:#?}");
    let held = git(&w.root, &["ls-tree", "-r", "--name-only", DEVELOP]);
    assert!(held.lines().any(|f| f == WORK), "{held}");
    assert!(!held.lines().any(|f| f == "notes/rule.txt"), "{held}");
}
