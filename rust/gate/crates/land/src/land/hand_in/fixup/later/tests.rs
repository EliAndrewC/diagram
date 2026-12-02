//! A fix-up's later reds, read since its brief, and a tree whose shown file cannot be written (lane-74's fix-up r118).

use l7r_shared::builder_queue::repairs::Repair;
use l7r_shared::lane_wake;

use super::held;

/// Two reds appended to repair r1, one before the brief at 01:00 and one after: only the later is named; a git directory that
/// cannot hold the shown file is an error naming it.
#[test]
fn a_red_appended_before_the_brief_is_not_named_and_an_unwritable_shown_file_is_an_error() {
    let d = l7r_shared::tempdir::TempDir::new("land-fixup-later");
    let common = d.path().join("common");
    let lane = lane_wake::dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let lines = [
        r#"{"event": "owed", "batch": "b1", "repair": "r1", "utc": "2026-12-01T00:30:00Z", "appended": ["rust/old lint"]}"#,
        r#"{"event": "owed", "batch": "b1", "repair": "r1", "utc": "2026-12-01T01:30:00Z", "appended": ["rust/new lint"]}"#,
    ];
    std::fs::write(lane.join(lane_wake::FILE), lines.join("\n") + "\n").unwrap();
    let r = Repair {
        id: "r1".to_owned(),
        batch: "b1".to_owned(),
        ..Repair::default()
    };
    let git_dir = d.path().join("git");
    std::fs::create_dir_all(&git_dir).unwrap();
    let why = held(&common, &git_dir, &r, Some("2026-12-01T01:00:00Z"))
        .unwrap()
        .unwrap();
    let named = why.contains("rust/new lint") && !why.contains("rust/old lint");
    assert!(named, "{why}");
    let missing = d.path().join("no-such-dir");
    let err = held(&common, &missing, &r, None).unwrap_err();
    assert!(err.contains("no-such-dir"), "{err}");
}
