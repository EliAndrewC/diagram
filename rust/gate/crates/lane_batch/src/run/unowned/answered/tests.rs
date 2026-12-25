// What the wait on a check reads, on given lines. The tip asked for real is in `run/tests/snapshot/seams.rs`.

use super::*;
use crate::lines::MODE;
use crate::run::fixup::tests::{lane, reds, row, strings};
use l7r_base::tempdir::TempDir;

const IDENTS: &str = "push-checks: sync-with-main: idents found wrong, docs/i.md - it said: a/x.md:3 cites nothing | sync-with-main: spec-lint found something - it said: specs/1-a/spec.md:2: no label";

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
