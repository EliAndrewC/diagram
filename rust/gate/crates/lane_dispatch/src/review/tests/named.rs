// What names a review's changes and its fix-up's commit: a tier snapshot's `owed` line, a batch's review-only changes and the
// repairs they answer, and the fix-up that a batch's check waits on.

use karo_gate_core::ci::fixtures::{git, put, scratch};
use karo_gate_task_tree::told::repo;
use serde_json::{json, Value};

use super::super::{commits, fixup_commit, shown, text};

#[test]
fn a_snapshot_s_changes_are_its_owed_line_s_and_a_batch_s_take_its_review_only_ones() {
    let dir = scratch("lane-review-named");
    let common = dir.path();
    let log = |event: &str, fields: Value| {
        crate::log::append(common, "u", event, &fields).unwrap();
    };
    log(
        "owed",
        json!({"tier": "check", "batch": "check-7", "review": "/b.md", "changes": ["a", "b"]}),
    );
    log(
        "batch",
        json!({"batch": "lane-1", "changes": ["c"], "review_only": ["d"]}),
    );
    assert_eq!(commits(common, "check-7", &[]).unwrap(), ["a", "b"]);
    assert_eq!(commits(common, "lane-1", &[]).unwrap(), ["c", "d"]);
    assert_eq!(commits(common, "lane-1", &["e".to_owned()]).unwrap(), ["e"]);
    let none = commits(common, "lane-2", &[]).unwrap_err();
    assert!(none.contains("holds no batch lane-2"), "{none}");
}

#[test]
fn an_integrate_repair_s_commit_is_shown_as_review_only_naming_the_repair() {
    let dir = repo("lane-review-repair");
    let common = dir.path().join(".git");
    let sha = git(&dir, &["rev-parse", "HEAD"]);
    let done =
        json!({"utc": "u", "event": "done", "detail": "main r9", "commit": sha, "repair_of": "r9"});
    put(&common, karo_text::names::POOL_LOG, &format!("{done}\n"));
    let shown = shown(&common, &dir, &[sha]).unwrap();
    assert_eq!(shown[0].repair_of.as_deref(), Some("r9"));
    let said = text("lane-1", &shown, "");
    let held = said.contains("Review only: an integrate repair's commit, answering repair r9");
    assert!(held, "{said}");
}

#[test]
fn a_check_s_commit_is_the_fix_up_the_batch_waits_on_by_its_full_name() {
    let dir = repo("lane-review-fixup");
    let common = dir.path().join(".git");
    let at = git(&dir, &["rev-parse", "HEAD"]);
    let waits = |on: &str| {
        let owed = json!({"batch": "lane-1", "review": "/b.md", "fixup": on});
        crate::log::append(&common, "u", "owed", &owed).unwrap();
        fixup_commit(&common, &dir, "lane-1", &at[..10])
    };
    assert_eq!(waits(&at), Ok(at.clone()));
    let other = "f".repeat(40);
    let refused = waits(&other).unwrap_err();
    let held = refused.contains(&format!(
        "waits on the check of its fix-up {other}, not {at}"
    ));
    assert!(held, "{refused}");
}
