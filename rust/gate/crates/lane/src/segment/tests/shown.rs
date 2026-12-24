// What the coordinator's watchdog reads of the status line: the line's own fields, a stage named only where it is at work.

use super::super::{format::Fields, shown_of};
use crate::watchdog::line::Shown;

#[test]
fn the_fields_are_read_as_the_line_holds_them() {
    let mut f = Fields::default();
    assert_eq!(shown_of(&f), Shown::default());
    f.count("builders", 14);
    f.count("doc", 3);
    f.count("queued", 142);
    f.set("waiting", vec!["b9".to_owned()]);
    f.set("empty", vec!["light4".to_owned(), "light6".to_owned()]);
    f.set("asking", vec!["light3".to_owned()]);
    f.set("asked", vec!["b2".to_owned()]);
    f.set("promoting_state", "checking");
    f.count("validating", 118);
    f.set("validating_state", "gate");
    f.set("validating_also", vec!["fix-up".to_owned()]);
    let mut want = Shown {
        builders: 14,
        light: 3,
        waiting: vec!["b9".to_owned()],
        asking: vec!["light3".to_owned(), "b2".to_owned()],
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
