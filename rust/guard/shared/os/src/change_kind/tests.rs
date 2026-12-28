// The kind tag: its forms read, refused, and written after a line's leading tags; and each kind's follow limits.

use super::{follow, of, parse, tagged, KINDS};

#[test]
fn the_forms_parse_with_their_other_words_and_others_are_refused() {
    let t = parse("local/tooling").unwrap();
    assert_eq!((t.kind.word, t.domain), ("local", "tooling"));
    assert_eq!(t.written(), "local/tooling");
    let t = parse(" Local Fix / Map Engine ").unwrap();
    assert_eq!(t.written(), "local/map");
    assert_eq!(parse("perf/tools").unwrap().written(), "speed/tooling");
    assert_eq!(
        parse("new mechanism/map").unwrap().written(),
        "mechanism/map"
    );
    assert_eq!(
        parse("measurement/process").unwrap().written(),
        "docs/tooling"
    );
    assert_eq!(
        parse("structure/engine").unwrap().written(),
        "structural/map"
    );
    for bad in ["", "local", "huge/tooling", "local/website", "/"] {
        let why = parse(bad).unwrap_err();
        let named = why.contains("names no kind and domain: give KIND=<kind>/<domain>");
        assert!(named, "{bad}: {why}");
    }
}

#[test]
fn a_line_is_read_and_written() {
    assert_eq!(of("[bugfix] a slip"), None);
    assert_eq!(
        of("[bugfix] [kind: speed/tooling] x")
            .unwrap()
            .unwrap()
            .written(),
        "speed/tooling"
    );
    assert!(of("[kind: soon/x] y").unwrap().is_err());
    assert!(of("[kind: local/map y")
        .unwrap()
        .unwrap_err()
        .contains("no closing"));
    let t = parse("docs/map").unwrap();
    assert_eq!(
        tagged("[blocking] [bugfix] a slip", &t),
        "[blocking] [bugfix] [kind: docs/map] a slip"
    );
    assert_eq!(tagged("a slip", &t), "[kind: docs/map] a slip");
    assert_eq!(tagged("[bugfix]", &t), "[bugfix] [kind: docs/map]");
    assert_eq!(tagged("[x]y z", &t), "[kind: docs/map] [x]y z");
}

#[test]
fn every_kind_has_its_expected_rate_and_a_local_fix_the_lowest() {
    let local = KINDS.iter().find(|k| k.word == "local").unwrap();
    let structural = KINDS.iter().find(|k| k.word == "structural").unwrap();
    assert!(KINDS
        .iter()
        .all(|k| k.expected >= local.expected && !k.what.is_empty() && !k.trend.is_empty()));
    assert!(KINDS.iter().all(|k| k.expected <= structural.expected));
}

// A tagged line takes its kind's follow limits; an untagged line, a tag that does not read or no line takes the default.
#[test]
fn a_task_s_kind_sets_its_follow_limits_and_no_kind_takes_the_default() {
    let d = (2, 10);
    assert_eq!(
        follow(Some("- [ ] T5 [kind: structural/tooling] x"), d),
        (3, 12)
    );
    assert_eq!(
        follow(Some("- [ ] T5 [bugfix] [kind: fix/map] x"), d),
        (1, 2)
    );
    assert_eq!(follow(Some("- [ ] T5 untagged"), d), d);
    assert_eq!(follow(Some("- [ ] T5 [kind: soon/x] bad"), d), d);
    assert_eq!(follow(None, d), d);
    // a kind expected to shake out more follows at least as deep and as far
    for a in &KINDS {
        for b in KINDS.iter().filter(|b| b.expected > a.expected) {
            assert!(b.follow_depth >= a.follow_depth && b.follow_cap >= a.follow_cap);
        }
        assert!(a.follow_depth > 0 && a.follow_cap > 0);
    }
}

// Would catch a kind tag that a title only quotes taken for its own, by which a filing was refused, and a title's own passed over.
#[test]
fn a_title_s_own_tag_stands_among_its_leading_ones() {
    for own in [
        "[bugfix] [kind: local/map] x",
        "[kind: no end",
        "[kind: a/b]x",
    ] {
        assert!(super::carried(own), "{own}");
    }
    for none in ["x [kind: local/map] y", "[bugfix] a [kind: no end", "x"] {
        assert!(!super::carried(none), "{none}");
    }
}
