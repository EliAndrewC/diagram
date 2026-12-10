//! The kind tag (477 T343): its forms read, refused, and written after a line's leading tags.

use super::{of, parse, tagged, KINDS};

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

/// Every part of a feature's tasks files read by its id's key, a task on two lines read by the tagged one.
#[test]
fn a_feature_s_lines_are_read_from_every_tasks_file_the_tagged_one_kept() {
    use crate::ci::fixtures::{put, scratch};
    let dir = scratch("change-kind-lines");
    let root = dir.path();
    put(
        root,
        "specs/477-x/tasks.md",
        "# x\n- [ ] T05 [kind: speed/map] open\n  - [ ] T9 nested\n",
    );
    put(root, "specs/477-x/tasks-done.md", "- [x] T6 done\n");
    put(root, "specs/477-x/tasks/001.md", "- [ ] T7 rolled\n");
    put(
        root,
        "specs/477-x/archive/tasks-done/001-T1-T2.md",
        "- [x] T1 untagged\n- [x] T2 [kind: docs/tooling] twice\n- [x] X3 no id\n",
    );
    put(
        root,
        "specs/477-x/archive/tasks-done/002-T1-T2.md",
        "- [x] T1 [kind: local/map] again\n- [x] T2 untagged\n",
    );
    put(root, "specs/4770-y/tasks.md", "- [ ] T8 another feature\n");
    let read = super::lines(root, "477");
    let keys: Vec<&str> = read.keys().map(String::as_str).collect();
    assert_eq!(keys, ["T1", "T2", "T5", "T6", "T7"]);
    assert_eq!(read["T1"], "- [x] T1 [kind: local/map] again");
    assert_eq!(read["T2"], "- [x] T2 [kind: docs/tooling] twice");
    assert_eq!(read["T5"], "- [ ] T05 [kind: speed/map] open");
    assert!(super::lines(root, "999").is_empty());
}

/// A carried finding: a local fix in the domain of the first task it names whose line is tagged, else the tooling's (477 T343).
#[test]
fn a_carried_finding_is_a_local_fix_in_the_domain_of_the_change_it_names() {
    use crate::ci::fixtures::{put, scratch};
    let dir = scratch("change-kind-carried");
    let root = dir.path();
    put(
        root,
        "specs/477-x/tasks.md",
        "- [ ] T4 untagged\n- [ ] T5 [kind: speed/map] x\n- [ ] T6 [kind: soon/x] bad\n",
    );
    let carried = |title: &str| super::carried(root, title).written();
    assert_eq!(
        carried("a slip (edge, on abc, 477 T5; lane-9)"),
        "local/map"
    );
    assert_eq!(
        carried("a slip (477 T4, 477 T6: then 477 T05)"),
        "local/map"
    );
    assert_eq!(carried("a slip (477 T4)"), "local/tooling");
    assert_eq!(
        carried("a slip (477 T99, 4770 T5, 477 Tx, 477 T)"),
        "local/tooling"
    );
    assert_eq!(carried("a slip"), "local/tooling");
}
