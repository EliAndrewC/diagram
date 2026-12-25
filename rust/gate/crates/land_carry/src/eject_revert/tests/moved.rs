// A record file that a change moved is of the record at both its paths. A revert that took back the new path as code, while it kept the
// old one as the tip has it (gone), would leave the file at neither, and the review ledger would be lost from the branch. An eject
// that would still leave a moved record file at neither path is refused.

use super::super::eject;
use super::MONTH as LEDGER;
use super::{reverted, World, NOW, PLAN};

// A path outside the record the ledger is moved to or from.
const ELSEWHERE: &str = "docs/old/review-ledger.md";
const ROWS: &str = "| row |\n| another row |\n| a third row |\n";

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.record_stays.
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

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.record_stays.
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

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.record_stays.
#[test]
fn an_eject_that_would_leave_a_moved_record_file_at_neither_path_is_refused() {
    // the red is placed on the moved file's new path, so that path is reverted away, while the old one is kept as the tip has it: absent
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
