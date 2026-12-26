// The hit geometry at its edges; the copies, regions, layer and clip themselves are held by the page writer's cases (`page/held.rs`).
//
// Research: the hit geometry's tests - NONE: fixtures and assertions, deciding nothing about a building

use super::{open, part_of, widen, wrap};
use crate::tags::{ClsTag, Key};

#[test]
fn a_group_opens_with_its_slug_and_its_escaped_key() {
    assert_eq!(
        open("karo's house", true),
        "<g class=\"f f-karo-s-house planted\" data-k=\"karo&#x27;s house\">"
    );
    assert_eq!(widen("bund"), Some((8.0, 12.0, 6.0)));
    assert_eq!(widen("well"), None);
    assert_eq!(
        part_of("<g class=\"f x\"", &["k".to_owned()])
            .unwrap_err()
            .message,
        "substring not found"
    );
    let planted = ClsTag::Key(Key {
        name: "copse".into(),
        planted: true,
    });
    assert!(wrap("<rect/>", &planted)
        .unwrap()
        .starts_with("<g class=\"f f-copse planted\""));
    assert_eq!(wrap("<rect/>", &ClsTag::Unruled).unwrap(), "<rect/>");
}

// The geometry of a mark that carries an id: a pattern that takes `d="a"` out of `id="a"` gives the copy of a path a second `d`, and the
// copy of a line a `d` it never had.
#[test]
fn a_copy_takes_no_d_out_of_an_id() {
    let copies = super::hit_copies(
        "<path id=\"p\" d=\"M0,0L5,5\" stroke=\"#000\"/><line x1=\"0\" y1=\"0\" x2=\"9\" y2=\"9\" data-id=\"a\" grid=\"x\"/>",
        super::HIT_DEFAULT,
    )
    .unwrap();
    assert_eq!(
        copies,
        "<path d=\"M0,0L5,5\" fill=\"none\" class=\"hit\" style=\"pointer-events: stroke; stroke-width: 6.0px\"/>\
         <line x1=\"0\" y1=\"0\" x2=\"9\" y2=\"9\" fill=\"none\" class=\"hit\" style=\"pointer-events: stroke; stroke-width: 6.0px\"/>"
    );
}
