// The module root's own tests, and the names of the worlds (`karo_gate_review_worlds`) its modules' tests read by `super::tests`.

use std::path::PathBuf;

use serde_json::json;

use super::*;

pub(super) use karo_gate_review_worlds::*;

#[test]
fn the_helpers_read_as_python_did() {
    assert_eq!(py_path("./a/./b/"), PathBuf::from("a/b"));
    assert_eq!(py_path(""), PathBuf::from("."));
    assert_eq!(py_path("."), PathBuf::from("."));
    let d = dir("helpers");
    put(&d, "o.json", "{\"a\": 1}");
    put(&d, "l.json", "[1]");
    put(&d, "bad.json", "{");
    assert_eq!(read_object(Some(&d.join("o.json")))["a"], json!(1));
    assert!(read_object(Some(&d.join("l.json"))).is_empty());
    assert!(read_object(Some(&d.join("bad.json"))).is_empty());
    assert!(read_object(Some(&d.join("none.json"))).is_empty());
    assert!(read_object(None).is_empty());
    assert!((as_float(Some(&json!(2.5))) - 2.5).abs() < 1e-9);
    assert!((as_float(Some(&json!(true))) - 1.0).abs() < 1e-9);
    assert!((as_float(Some(&json!(" 3 "))) - 3.0).abs() < 1e-9);
    assert!(as_float(Some(&json!("x"))).abs() < 1e-9);
    assert!(as_float(None).abs() < 1e-9);
    assert_eq!(int_of(-2.5), -2);
    assert_eq!(local_time(0.0, "%Y").len(), 4);
    assert_eq!(
        iso_seconds(Some(&json!("1970-01-01T00:01:00Z"))),
        Some(60.0)
    );
    assert_eq!(iso_seconds(Some(&json!(5))), None);
    assert_eq!(iso_seconds(None), None);
    write_json(&d.join("w.json"), &json!({"k": [1, 2.0]})).unwrap();
    assert_eq!(
        std::fs::read_to_string(d.join("w.json")).unwrap(),
        "{\n \"k\": [\n  1,\n  2.0\n ]\n}\n"
    );
    let _in_memory = karo_os::testkit::git::elsewhere();
    assert!(git(&d, &["rev-parse", "HEAD"]).is_none());
    assert!(gitdir(&d).is_none());
    assert!(top_of(&d).is_none() && top_of(&d.join("o.json")).is_none());
    let r = bare("git");
    assert_eq!(gitdir(&r), Some(r.join(".git")));
    assert!(now() > 1.0e9);
}

// The review state is the clone's - its verdicts, clock, pairing and event log - so a linked worktree of it (a builder's pool tree, the
// landing worktree) reads it from the COMMON git directory, not the tree's own.
#[test]
fn a_linked_worktree_finds_the_clones_git_dir() {
    let r = bare("gitdir-linked");
    let wt = linked_files(&r);
    assert_eq!(gitdir(&wt), Some(r.join(".git")));
    std::fs::create_dir_all(wt.join("sub")).unwrap();
    assert_eq!(top_of(&wt.join("sub")), Some(wt));
}
