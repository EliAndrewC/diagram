// What the coordinator's watchdog reads of the line (511 T21): the line's own fields, a stage named only where it is at work.

use l7r_gate_core::ci::fixtures::repo;
use serde_json::json;

use super::super::{format::Fields, shown, shown_of};
use super::{lines, AT, BATCH_AT};
use crate::watchdog::line::Shown;

#[test]
fn the_fields_are_read_as_the_line_holds_them() {
    let mut f = Fields::default();
    assert_eq!(shown_of(&f), Shown::default());
    f.count("builders", 14);
    f.count("doc", 3);
    f.count("queued", 142);
    f.set("empty", vec!["light4".to_owned(), "light6".to_owned()]);
    f.set("promoting_state", "checking");
    f.count("validating", 118);
    f.set("validating_state", "gate");
    f.set("validating_also", vec!["fix-up".to_owned()]);
    let mut want = Shown {
        builders: 14,
        light: 3,
        empty: vec!["light4".to_owned(), "light6".to_owned()],
        queued: 142,
        promoting: Some("checking".to_owned()),
        validating: Some("gate + fix-up".to_owned()),
    };
    assert_eq!(shown_of(&f), want);
    for resting in ["stuck", "stopped"] {
        f.set("promoting_state", resting);
        want.promoting = None;
        assert_eq!(shown_of(&f), want, "{resting}");
    }
}

#[test]
fn a_clone_s_open_snapshot_and_batch_are_shown_at_work() {
    let dir = repo("lane-segment-shown");
    let rows = [
        json!({"utc": BATCH_AT, "event": "batch", "batch": "lane-1", "changes": ["aaaaaaa1"]}),
        json!({"utc": AT, "event": "snapshot", "tier": "check", "id": "check-1", "snapshot": "s", "develop": "d", "changes": []}),
    ];
    lines(dir.path(), &rows);
    let got = shown(&dir.path().join(".git"));
    assert_eq!(got.promoting.as_deref(), Some("checking"));
    assert_eq!(got.validating.as_deref(), Some("gate"));
}
