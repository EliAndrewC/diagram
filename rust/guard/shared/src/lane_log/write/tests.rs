//! The lane's two writers (feature 461 T131, moved from the lane crate, whose own suites still read them through its re-exports).

use serde_json::json;

use super::{append, file, file_with, path, repairs, repairs_path, Entry};
use crate::tempdir::TempDir;

#[test]
fn a_take_main_line_is_written_and_an_unknown_event_or_an_unwritable_directory_refused() {
    let dir = TempDir::new("lane-write-log");
    let common = dir.path();
    assert_eq!(
        append(
            common,
            "2026-11-28T20:00:00Z",
            "take-main",
            &json!({"main": "m", "to": "t"})
        ),
        Ok(())
    );
    assert_eq!(
        crate::lane_log::lines_of(&path(common)),
        [json!({"utc": "2026-11-28T20:00:00Z", "event": "take-main", "main": "m", "to": "t"})]
    );
    let no = append(common, "now", "took-main", &json!({})).unwrap_err();
    assert!(no.contains("no event took-main (data-model.md's are start, "));
    // a file where the common directory should be: nothing can be written under it
    let blocked = dir.path().join("blocked");
    std::fs::write(&blocked, "").unwrap();
    let no = append(&blocked, "now", "start", &json!({})).unwrap_err();
    assert!(no.starts_with("lane: "), "{no}");
}

#[test]
fn a_repair_entry_takes_the_next_id_and_the_same_batch_and_changes_are_filed_once() {
    let dir = TempDir::new("lane-write-repairs");
    let common = dir.path();
    let entry = |batch: &str, ejected: &[&str]| Entry {
        feature: "461-landing-lane".to_owned(),
        tasks: vec!["T131".to_owned()],
        kind: "integrate".to_owned(),
        ejected: ejected.iter().map(|s| (*s).to_owned()).collect(),
        batch: batch.to_owned(),
        why: "main".to_owned(),
        units: vec!["rust/lib.rs".to_owned()],
        attempt: "the merge's words".to_owned(),
    };
    assert_eq!(
        file(common, "t1", &entry("b1", &["x", "y"])),
        Ok("r1".to_owned())
    );
    assert_eq!(
        file(common, "t2", &entry("b1", &["y", "x"])),
        Ok("r1".to_owned())
    );
    assert_eq!(file(common, "t3", &entry("b2", &[])), Ok("r2".to_owned()));
    let all = repairs(common);
    assert_eq!(all.len(), 2);
    assert_eq!(
        all[1],
        json!({"utc": "t3", "repair": "r2", "feature": "461-landing-lane", "tasks": ["T131"], "kind": "integrate",
            "ejected": [], "batch": "b2", "why": "main", "units": ["rust/lib.rs"], "attempt": "the merge's words"})
    );
    assert!(repairs_path(common).ends_with("l7r-lane/repairs.jsonl"));
}

/// 464 T51: an unmerged snapshot's entry carries its two ends after the entry's own keys, filed once as any other.
#[test]
fn a_repair_entry_filed_with_keys_carries_them() {
    let dir = TempDir::new("lane-write-repairs-keys");
    let common = dir.path();
    let entry = Entry {
        feature: String::new(),
        tasks: Vec::new(),
        kind: "integrate".to_owned(),
        ejected: Vec::new(),
        batch: "main-d-m".to_owned(),
        why: "main".to_owned(),
        units: vec!["a.txt".to_owned()],
        attempt: "git merge".to_owned(),
    };
    let ends = [("snapshot", "d"), ("main", "m")];
    assert_eq!(file_with(common, "t1", &entry, &ends), Ok("r1".to_owned()));
    assert_eq!(file_with(common, "t2", &entry, &ends), Ok("r1".to_owned()));
    let all = repairs(common);
    assert_eq!(all.len(), 1);
    assert_eq!(
        (&all[0]["snapshot"], &all[0]["main"]),
        (&json!("d"), &json!("m"))
    );
}
