// The depiction replay over a scratch history of pop-up edits.

use serde_json::{json, Value};

use super::cli;
use crate::record::testkit::WELL;
use karo_gate_core::ci::fixtures::put;
use karo_os::tempdir::TempDir;

fn git(root: &std::path::Path, args: &[&str]) {
    let said = karo_os::testkit::git::run(&root.to_string_lossy(), args);
    assert!(said.ok(), "{args:?}: {}", said.err);
}

fn commit(root: &std::path::Path, msg: &str) {
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", msg]);
}

// A repository in memory whose one commit holds a pop-up.
fn record(tag: &str) -> TempDir {
    let root = crate::checks::scratch(tag);
    git(&root, &["init", "-q"]);
    put(&root, WELL, "Name: Well\nAbout: A well in the yard.\nEntry: research/questions/0094-trade.html\nDepiction: Drawn round.\nDrawing: research/questions/0094-trade.drawing.html\n");
    commit(&root, "the record");
    root
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn edits_are_counted_under_both_rules_and_recorded() {
    let root = record("depiction-replay");
    put(&root, WELL, "Name: Well\nAbout: Changed about.\nEntry: research/questions/0094-trade.html\nDepiction: Drawn round.\nDrawing: research/questions/0094-trade.drawing.html\n");
    commit(&root, "about only");
    put(&root, WELL, "Name: Well\nAbout: Changed about.\nEntry: research/questions/0094-trade.html\nDepiction: Drawn square.\nDrawing: research/questions/0094-trade.drawing.html\n");
    put(
        &root,
        "map-data/interactive/assets/modals/hamlet/new.md",
        "Name: New\nAbout: x\n",
    );
    put(
        &root,
        "map-data/interactive/assets/modals/hamlet/notes.txt",
        "x",
    );
    commit(&root, "depiction");
    put(&root, WELL, "Name: Well\nAbout: Changed about.\nEntry: research/questions/0094-trade.html\nDepiction: Drawn square.\nDrawing: research/questions/0094-trade.drawing.html\n\n");
    commit(&root, "no tag moved");
    let r = cli(&args(&["--since", "2000-01-01"]), &root);
    assert_eq!(r.code, 0);
    let got: Value = serde_json::from_str(&r.stdout).unwrap();
    assert_eq!(got["edits to existing pop-ups"], json!(2));
    assert_eq!(got["owed modal-depiction, amendment 1"], json!(2));
    assert_eq!(got["owed modal-depiction, amendment 6"], json!(1));
    assert_eq!(got["About-only edits (owed before, not now)"], json!(1));
}

// The replay written into a record under its key, over the record's own history; apart from the test above, whose replays are slow enough.
#[test]
fn a_replay_is_recorded_under_its_key_and_a_record_it_cannot_write_is_refused() {
    let root = record("depiction-record");
    let rec = root.join("rec.json");
    std::fs::write(
        &rec,
        json!({"k": {"note": "kept"}, "x": "\u{e9}"}).to_string(),
    )
    .unwrap();
    let path = rec.to_string_lossy().into_owned();
    assert_eq!(cli(&args(&["--record", &path]), &root).code, 2);
    assert_eq!(
        cli(&args(&["--record", &path, "--key", "k"]), &root).code,
        0
    );
    assert_eq!(
        cli(&args(&["--record", &path, "--key", "fresh"]), &root).code,
        0
    );
    let saved: Value = serde_json::from_str(&std::fs::read_to_string(&rec).unwrap()).unwrap();
    assert!(
        saved["k"]["note"] == json!("kept")
            && saved["fresh"]["value"]["since"] == json!("2026-10-05")
    );
    assert_eq!(
        cli(&args(&["--record", &path, "--key", "x"]), &root).code,
        1
    );
    std::fs::write(&rec, "[]").unwrap();
    assert_eq!(
        cli(&args(&["--record", &path, "--key", "k"]), &root).code,
        1
    );
    assert_eq!(
        cli(&args(&["--record", "/no/such.json", "--key", "k"]), &root).code,
        1
    );
    assert_eq!(cli(&args(&["--bogus"]), &root).code, 2);
}

#[test]
fn a_record_that_cannot_be_read_or_written() {
    let root = record("depiction-replay-record");
    let rec = root.join("rec.json");
    std::fs::write(&rec, "not json").unwrap();
    let path = rec.to_string_lossy().into_owned();
    assert_eq!(
        cli(&args(&["--record", &path, "--key", "k"]), &root).code,
        1
    );
    std::fs::write(&rec, "{}").unwrap();
    std::fs::set_permissions(&rec, std::os::unix::fs::PermissionsExt::from_mode(0o444)).unwrap();
    assert_eq!(
        cli(&args(&["--record", &path, "--key", "k"]), &root).code,
        1
    );
}

// Catches a replay that ends at the map data's move, or that takes the move for an edit of every pop-up.
#[test]
fn an_edit_is_counted_on_both_sides_of_the_map_data_s_move() {
    let root = crate::record::testkit::record("depiction-replay-moved");
    let since = |root: &std::path::Path| {
        let said = cli(&args(&["--since", "2000-01-01"]), root);
        let got: Value = serde_json::from_str(&said.stdout).unwrap();
        got["edits to existing pop-ups"].clone()
    };
    assert_eq!(since(&root), json!(0));
    let text = std::fs::read_to_string(root.join(WELL)).unwrap();
    crate::record::testkit::before_the_move(&root);
    let old = karo_text::data_dir::other(WELL).unwrap();
    put(
        &root,
        &old,
        &text.replace("Depiction: ", "Depiction: Once. "),
    );
    karo_gate_core::ci::fixtures::commit_all(&root, "before");
    crate::record::testkit::move_map_data(&root);
    assert_eq!(since(&root), json!(1));
    put(
        &root,
        WELL,
        &text.replace("Depiction: ", "Depiction: Twice. "),
    );
    karo_gate_core::ci::fixtures::commit_all(&root, "after");
    assert_eq!(since(&root), json!(2));
}
