//! CASE 1, THE HAND-IN WITH ITS TICK (486 T01; spec US3 scenario 1, SC-001): a builder's hand-in puts ONE commit on `staging`
//! holding its work, its box ticked and the tick's archive move. Red on e935ac6d06's code: the hand-in commits the work alone, and
//! the box waits for the promotion's tick on `develop` (477 T198) - the tick written apart from the work it records.

use super::{handed, World, STAGING, WORK};

#[test]
#[ignore = "red until 486 T05: the hand-in commits its work alone, its box left open for the promotion to tick on develop"]
fn a_hand_in_puts_its_work_its_ticked_box_and_its_archive_move_on_staging_in_one_commit() {
    let w = World::new("flow-hand-in");
    let was = w.tip(STAGING);
    assert!(!w.ticked_at(&was, "T01"));
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    // one commit on `staging`: its parent the tip the hand-in found
    assert_eq!(w.tip(&format!("{tip}^")), was);
    let changed = w.changed(&tip);
    assert!(changed.contains(&WORK.to_owned()), "{changed:?}");
    // the box ticked and moved to the archive in that same commit, T02 left open
    let tasks = w.tasks_at(&tip);
    assert!(w.ticked_at(&tip, "T01"), "{changed:?}\n{tasks}");
    assert!(!w.ticked_at(&tip, "T02"));
}
