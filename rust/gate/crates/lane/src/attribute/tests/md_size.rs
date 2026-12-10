//! `make done`'s preflight md-size refusal read as a unit a file (468 T282, the round arbiter's tooling fix of
//! `ask:lane-370-stuck-on-rows-naming-no-change`): a change whose delta holds the file is named, a file no change holds is a row
//! naming no change - never `red:[]`, which the runner halved into a cut that separated in-batch fixes.

use super::{attribute, change, refusal, units, Refusal, Verdict, SPAN};
use crate::attribute::reds;

const PLAN: &str = "specs/477-lane-builder-followups/plan.md";
const PLAN_LINE: &str = "md-size: specs/477-lane-builder-followups/plan.md is 33,443 bytes, past its recorded 25,108: its tool does not roll over yet (docs/settings/md-rolling.jsonl) - append no more here until the roll-over task for lane-345 f416 (not yet filed) makes it roll over, or build that roll-over now.";
const SPEC_LINE: &str = "md-size: specs/483-process-ident-format/spec.md is 20,026 bytes, over the 20,000-byte bar - split it into files each within the bar, by topic or by date; a file a tool appends to rolls over instead: declare it in docs/settings/md-rolling.jsonl with its roll-over task.";

/// lane-370 attempt 2's tail as `l7r-lane/attempts/lane-370-2.log` holds it (2026-12-09), two of its five md-size lines kept.
fn lane_370() -> String {
    format!("land: the green-gate stamp does not cover this content - make done\n{PLAN_LINE}\n{SPEC_LINE}\nmd-size: /lane/docs/x.md was moved from docs/y.md, whose row still names docs/y.md - change the row's path.\nmd-size: docs/settings/md-rolling.jsonl line 3 is not a row of its form - mend or remove it\nmake[3]: *** [Makefile:1503: _quick] Error 1\npreflight: `make quick` failed - the gate stops here (feature 375 FR-004)\n\n\u{1b}[1mGATE FAILED: preflight\u{1b}[0m (fix it and re-run; nothing expensive has run)\nland: make done is red - nothing landed; fix it and run make land again\n")
}

#[test]
fn each_md_size_line_of_a_preflight_red_is_a_unit_its_file() {
    assert_eq!(
        units(&[], &lane_370()),
        [
            format!("{PLAN} md-size"),
            "specs/483-process-ident-format/spec.md md-size".to_owned()
        ]
    );
    // the same lines with no preflight failure (a quotation, a green run's notice) are no unit
    assert!(units(&[], &format!("{PLAN_LINE}\nGATE FAILED: hooks-test\n")).is_empty());
    // a path from the tree's root, an absolute one read from it
    let abs = format!("md-size: /lane/{PLAN} is 9 bytes, over\nGATE FAILED: preflight\n");
    assert_eq!(units(&[], &abs), [format!("{PLAN} md-size")]);
}

#[test]
fn a_file_a_change_holds_names_that_change_with_the_line_whole() {
    let output = format!("{PLAN_LINE}\nGATE FAILED: preflight\n");
    let read = reds(&[], SPAN, std::path::Path::new("/lane"), &output);
    let changes = [
        change(&["rust/a.rs"], &["T01"]),
        change(&[PLAN, "rust/b.rs"], &["T02"]),
    ];
    assert_eq!(
        refusal(&read, &changes),
        Refusal::Named(vec![(1, vec![PLAN_LINE.to_owned()])])
    );
    assert_eq!(
        attribute(&read, &changes),
        Verdict::Placed(vec![(1, vec![format!("{PLAN} md-size")])])
    );
    assert!(read.iter().all(|r| r.is_row() && !r.one_pass()));
    assert_eq!(read[0].row_text(), Some(PLAN_LINE));
    assert!(read[0].row_naming(&changes[1]) && !read[0].row_naming(&changes[0]));
}

#[test]
fn a_file_no_change_holds_stops_the_lane_as_a_row_naming_no_change() {
    let read = reds(&[], SPAN, std::path::Path::new("/lane"), &lane_370());
    // the spec is held, the plan is not: the row naming no change stops the batch whatever the other names
    let changes = [change(
        &["specs/483-process-ident-format/spec.md"],
        &["483:T06"],
    )];
    assert_eq!(
        refusal(&read, &changes),
        Refusal::Unnamed(vec![format!("{PLAN} md-size")])
    );
}

/// 468 T284: a file several changes of the batch hold (a feature's plan.md each grew) is no one builder's to answer - each handed
/// the same growth back hands it in again - so it is the session's stop, as a file no change holds is.
#[test]
fn a_file_several_changes_hold_is_the_session_s_stop() {
    let output = format!("{PLAN_LINE}\nGATE FAILED: preflight\n");
    let read = reds(&[], SPAN, std::path::Path::new("/lane"), &output);
    let changes = [
        change(&[PLAN, "rust/a.rs"], &["T01"]),
        change(&["rust/c.rs"], &["T03"]),
        change(&[PLAN], &["T02"]),
    ];
    assert_eq!(
        refusal(&read, &changes),
        Refusal::Unnamed(vec![format!("{PLAN} md-size")])
    );
}
