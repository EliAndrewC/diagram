//! What a filing says it WROTE (477 T132, 484 T62): the tier review's carry commits that alone on the coordinator's tree's HEAD
//! (`lane`'s `review/own.rs`), so a change a filing made and did not name is left there uncommitted, the case 468 T117 exists for.

use std::collections::BTreeMap;

use l7r_gate_core::ci::fixtures::{put, scratch};

use super::super::wrote::{moved, records, Moved};
use super::{quick_repo, words};
use crate::tests::env_of;

/// 477 T132: a kept filing names each file and the exact text it put there (the tier review's carry commits those alone); a filing
/// quick refuses, withdrawn, names none, nor does a call refused before anything is written. 484 T62: the refused one still names
/// what its archive step moved, which it keeps.
#[test]
fn a_kept_filing_names_the_text_it_wrote_and_a_refused_one_none() {
    let (_dir, root) = quick_repo("task-add-wrote");
    let d = root.join("specs/9001-x");
    let (refused, none) =
        super::super::cli_wrote_with(&words(&["9001"]), &root, "cite FR-404 bare", &env_of(&[]));
    assert_eq!(
        (refused.code, none.inserted.len()),
        (2, 0),
        "{}",
        refused.stderr
    );
    assert!(
        none.moved.iter().any(|m| m.path == d.join("tasks.md")),
        "{none:?}"
    );
    let (kept, wrote) =
        super::super::cli_wrote_with(&words(&["9001"]), &root, "a clean line", &env_of(&[]));
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    // the ticked box went out at the refused filing: nothing left to move
    assert_eq!(wrote.moved, []);
    let paths: Vec<_> = wrote.inserted.iter().map(|(p, _)| p.clone()).collect();
    assert_eq!(paths, [d.join("tasks.md"), d.join("plan.md")]);
    for (path, text) in &wrote.inserted {
        assert!(std::fs::read_to_string(path)
            .unwrap()
            .contains(text.as_str()));
        assert!(text.contains("T10"), "{text}");
    }
    let boxed = &wrote.inserted[0].1;
    assert!(boxed.starts_with("- [ ] T10 a clean line\n"), "{boxed}");
    let (usage, nothing) = super::super::cli_wrote(&[], &root, "");
    assert_eq!(
        (usage.code, nothing),
        (2, super::super::wrote::Wrote::default())
    );
}

/// RED FIRST (484 T62; lane-345's tier review, finding f417 on 4aa1b11cb5): a filing's first step archives the finished text (484
/// T59) - the ticked T09 out of tasks.md into tasks-done.md - and the filing named only its own box and section, so the carry would
/// leave that move uncommitted. Old code: tasks-done.md named nowhere in what the filing says it wrote (1 failed of 2).
#[test]
fn a_kept_filing_names_what_its_archive_step_moved() {
    let (_dir, root) = quick_repo("task-add-wrote-archived");
    let d = root.join("specs/9001-x");
    let (kept, wrote) =
        super::super::cli_wrote_with(&words(&["9001"]), &root, "a clean line", &env_of(&[]));
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    let tasks = wrote
        .moved
        .iter()
        .find(|m| m.path == d.join("tasks.md"))
        .unwrap();
    let before = tasks.before.as_deref().unwrap_or_default();
    let after = tasks.after.as_deref().unwrap_or_default();
    assert!(
        before.contains("- [x] T09 done") && !after.contains("T09"),
        "{tasks:?}"
    );
    // its own box is not in the move: the move is the step's, before the filing wrote
    assert!(!after.contains("T10"), "{after}");
    let done = wrote
        .moved
        .iter()
        .find(|m| m.path == d.join("tasks-done.md"))
        .unwrap();
    let done = done.after.as_deref().unwrap_or_default();
    assert!(done.contains("- [x] T09 done"), "{done}");
}

/// The records read under the parts' directory too, and a record the step removed (a flat tail folded into parts) named gone.
#[test]
fn the_records_walk_the_parts_and_a_removed_one_is_named_gone() {
    let d = scratch("task-add-wrote-records");
    put(&d, "tasks.md", "- [ ] T01 a\n");
    put(&d, "archive/tasks-done/001-T01-T02.md", "- [x] T02 b\n");
    let read = records(&d);
    let names: Vec<_> = read
        .keys()
        .map(|p| p.strip_prefix(&*d).unwrap().to_owned())
        .collect();
    assert_eq!(
        names,
        [
            std::path::PathBuf::from("archive/tasks-done/001-T01-T02.md"),
            "tasks.md".into()
        ]
    );
    let after = BTreeMap::from([
        (d.join("new.md"), "n\n".to_owned()),
        (d.join("tasks.md"), "- [ ] T01 a\n".to_owned()),
    ]);
    let gone = d.join("archive/tasks-done/001-T01-T02.md");
    assert_eq!(
        moved(read, after),
        [
            Moved {
                path: gone,
                before: Some("- [x] T02 b\n".to_owned()),
                after: None
            },
            Moved {
                path: d.join("new.md"),
                before: None,
                after: Some("n\n".to_owned())
            },
        ]
    );
}
