// A row naming a failing line's file names the change holding that file, not one holding a path its message cites.

use super::{at, attribute, change, refusal, Refusal, Verdict, SPAN};
use crate::attribute::{checks, reds};

// A real push-checks row, its middle and its tail cut.
const LANE_328: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  push-checks: sync-with-main: a process ident's directory is incomplete or its ident.json malformed, or a PROCESS: citation or a COVERED row names no ident (above) - feature 479 T05, docs/process/process-idents.md; each line above says the fix - it said: check-process-idents: 104 ident(s) | check-process-idents: rust/gate/crates/land_carry/src/eject_revert.rs:622: the setting STOPS_NAMED (2) cites no process decision - write PROCESS: <IDENT>, PROCESS: GUESS or PROCESS: NONE in its doc comment (docs/process/process-idents.md, plan D13)\nmake: *** [Makefile:818: land] Error 2\n";

fn lane_328() -> [crate::attribute::Change; 2] {
    [
        // wrote the failing line
        change(
            &["rust/gate/crates/land_carry/src/eject_revert.rs"],
            &["477:T187"],
        ),
        // only moved the document the check's message cites
        change(
            &["docs/process/process-idents.md", "docs/process/part-1.md"],
            &["484:T28"],
        ),
    ]
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.failing_line_names_change.
#[test]
fn a_row_naming_a_failing_line_names_the_change_holding_its_file_alone() {
    let read = reds(&[], SPAN, &at("/lane"), LANE_328);
    let changes = lane_328();
    assert!(
        matches!(refusal(&read, &changes), Refusal::Named(named) if named.len() == 1 && named[0].0 == 0)
    );
    assert!(
        matches!(attribute(&read, &changes), Verdict::Placed(p) if p.len() == 1 && p[0].0 == 0)
    );
    assert!(read[0].row_naming(&changes[0]) && !read[0].row_naming(&changes[1]));
}

// The document a refusal cites is never the file at fault, so a failing line no change holds names no change.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failing_line_names_change.
#[test]
fn a_failing_line_no_change_holds_names_no_change_whatever_its_message_cites() {
    let read = reds(&[], SPAN, &at("/lane"), LANE_328);
    let changes = [lane_328()[1].clone()];
    assert!(matches!(refusal(&read, &changes), Refusal::Unnamed(rows) if rows.len() == 1));
    assert_eq!(attribute(&read, &changes), Verdict::Unplaced);
}

// A real push-checks row, its one problem line cut away: the change that had edited the document the refusal cites is not blamed.
// The place an owed notice names is no problem's either.
const LANE_606: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  push-checks: sync-with-main: a process ident's directory is incomplete or its ident.json malformed, or a PROCESS: citation or a COVERED row names no ident (above) - feature 479 T05, docs/process/process-idents.md; each line above says the fix - it said: check-process-idents: owed: scripts/a.sh:2 cites OLD_RULE, retired | check-process-idents: 110 ident(s) | (+1 more line(s)) | check-process-idents: 1 problem(s)\nmake: *** [Makefile:864: land] Error 2\n";

// Asserts RED_CHARGED_TO_ITS_CAUSE.failing_line_names_change.
#[test]
fn a_change_holding_only_what_a_refusal_cites_or_a_notice_names_is_not_blamed() {
    let read = reds(&[], SPAN, &at("/lane"), LANE_606);
    for file in ["docs/process/process-idents.md", "scripts/a.sh"] {
        let changes = [change(&[file], &["496:T11"])];
        assert!(matches!(refusal(&read, &changes), Refusal::Unnamed(_)));
    }
}

// A check may open a failing line's path with a `/`: the change holding the file is named, not one holding a cited page.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failing_line_names_change.
#[test]
fn a_failing_line_s_rooted_path_names_the_change_holding_its_file() {
    let said = "land: Every refusal:\n  push-checks: /specs/open/features/461-x/a.md:3: task id T01 is taken - see docs/b.md\n";
    let read = reds(&[], SPAN, &at("/lane"), said);
    let changes = [
        change(&["docs/b.md"], &["461:T1"]),
        change(&["specs/open/features/461-x/a.md"], &["461:T2"]),
    ];
    assert!(
        matches!(refusal(&read, &changes), Refusal::Named(named) if named.len() == 1 && named[0].0 == 1)
    );
}

// A real hooks-test red of a check that is no guard's suite, its finding naming the file it found wrong and citing another.
const CHECK_3179: &str = "== make check-tier hooks-changed ==\ncheck-tool-signals: scripts/gates/last-run.sh: records none of its runs. Record its exit with `karo-gate.sh log usage --tool last-run` (a check), or add `# TOOL_RECORD: <where its runs are seen>` near its top, and register a usage-log name in rust/gate/crates/checks/tool-registry.json\nrust-tooling: every Python-only check has its row in rust/gate/crates/checks/rust-tooling.md\n\n\u{1b}[1mhooks-test FAILED: check-tool-signals\u{1b}[0m\n\nmake: *** [Makefile:367: hooks-test] Error 1\n";

#[test]
fn a_shell_check_s_finding_places_the_red_on_the_change_holding_the_file_it_opens_with() {
    let read = reds(&[], SPAN, &at("/lane"), CHECK_3179);
    let changes = [
        change(&["rust/gate/crates/checks/rust-tooling.md"], &["489:T1"]),
        change(&["scripts/gates/last-run.sh"], &["489:T86"]),
        change(&["rust/gate/crates/checks/tool-registry.json"], &["489:T2"]),
    ];
    let units = vec!["scripts/gates/last-run.sh named by check-tool-signals".to_owned()];
    assert_eq!(
        attribute(&read, &changes),
        Verdict::Placed(vec![(1, units)])
    );
    // a file no change holds places nothing
    assert_eq!(attribute(&read, &changes[..1]), Verdict::Unplaced);
}

// A finding opening with words names its change by every path it holds; a check that passed names none.
#[test]
fn a_shell_check_s_finding_opening_with_no_path_is_read_by_the_paths_it_names() {
    let said = "check-a: no row for ./scripts/x.sh, which tests/y.sh:12 runs\ncheck-b: scripts/z.sh: fine\nhooks-test FAILED: check-a guard-messages\n";
    let read = reds(&[], SPAN, &at("/lane"), said);
    let units: Vec<&str> = read.iter().map(|r| r.unit.as_str()).collect();
    assert_eq!(
        units,
        [
            "scripts/x.sh named by check-a",
            "tests/y.sh named by check-a"
        ]
    );
}

// The file a failing line stands in, read of one row, never of the document its message cites.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failing_line_names_change.
#[test]
fn a_row_fails_in_the_file_of_its_failing_line_alone() {
    let read = reds(&[], SPAN, &at("/lane"), LANE_328);
    assert!(read[0].fails_in("rust/gate/crates/land_carry/src/eject_revert.rs"));
    assert!(!read[0].fails_in("docs/process/process-idents.md"));
}

// The checks a row names refusing, by which `develop`'s later tips are asked the same again: a push row's each, its words up to
// what it said; another row's by its name.
#[test]
fn a_row_names_the_checks_that_refuse_in_it() {
    let row = "push-checks: sync-with-main: spec-lint refuses - it said: specs/open/features/1-a/spec.md:3: x | sync-with-main: a size bar - it said: b.md:1: y";
    assert_eq!(checks(row), ["spec-lint refuses", "a size bar"]);
    let bare = "push-checks: sync-with-main: one | sync-with-main: two";
    assert_eq!(checks(bare), ["one", "two"]);
    assert_eq!(
        checks("entry-gate.sh: RECORD GATE: owed"),
        ["entry-gate.sh"]
    );
}
