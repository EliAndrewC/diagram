//! A record file a change MOVED is the record at both its paths (477 T168): the correctness tier's revert 71f5bbbad5 of 484 T11,
//! which moved the review ledger out of the record's old path, reverted the add and kept the record's side as the tip had it (gone),
//! so staging held no review ledger (11,584 lines) at either path (ask:ledger-lost-on-eject). An eject that would still leave a
//! moved record file at neither path is refused.

use super::super::eject;
use super::MONTH as LEDGER;
use super::{reverted, World, NOW, PLAN};

/// A path outside the record the ledger is moved to or from.
const ELSEWHERE: &str = "docs/old/review-ledger.md";
const ROWS: &str = "| row |\n| another row |\n| a third row |\n";

#[test]
fn a_record_file_moved_out_of_the_record_stays_at_its_new_path() {
    let w = World::new("eject-moved-out", &[(LEDGER, ROWS)]);
    let c = w.on_staging(
        "484 T11: moved",
        &[
            ("rust/c.rs", "fn c() {}\n"),
            (LEDGER, ""),
            (ELSEWHERE, ROWS),
        ],
    );
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    let revert = w.staging();
    assert_eq!(got, Ok(reverted(&revert, "r1", Vec::new())));
    assert_eq!(w.at(&revert, "rust/c.rs"), None, "the code reverted");
    assert_eq!(
        w.at(&revert, ELSEWHERE).as_deref(),
        Some(ROWS),
        "the record kept at its new path"
    );
    assert_eq!(
        w.at(&revert, LEDGER),
        None,
        "its old path as the tip has it"
    );
}

#[test]
fn a_record_file_moved_into_the_record_is_not_put_back_at_its_old_path_too() {
    let w = World::new("eject-moved-in", &[(ELSEWHERE, ROWS)]);
    let c = w.on_staging(
        "484 T11: moved",
        &[
            ("rust/c.rs", "fn c() {}\n"),
            (ELSEWHERE, ""),
            (LEDGER, ROWS),
        ],
    );
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    let revert = w.staging();
    assert_eq!(got, Ok(reverted(&revert, "r1", Vec::new())));
    assert_eq!(
        w.at(&revert, LEDGER).as_deref(),
        Some(ROWS),
        "the record kept"
    );
    assert_eq!(
        w.at(&revert, ELSEWHERE),
        None,
        "no second copy at its old path"
    );
}

#[test]
fn an_eject_that_would_leave_a_moved_record_file_at_neither_path_is_refused() {
    // the red placed on the moved file's new path reverts it away, its old path kept as the tip has it - absent
    let w = World::new(
        "eject-moved-neither",
        &[(ELSEWHERE, ROWS), (PLAN, "### T1\n")],
    );
    let c = w.on_staging(
        "484 T11: moved",
        &[
            ("rust/c.rs", "fn c() {}\n"),
            (ELSEWHERE, ""),
            (LEDGER, ROWS),
        ],
    );
    let tip = w.staging();
    let mut e = w.ejection(&c);
    e.record_red = vec![LEDGER.to_owned()];
    let why = eject(&w.tree, NOW, &e).unwrap_err();
    assert!(
        why.contains(&format!(
            "{LEDGER} (moved from {ELSEWHERE}) at neither path"
        )),
        "{why}"
    );
    assert_eq!(w.staging(), tip, "the branch unmoved");
    assert!(w.repairs().is_empty() && w.log().is_empty());
}
