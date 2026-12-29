// What the wait on a check reads, on given lines. The tip asked in a whole run is in `src/tests/unowned.rs`.

use super::*;
use crate::lines::MODE;
use crate::run::fixup::tests::{lane, phase, reds, row, strings};
use karo_os::tempdir::TempDir;

const IDENTS: &str = "push-checks: sync-with-main: idents found wrong, docs/i.md - it said: a/x.md:3 cites nothing | sync-with-main: spec-lint found something - it said: specs/open/features/1-a/spec.md:2: no label";

fn change(file: &str) -> Change {
    Change {
        files: strings(&[file]),
        tasks: Vec::new(),
    }
}

// Asserts FOREIGN_RED_EJECTS_NOTHING.tip_asked_before_batch.
#[test]
fn a_check_refusing_still_holds_the_batch_unless_its_row_names_a_change_of_the_set() {
    let read = reds(&[], &row(IDENTS));
    let idents = strings(&["idents found wrong, docs/i.md"]);
    assert!(still(2, &read, &idents, &[]));
    // the document its refusal cites is no change's fault, the failing line's file is
    assert!(still(2, &read, &idents, &[change("docs/i.md")]));
    assert!(!still(2, &read, &idents, &[change("a/x.md")]));
    // another check, a clean pass, or a pass with no exit code
    assert!(!still(2, &read, &strings(&["a self-test failed"]), &[]));
    assert!(!still(0, &[], &idents, &[]) && !still(-1, &read, &idents, &[]));
}

// Asserts FOREIGN_RED_EJECTS_NOTHING.tip_asked_before_batch.
#[test]
fn only_the_last_snapshot_batch_s_own_end_is_waited_on_and_each_tip_once() {
    let batch = |id: &str| json!({"event": "batch", "batch": id, "mode": MODE});
    let end = json!({"event": EVENT, "batch": "lane-1", "checks": ["c"]});
    let wait = |tip: &str, state: &str| json!({"event": WAIT, "batch": "lane-1", "develop": tip, "state": state});
    let lines = [
        batch("lane-1"),
        end.clone(),
        wait("d2", REFUSED),
        wait("d3", ANSWERED),
        json!({"event": WAIT, "batch": "lane-0", "develop": "d2", "state": ANSWERED}),
    ];
    assert_eq!(ended(&lines), Some(&end));
    let of = |tip: &str| asked(&lines, &json!("lane-1"), tip);
    assert_eq!(
        (of("d2"), of("d3"), of("d4")),
        (Some(true), Some(false), None)
    );
    // a batch formed since, or none at all
    assert_eq!(ended(&[batch("lane-1"), end, batch("lane-2")]), None);
    assert_eq!(ended(&[]), None);
}

// An end that names no check holds nothing back, and no tree is brought.
// Asserts FOREIGN_RED_EJECTS_NOTHING.tip_asked_before_batch.
#[test]
fn an_end_naming_no_check_holds_nothing() {
    let dir = TempDir::new("lane-answered-old");
    let lines = [
        json!({"event": "batch", "batch": "lane-1", "mode": MODE}),
        json!({"event": EVENT, "batch": "lane-1", "rows": ["r"]}),
    ];
    assert_eq!(waits(&lane(dir.path()), &lines, "d2", &[]), Ok(None));
}

// A tip asked already is not asked again: its kept answer holds the batch or lets it form, with no tree brought.
// Asserts FOREIGN_RED_EJECTS_NOTHING.tip_asked_before_batch.
#[test]
fn a_tip_asked_already_answers_from_its_line_and_no_end_asks_nothing() {
    let dir = TempDir::new("lane-answered-kept");
    let l = lane(dir.path());
    let lines = |state: &str| {
        [
            json!({"event": "batch", "batch": "lane-1", "mode": MODE}),
            json!({"event": EVENT, "batch": "lane-1", "rows": ["r"], "checks": ["c"]}),
            json!({"event": WAIT, "batch": "lane-1", "develop": "d2", "state": state}),
        ]
    };
    let held = waits(&l, &lines(REFUSED), "d2", &[]).unwrap().unwrap();
    assert!(held.starts_with("batch lane-1 ended on a first-pass row"));
    assert_eq!(waits(&l, &lines(ANSWERED), "d2", &[]), Ok(None));
    assert_eq!(waits(&l, &[], "d2", &[]), Ok(None));
    assert!(crate::log::read(dir.path()).is_empty());
}

// A crate's red beside the rows is no row of the check asked.
// Asserts FOREIGN_RED_EJECTS_NOTHING.tip_asked_before_batch.
#[test]
fn a_red_that_is_no_row_does_not_say_the_check_still_refuses() {
    let read = reds(&[phase("lint", "lib")], "");
    let idents = strings(&["idents found wrong, docs/i.md"]);
    assert!(!still(2, &read, &idents, &[]));
}
