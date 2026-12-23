// A filing in flight set aside for a hand-in and put back, its marks read and its lock had.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put, scratch};

use super::{hold, left_out, mark, DIR, LOCK};

fn read(tree: &Path, path: &str) -> String {
    std::fs::read_to_string(tree.join(path)).unwrap_or_default()
}

// Two live filings and a folded note, two live marks whose text is nowhere, a stale mark and an unreadable one: each live filing's
// box and section out of the tree while the hand-in runs, named, and put back where a filing puts them when it ends; the stale marks
// removed; a mark whose text is nowhere left alone.
#[test]
fn a_live_filing_s_text_is_set_aside_named_and_put_back() {
    let dir = scratch("task-in-flight");
    let tree = dir.path().to_path_buf();
    git(&tree, &["init", "-q"]);
    let (one, two) = (tree.join("specs/999-x"), tree.join("specs/998-y"));
    put(
        &tree,
        "specs/999-x/tasks.md",
        "- [ ] T01 a\n- [ ] T02 new\n- [ ] GM review\n",
    );
    put(&tree, "specs/999-x/plan.md", "### T02 the section\n");
    put(&tree, "specs/998-y/tasks.md", "intro\n- [ ] T05 x\nlast");
    put(
        &tree,
        "specs/998-y/plan.md",
        "# Plan\n\n### T05 its section\n",
    );
    mark(
        &tree,
        &one,
        "T02",
        "- [ ] T02 new\n",
        "### T02 the section\n",
        "",
    )
    .unwrap();
    mark(
        &tree,
        &two,
        "T05",
        "- [ ] T05 x\n",
        "### T05 its section\n",
        "",
    )
    .unwrap();
    // a folded note: out of the tree, named, and put back under its box, wherever the box now stands
    let w = tree.join("specs/996-w");
    put(
        &tree,
        "specs/996-w/tasks.md",
        "- [ ] T03 three\n      research: rendering\n      folded in: a quote\n- [ ] T04 four\n",
    );
    mark(&tree, &w, "T03", "      folded in: a quote\n", "", "T03").unwrap();
    let marks = strays(&tree, &one);
    let out = left_out(&tree).unwrap();
    let said = out.said();
    let named = said.contains("left out of the hand-in: 999-x T02's box in specs/999-x/tasks.md and its section in specs/999-x/plan.md");
    assert!(named, "{said}");
    assert!(said.contains("998-y T05's box"), "{said}");
    let note = said.contains("996-w T03's folded note in specs/996-w/tasks.md - ");
    assert!(note, "{said}");
    assert_eq!(
        read(&tree, "specs/996-w/tasks.md"),
        "- [ ] T03 three\n      research: rendering\n- [ ] T04 four\n"
    );
    put(
        &tree,
        "specs/996-w/tasks.md",
        "- [ ] T01 new above\n- [ ] T03 three\n      research: rendering\n- [ ] T04 four\n",
    );
    assert!(!said.contains("T09") && !said.contains("T07"), "{said}");
    assert_eq!(
        read(&tree, "specs/999-x/tasks.md"),
        "- [ ] T01 a\n- [ ] GM review\n"
    );
    assert!(!one.join("plan.md").exists());
    assert_eq!(read(&tree, "specs/998-y/tasks.md"), "intro\nlast");
    assert!(!marks.join("stale.json").exists() && !marks.join("unread.json").exists());
    drop(out);
    let back = "- [ ] T01 a\n- [ ] T02 new\n- [ ] GM review\n";
    assert_eq!(read(&tree, "specs/999-x/tasks.md"), back);
    assert_eq!(read(&tree, "specs/999-x/plan.md"), "### T02 the section\n");
    assert_eq!(
        read(&tree, "specs/998-y/tasks.md"),
        "intro\nlast\n- [ ] T05 x\n"
    );
    assert_eq!(
        read(&tree, "specs/998-y/plan.md"),
        "# Plan\n\n### T05 its section\n"
    );
    assert_eq!(read(&tree, "specs/996-w/tasks.md"), "- [ ] T01 new above\n- [ ] T03 three\n      research: rendering\n      folded in: a quote\n- [ ] T04 four\n");
}

// A lock that cannot be opened and a mark that cannot be written are errors naming their file.
#[test]
fn an_unopenable_lock_and_an_unwritable_mark_are_errors() {
    let dir = scratch("task-in-flight-errors");
    let tree = dir.path().to_path_buf();
    git(&tree, &["init", "-q"]);
    std::fs::create_dir_all(tree.join(".git").join(LOCK)).unwrap();
    let held = hold(&tree).expect_err("refused");
    assert!(held.contains(LOCK), "{held}");
    std::fs::write(tree.join(".git").join(DIR), "a file").unwrap();
    let marked = mark(&tree, &tree.join("specs/999-x"), "T01", "b", "s", "").unwrap_err();
    assert!(marked.contains(DIR), "{marked}");
}

// Outside git there is no lock and no mark: a hand-in's run sets nothing aside.
#[test]
fn outside_git_nothing_is_set_aside() {
    let dir = scratch("task-in-flight-no-git");
    let out = left_out(dir.path()).expect("no lock to wait for");
    assert_eq!(out.said(), "");
}

// Beside the live marks: a mark whose text is in no file, one whose spec directory holds neither file (nothing set aside), a stale
// mark and an unreadable one. Answers the marks' directory.
fn strays(tree: &Path, one: &Path) -> std::path::PathBuf {
    mark(tree, one, "T09", "- [ ] T09 gone\n", "### T09 gone\n", "").unwrap();
    mark(
        tree,
        &tree.join("specs/997-z"),
        "T07",
        "- [ ] T07\n",
        "### T07\n",
        "",
    )
    .unwrap();
    let marks = tree.join(".git").join(DIR);
    std::fs::write(
        marks.join("stale.json"),
        r#"{"pid": 4000000000, "spec": "specs/999-x"}"#,
    )
    .unwrap();
    std::fs::write(marks.join("unread.json"), "not json").unwrap();
    marks
}
