// The task's own line of tasks.md rides in its plan review's bundle.

use std::path::Path;

use super::super::super::tests::repo;
use super::super::build;
use crate::checks::scratch;

const TASKS: &str = "# Tasks\n\n- [ ] T05 the well by the lane, as the pre-filter request asks (F503/rulings-2026-11-30.md)\n- [x] T050 not this one\n- [ ] T06 the sty\n";

fn feature() -> (l7r_os::tempdir::TempDir, std::path::PathBuf) {
    let root = repo();
    let dir = root.join("specs/open/features/999-x");
    std::fs::create_dir_all(&dir).unwrap();
    for (name, text) in [
        ("plan.md", "# Plan\n"),
        ("spec.md", "# Spec\n"),
        ("request.md", "> the GM's words\n"),
    ] {
        std::fs::write(dir.join(name), text).unwrap();
    }
    l7r_gate_core::ci::fixtures::task_files(&dir, TASKS);
    (root, dir)
}

fn bundle_file(dir: &Path, key: &str, name: &str) -> (Option<String>, String) {
    let out = scratch("out");
    let under = vec![(key.to_owned(), "the section".to_owned())];
    let m = build(dir, &out, "t", &under, &[], "h").unwrap();
    let b = m.parent().unwrap();
    (
        std::fs::read_to_string(b.join(name)).ok(),
        std::fs::read_to_string(&m).unwrap(),
    )
}

#[test]
fn a_task_section_s_bundle_carries_its_line_marked_as_the_session_s() {
    let (_root, dir) = feature();
    let (text, manifest) = bundle_file(&dir, "the section of T05", "task-lines.md");
    let text = text.unwrap();
    assert!(text.contains("the session's build of the GM's words"));
    assert!(text.contains(
        "- [ ] T05 [touches: none] the well by the lane, as the pre-filter request asks"
    ));
    assert!(!text.contains("T050") && !text.contains("T06 the sty"));
    assert!(manifest.contains("`task-lines.md`"));
}

#[test]
fn a_changed_block_s_heading_names_its_task() {
    let (_root, dir) = feature();
    let (text, _) = bundle_file(&dir, "### T06 Approach (checklist part A)", "task-lines.md");
    let text = text.unwrap();
    assert!(text.contains("- [ ] T06 [touches: none] the sty") && !text.contains("T05"));
}

#[test]
fn a_block_of_no_task_gets_no_file_and_a_task_with_no_line_says_so() {
    let (_root, dir) = feature();
    assert_eq!(bundle_file(&dir, "## Notes", "task-lines.md").0, None);
    let (text, _) = bundle_file(&dir, "the section of T99", "task-lines.md");
    assert!(text.unwrap().contains("T99: no line of tasks.md names it"));
}
