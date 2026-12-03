//! The pool's hold for the GM's go (468 T130): its words read, set beside what stands, lifted by name or whole, a damaged file
//! holding nothing.
// GUARD_EDIT_OK: feature 468 T130 - the pool's hold's tests

use std::os::unix::fs::{MetadataExt, PermissionsExt};

use super::*;
use crate::tempdir::TempDir;

#[test]
fn the_tasks_are_read_with_their_feature() {
    assert_eq!(
        parse("468 T108 T109, 451-x T3a").unwrap(),
        vec!["468 T108", "468 T109", "451 T3a"]
    );
    assert!(parse("T108").unwrap_err().contains("TASKS=\"468 T108\""));
    assert!(parse("468 bogus").unwrap_err().contains("bogus is neither"));
    assert!(parse("468 T").unwrap_err().contains("T is neither"));
    assert!(parse("468 T1ab").is_err());
    assert!(parse("468 T1A").is_err());
    assert!(parse("468").unwrap_err().contains("no task named"));
    assert!(parse("  ").is_err());
    // 468 T135: a feature before several tasks, and the pair joined by a colon, both read; a bad word's refusal shows the forms
    assert_eq!(
        parse("463 T032 T033").unwrap(),
        parse("463:T032 463:T033").unwrap()
    );
    assert_eq!(parse("463:T032 T033").unwrap(), ["463 T032", "463 T033"]);
    assert!(parse("463:bogus")
        .unwrap_err()
        .contains("TASKS=\"468 T108 T109 451 T3\""));
    assert!(parse(":T1").is_err());
}

#[test]
fn a_hold_is_set_beside_what_stands_and_lifted_by_name_or_whole() {
    let dir = TempDir::new("pool-hold");
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    assert!(read(&common).is_empty());
    assert!(clear(&common, &[]).is_empty());
    let n = |s: &str| parse(s).unwrap();
    set(
        &common,
        &n("468 T108 T109"),
        "the GM's go",
        "2026-12-03T11:00:00Z",
    )
    .unwrap();
    set(
        &common,
        &n("468 T109 451 T3"),
        "a later word",
        "2026-12-03T12:00:00Z",
    )
    .unwrap();
    let held = read(&common);
    let names: Vec<&str> = held.iter().map(|h| h.name.as_str()).collect();
    assert_eq!(names, ["468 T108", "468 T109", "451 T3"]);
    assert_eq!(holding(&held, "468 T109").unwrap().reason, "a later word");
    assert_eq!(
        holding(&held, "468 T108").unwrap().utc,
        "2026-12-03T11:00:00Z"
    );
    assert!(holding(&held, "468 T1").is_none());
    assert_eq!(clear(&common, &n("468 T109")), ["468 T109"]);
    assert!(clear(&common, &n("468 T7")).is_empty());
    assert_eq!(clear(&common, &[]), ["468 T108", "451 T3"]);
    assert!(!path(&common).exists());
    // an empty hold over a missing file writes nothing; a directory in the file's place is an error said
    write(&common, &[]).unwrap();
    std::fs::create_dir_all(path(&common).join("x")).unwrap();
    assert!(write(&common, &[]).is_err());
    assert!(set(&common, &n("468 T1"), "the GM's go", "t").is_err());
}

#[test]
fn a_damaged_file_holds_nothing() {
    let dir = TempDir::new("pool-hold-damaged");
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    std::fs::write(path(&common), "{not json").unwrap();
    assert!(read(&common).is_empty());
    std::fs::write(
        path(&common),
        r#"{"tasks": [{"reason": "no name"}, {"name": "468 T1"}]}"#,
    )
    .unwrap();
    assert_eq!(
        read(&common),
        [Held {
            name: "468 T1".to_owned(),
            reason: String::new(),
            utc: String::new()
        }]
    );
    // a write that fails lifts nothing
    std::fs::remove_file(path(&common)).unwrap();
    set(&common, &parse("468 T1").unwrap(), "the GM's go", "t").unwrap();
    let ro = std::fs::Permissions::from_mode(0o555);
    std::fs::set_permissions(&common, ro).unwrap();
    let lifted = clear(&common, &[]);
    std::fs::set_permissions(&common, std::fs::Permissions::from_mode(0o755)).unwrap();
    // root ignores a directory's mode, so the failing write is not reached there
    let root = std::fs::metadata("/proc/self").is_ok_and(|m| m.uid() == 0);
    assert!(lifted.is_empty() || root);
}
