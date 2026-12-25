// A page's readings kept in its own file, and what a dispatch on it is given.

use serde_json::json;

use super::{readings_path, take_readings, READINGS};
use crate::checks::handle::{close, handle};
use crate::checks::store::save_state;
use crate::checks::{load, save};
use l7r_os::tempdir::TempDir;

const UNIT: &str = "quote-check|q:0105";

// Would catch a reading left in the state, one lost where two calls each add to a page, one kept twice, and a dispatch given another
// page's lists. The first state is an earlier build's, which keeps every page's in one file.
#[test]
fn a_pages_readings_stand_in_its_own_file() {
    let held = TempDir::new("readings-moved");
    let path = held.path().join("checks-open.json");
    let mut state = json!({"rounds": {UNIT: 1}, "seen": {UNIT: ["a"], "quote-check|q:0106": ["z"]},
        "own_edits": {"record-format|q:0105": ["An edit."]}, "notes_read": {UNIT: ["*"]}, "dispatches": {}});
    save_state(&path, &mut state, 0.0).unwrap();
    assert_eq!(load(&path), json!({"rounds": {UNIT: 1}, "dispatches": {}}));
    // a later call adds one and repeats one
    let mut later = json!({"seen": {UNIT: ["b", "a"]}, "own_edits": {UNIT: ["Mine."]}});
    save_state(&path, &mut later, 0.0).unwrap();
    assert_eq!(
        load(&readings_path(&path, "q:0105")),
        json!({"seen": {UNIT: ["a", "b"]}, "notes_read": {UNIT: ["*"]},
            "own_edits": {"record-format|q:0105": ["An edit."], UNIT: ["Mine."]}})
    );
    let mut asked = json!({"seen": {UNIT: ["c"]}});
    take_readings(
        &path,
        &mut asked,
        &["q:0105".to_owned(), "q:none".to_owned()],
    );
    assert_eq!(asked["seen"], json!({UNIT: ["c", "a", "b"]}));
    assert_eq!(
        asked["own_edits"]["record-format|q:0105"],
        json!(["An edit."])
    );
    assert_eq!(asked["notes_read"], json!({UNIT: ["*"]}));
}

// Would catch a page's file written again by a dispatch that added nothing to it: an exchanged file is a new one.
#[test]
fn a_page_with_nothing_new_is_not_written() {
    use std::os::unix::fs::MetadataExt as _;
    let held = TempDir::new("readings-same");
    let path = held.path().join("checks-open.json");
    save_state(&path, &mut json!({"seen": {UNIT: ["a"]}}), 0.0).unwrap();
    let file = readings_path(&path, "q:0105");
    // held open, so that its inode is not given to a new file
    let kept = std::fs::File::open(&file).unwrap();
    let mut state = json!({});
    take_readings(&path, &mut state, &["q:0105".to_owned()]);
    save_state(&path, &mut state, 0.0).unwrap();
    assert_eq!(
        std::fs::metadata(&file).unwrap().ino(),
        kept.metadata().unwrap().ino()
    );
    assert_eq!(load(&path), json!({"dispatches": {}}));
}

// Would catch a reading lost where its page's file cannot be written.
#[test]
fn a_reading_that_cannot_be_filed_stays_in_the_state() {
    let held = TempDir::new("readings-unwritable");
    let path = held.path().join("checks-open.json");
    std::fs::write(
        held.path().join(READINGS),
        "a file where the directory goes",
    )
    .unwrap();
    save_state(&path, &mut json!({"seen": {UNIT: ["a"]}}), 0.0).unwrap();
    assert_eq!(load(&path)["seen"], json!({UNIT: ["a"]}));
}

// Would catch a dispatch judged without what its page's file holds. The page's new sentence is another check's edit, so the second
// reading is a first look and is not counted; with that file gone it is.
#[test]
fn a_dispatch_reads_its_pages_file() {
    l7r_os::log::quiet();
    let root = l7r_os::testkit::memory_clone_at("readings");
    let manifest = root.join("MANIFEST.md");
    std::fs::write(&manifest, "unit: quote-check:0105.drawing#bath abc\n").unwrap();
    let state = || load(&root.join(".git/checks-open.json"));
    std::fs::create_dir_all(root.join("research/questions")).unwrap();
    let page = root.join("research/questions/0105-x.html");
    std::fs::write(&page, "<p>One fact.</p>").unwrap();
    let prompt = format!("Read {}", manifest.display());
    let sent = |tid: &str| {
        let ask = json!({"cwd": root, "tool_name": "Agent", "tool_use_id": tid, "tool_input": {"subagent_type": "quote-check", "prompt": prompt}});
        assert_eq!(handle("dispatch", &ask, Some(1000.0)), "");
        state()["dispatches"][tid]["counted"].clone()
    };
    assert_eq!(sent("t1"), json!([UNIT]));
    let launched = json!({"cwd": root, "tool_name": "Agent", "tool_use_id": "t1", "tool_input": {}, "tool_response": {"status": "async_launched", "agentId": "ag1"}});
    assert_eq!(handle("launched", &launched, Some(1000.0)), "");
    assert_eq!(
        close(&root, "q:0105", "the test ends it", 1000.0, "ag1").0,
        0
    );
    let file = root.join(".git/check-readings/q%3a;0105.json");
    let mut kept = load(&file);
    assert_eq!(kept["seen"][UNIT].as_array().unwrap().len(), 1);
    assert!(state().get("seen").is_none());
    kept["own_edits"] = json!({"record-format|q:0105": ["A second fact."]});
    save(&file, &kept).unwrap();
    std::fs::write(&page, "<p>One fact.</p><p>A second fact.</p>").unwrap();
    assert_eq!(sent("t2"), json!([]));
    std::fs::remove_file(&file).unwrap();
    let mut open = state();
    open["dispatches"] = json!({});
    save(&root.join(".git/checks-open.json"), &open).unwrap();
    assert_eq!(sent("t3"), json!([UNIT]));
}
