//! A fix-up nobody hands in (464 T158), its edges read on a hand-made batch (464 T166, lane-45's f81): a batch with no change left
//! is no superseded one; a superseded batch's fix-up no pool tree was briefed for says so; and the unbuilt line's waits - no `fixup`
//! line, a `fixup` line whose time does not read, and one with no `ref` and no earlier brief, said with the default ref and the
//! default brief.

use std::cell::RefCell;

use l7r_shared::tempdir::TempDir;

use super::*;
use crate::log::BatchState;

fn no_env(_: &str) -> Option<String> {
    None
}

/// Far past any ceiling of the lines below.
fn late() -> f64 {
    l7r_shared::iso::parse("2026-11-29T00:00:00Z").unwrap()
}

fn lane_at(common: &Path) -> Lane<'_> {
    Lane {
        common,
        now: &late,
        env: &no_env,
        moved: Box::leak(Box::new(RefCell::new(None))),
    }
}

fn batch(changes: &[&str], lines: Vec<Value>) -> Batch {
    Batch {
        id: "lane-9".to_owned(),
        changes: changes.iter().map(|c| (*c).to_owned()).collect(),
        lines,
        state: BatchState::Fixing,
    }
}

fn owed(common: &Path) -> Vec<Value> {
    log::read(common)
        .into_iter()
        .filter(|l| l["event"] == "owed")
        .collect()
}

#[test]
fn a_batch_with_no_change_left_is_not_superseded_and_a_fix_up_no_tree_was_briefed_for_says_so() {
    let t = TempDir::new("lane-stuck-none-left");
    let l = lane_at(t.path());
    assert_eq!(superseded(&l, &batch(&[], Vec::new())), Ok(false));
    assert!(owed(t.path()).is_empty());
    assert_eq!(release(&l, None), "no pool tree was briefed for it");
    let bare = json!({"event": "brief", "detail": "461"});
    assert_eq!(release(&l, Some(&bare)), "no pool tree was briefed for it");
}

#[test]
fn the_unbuilt_line_waits_on_a_fixup_line_that_reads_and_names_the_default_ref_and_brief() {
    let t = TempDir::new("lane-stuck-unbuilt-edges");
    let l = lane_at(t.path());
    // no `fixup` line of the batch: nothing to count from
    assert_eq!(reowe(&l, &batch(&["c1"], Vec::new())), Ok(()));
    // a `fixup` line whose time does not read: nothing either
    let torn = json!({"event": KIND, "batch": "lane-9", "utc": "not a time", "repair": "r9"});
    assert_eq!(reowe(&l, &batch(&["c1"], vec![torn])), Ok(()));
    assert!(owed(t.path()).is_empty());
    // no `ref` and no earlier `brief it:` line: the batch's own ref and the queue's next brief
    let asked =
        json!({"event": KIND, "batch": "lane-9", "utc": "2026-11-28T00:00:00Z", "repair": "r9"});
    assert_eq!(reowe(&l, &batch(&["c1"], vec![asked])), Ok(()));
    let said = owed(t.path());
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(said[0]["why"], UNBUILT);
    let line = said[0]["line"].as_str().unwrap();
    assert!(line.contains("with no commit on refs/l7r/batch/lane-9, never briefed"));
    assert!(line.contains("brief a fresh one: make builder-next (repair r9, kind fixup);"));
}
