// A red that an open task or a recorded ruling names is placed.

use l7r_os::tempdir::TempDir;

use super::{by, names, placings};

// A tree whose feature 9501 holds open task T01 naming check-3479, a ticked T02 naming check-3470, a ruling on
// `ask:check-3479-frozen` and an unruled ask on `ask:check-3477-red`.
fn tree(t: &TempDir) -> std::path::PathBuf {
    let d = t.path().join("specs/open/features/9501-lane-followups");
    std::fs::create_dir_all(&d).unwrap();
    let tasks = "# Tasks\n\n- [ ] T01 promotion's hooks-changed reds check-3479 do not reproduce\n      research: none\n\
                 - [x] T02 check-3470's red placed\n";
    std::fs::write(d.join("tasks.md"), tasks).unwrap();
    let ruled = r#"{"trigger": "ask:check-3479-frozen", "kind": "ask", "ruling": "process-fault"}"#;
    let unruled = r#"{"trigger": "ask:check-3477-red", "kind": "ask", "ruling": " "}"#;
    std::fs::write(d.join("arbiter.jsonl"), format!("{ruled}\n{unruled}\n")).unwrap();
    t.path().to_path_buf()
}

// Asserts COORDINATOR_KEPT_AWAKE.lane_stall_said.
#[test]
fn a_snapshot_is_named_whole_never_inside_a_longer_id() {
    assert!(names("ask:check-3479-frozen", "check-3479"));
    assert!(names("reds check-3479 (l7r-gate.sh case 1)", "check-3479"));
    assert!(names("check-3479", "check-3479"));
    assert!(!names("check-34790's red", "check-3479"));
    assert!(!names("xcheck-3479", "check-3479"));
    assert!(!names("nothing here", "check-3479"));
}

// Catches a red said again though a standalone task, or a ruling filed with them, names it.
// Asserts COORDINATOR_KEPT_AWAKE.lane_stall_said.
#[test]
fn a_standalone_task_and_a_ruling_filed_with_them_place_a_red() {
    let t = TempDir::new("lane-watchdog-placed-alone");
    let home = t.path().join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&home).unwrap();
    let task =
        "---\nid: S7\ntitle: check-3481's red does not come again\ntype: Lane\n---\n\ntext\n";
    std::fs::write(home.join("S7.md"), task).unwrap();
    let ruled = r#"{"trigger": "ask:check-3482-frozen", "kind": "ask", "ruling": "accept"}"#;
    std::fs::write(home.join("arbiter.jsonl"), ruled).unwrap();
    let found = placings(t.path());
    assert!(by(&found, "check-3481").is_some_and(|p| p.starts_with("- [ ] S7")));
    assert_eq!(by(&found, "check-3482"), Some("ask:check-3482-frozen"));
}

// Asserts COORDINATOR_KEPT_AWAKE.lane_stall_said.
#[test]
fn the_open_tasks_and_the_recorded_rulings_place_a_red_and_nothing_else_does() {
    let t = TempDir::new("lane-watchdog-placed");
    let found = placings(&tree(&t));
    assert_eq!(found.len(), 2, "{found:?}");
    // the open task and the ruling both name check-3479; the first found places it
    assert!(by(&found, "check-3479").is_some_and(|p| p.starts_with("- [ ] T01")));
    let ruling_only: Vec<String> = found
        .iter()
        .filter(|p| p.starts_with("ask:"))
        .cloned()
        .collect();
    assert_eq!(
        by(&ruling_only, "check-3479"),
        Some("ask:check-3479-frozen")
    );
    // a ticked task and an unruled ask place nothing
    assert_eq!(by(&found, "check-3470"), None);
    assert_eq!(by(&found, "check-3477"), None);
    // an id the tier's line did not give is never placed, even by a text holding `?`
    assert_eq!(by(&["- [ ] T09 why? ".to_owned()], "?"), None);
    // a tree with no specs places nothing
    let empty = TempDir::new("lane-watchdog-placed-empty");
    assert!(placings(empty.path()).is_empty());
}
