//! The green-gate stamp's refusal after green gates (468 T218): a unit a stale area, no change's - never placed, never a row.

use super::{attribute, change, refusal, units, Refusal, Verdict};
use crate::attribute::reds;

const HEAD: &str =
    "land: the gates it named are green, but the green-gate stamp still refuses - nothing landed:";

#[test]
fn each_stale_area_the_stamp_names_is_a_unit_and_names_no_change() {
    let output = format!("{HEAD}\ngate-stamp: refusing to push code that no green gate has seen:\n  hooks: DIFFERENT code (make hooks-test again)\n  page: no stamp (make page-check again)\ngate-stamp: run the named gate\n\nmake: *** [Makefile:786: land] Error 1\n  after the block, no area\n");
    assert_eq!(
        units(&[], &output),
        [
            "land-stamp hooks: DIFFERENT code (make hooks-test again)",
            "land-stamp page: no stamp (make page-check again)"
        ]
    );
    let read = reds(&[], super::SPAN, std::path::Path::new("/lane"), &output);
    let changes = [change(
        &["tests/hooks/test-x.sh", "hooks: DIFFERENT"],
        &["T01"],
    )];
    assert_eq!(attribute(&read, &changes), Verdict::Unplaced);
    assert_eq!(refusal(&read, &changes), Refusal::None);
    assert!(read.iter().all(|r| !r.is_row() && !r.one_pass()));
}

#[test]
fn a_stamp_refusal_naming_no_area_is_one_unit_its_own_line() {
    assert_eq!(
        units(&[], &format!("{HEAD}\nmake: *** Error 1\n")),
        [format!("land-stamp {HEAD}")]
    );
    assert!(units(&[], "no stamp here\n").is_empty());
}
