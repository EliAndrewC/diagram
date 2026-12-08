//! A row naming a failing line's file names the change holding that file, not one holding a path its message cites (477 T194).

use super::{attribute, change, refusal, Refusal, Verdict, SPAN};
use crate::attribute::reds;

/// lane-328's push-checks row as `l7r-lane/attempts/lane-328-1.log` holds it (2026-12-08), its middle and its tail cut.
const LANE_328: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  push-checks: sync-with-main: a process ident's directory is incomplete or its ident.json malformed, or a PROCESS: citation or a COVERED row names no ident (above) - feature 479 T05, docs/process/process-idents.md; each line above says the fix - it said: check-process-idents: 104 ident(s) | check-process-idents: rust/gate/crates/land/src/land/eject_revert.rs:622: the setting STOPS_NAMED (2) cites no process decision - write PROCESS: <IDENT>, PROCESS: GUESS or PROCESS: NONE in its doc comment (docs/process/process-idents.md, plan D13)\nmake: *** [Makefile:818: land] Error 2\n";

fn lane_328() -> [crate::attribute::Change; 2] {
    [
        // 477 T187: wrote the failing line
        change(
            &["rust/gate/crates/land/src/land/eject_revert.rs"],
            &["477:T187"],
        ),
        // 484 T28: only moved the document the check's message cites
        change(
            &["docs/process/process-idents.md", "docs/process/part-1.md"],
            &["484:T28"],
        ),
    ]
}

#[test]
fn a_row_naming_a_failing_line_names_the_change_holding_its_file_alone() {
    let read = reds(&[], SPAN, std::path::Path::new("/lane"), LANE_328);
    let changes = lane_328();
    assert!(
        matches!(refusal(&read, &changes), Refusal::Named(named) if named.len() == 1 && named[0].0 == 0)
    );
    assert!(
        matches!(attribute(&read, &changes), Verdict::Placed(p) if p.len() == 1 && p[0].0 == 0)
    );
    assert!(read[0].row_naming(&changes[0]) && read[0].row_naming(&changes[1]));
}

#[test]
fn a_failing_line_no_change_holds_leaves_the_row_read_by_every_path_it_names() {
    let read = reds(&[], SPAN, std::path::Path::new("/lane"), LANE_328);
    let changes = [lane_328()[1].clone()];
    assert!(
        matches!(refusal(&read, &changes), Refusal::Named(named) if named.len() == 1 && named[0].0 == 0)
    );
    assert!(matches!(attribute(&read, &changes), Verdict::Placed(p) if p.len() == 1));
}
