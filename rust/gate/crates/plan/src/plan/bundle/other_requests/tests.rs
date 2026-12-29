// A block or task line citing another feature's request brings that request into the bundle.

use std::path::Path;

use super::super::super::tests::repo;
use super::super::build;
use crate::checks::scratch;

const TASKS: &str = "# Tasks\n\n- [ ] T05 the GM's four cuts (2026-12-12, 998 request.md): wait on the reply\n- [ ] T06 the sty\n";

fn features() -> (karo_os::tempdir::TempDir, std::path::PathBuf) {
    let root = repo();
    let dir = root.join("specs/open/features/999-x");
    std::fs::create_dir_all(&dir).unwrap();
    for (name, text) in [
        ("plan.md", "# Plan\n"),
        ("spec.md", "# Spec\n"),
        ("request.md", "> our own GM's words\n"),
    ] {
        std::fs::write(dir.join(name), text).unwrap();
    }
    karo_gate_core::ci::fixtures::task_files(&dir, TASKS);
    let other = root.join("specs/open/features/998-other");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(
        other.join("request.md"),
        "> cut the fixed timer, the GM in 998\n",
    )
    .unwrap();
    (root, dir)
}

// The bundle for one block (`key`, `body`): (its `request-998.md`, if written; its MANIFEST).
fn bundle(dir: &Path, key: &str, body: &str) -> (Option<String>, String) {
    let out = scratch("out");
    let under = vec![(key.to_owned(), body.to_owned())];
    let m = build(dir, &out, "t", &under, &[], "h").unwrap();
    let b = m.parent().unwrap();
    (
        std::fs::read_to_string(b.join("request-998.md")).ok(),
        std::fs::read_to_string(&m).unwrap(),
    )
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.cited_request_in_bundle.
#[test]
fn a_task_line_citing_another_feature_s_request_brings_it_in() {
    let (_root, dir) = features();
    let (text, manifest) = bundle(&dir, "the section of T05", "the section");
    let text = text.unwrap();
    let words = "> cut the fixed timer, the GM in 998";
    assert!(text.contains(words), "{text}");
    assert!(text.contains("specs/open/features/998-other/request.md"),);
    assert!(manifest.contains("`request-998.md`"), "{manifest}");
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.cited_request_in_bundle.
#[test]
fn a_block_citing_it_by_possessive_or_path_brings_it_in() {
    let (_root, dir) = features();
    for body in [
        "G: the GM's approval (998's request.md, 2026-12-12)",
        "as specs/open/features/998-other/request.md says",
        "the GM's words (998 request)",
    ] {
        let (text, _) = bundle(&dir, "## Notes", body);
        assert!(text.is_some(), "{body}");
    }
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.cited_request_in_bundle.
#[test]
fn our_own_request_and_an_uncited_one_bring_in_nothing() {
    let (_root, dir) = features();
    for body in ["999 request.md", "998 requests nothing here", "the section"] {
        let (text, manifest) = bundle(&dir, "## Notes", body);
        assert_eq!(text, None, "{body}");
        assert!(!manifest.contains("request-9"), "{manifest}");
    }
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.cited_request_in_bundle.
#[test]
fn a_cited_feature_with_no_directory_is_said_in_the_manifest() {
    let (_root, dir) = features();
    let (text, manifest) = bundle(&dir, "## Notes", "the GM (997 request.md)");
    assert_eq!(text, None);
    assert!(manifest.contains("997"), "{manifest}");
}

// A cited feature in the new specs layout is found there, by number or by its new path, and named by where it stands.
// Asserts PLAN_REVIEWED_BEFORE_TICK.cited_request_in_bundle.
#[test]
fn a_cited_feature_in_the_new_layout_is_brought_in() {
    let (root, dir) = features();
    let moved = root.join("specs/closed/features/998-other");
    std::fs::create_dir_all(moved.parent().unwrap()).unwrap();
    std::fs::rename(root.join("specs/open/features/998-other"), &moved).unwrap();
    for body in [
        "the GM (998 request.md)",
        "as specs/closed/features/998-other/request.md says",
    ] {
        let (text, _) = bundle(&dir, "## Notes", body);
        let text = text.unwrap();
        assert!(text.contains("(specs/closed/features/998-other/request.md)"));
    }
}
