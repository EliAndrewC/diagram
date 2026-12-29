// A comment-only change compiles nothing in a builder's tree (`comments.rs`): the verdict over a scratch repository (each file's
// change is read by the core crate's `comment_form/only.rs`, tested there).

use std::path::Path;

use super::super::{changed::delta, comments};
use super::fakes::{commit, git, held};

// The answer for the tree's delta against the branch `base`, as `test --reaching` asks it.
fn alone(root: &Path) -> Option<String> {
    comments::alone(root, "base", &delta(root, "test", "base").unwrap().0)
}

// Asserts CHECK_RUN_AT_LATEST_STAGE.comments_compile_nothing.
#[test]
fn the_verdict_reads_the_tree_s_delta() {
    let dir = karo_os::tempdir::TempDir::new("485-t58-comments");
    let root = dir.path();
    held(root);
    std::fs::create_dir_all(root.join("c/src")).unwrap();
    std::fs::write(root.join("c/src/lib.rs"), "fn f() {}\n").unwrap();
    std::fs::write(root.join("x.sh"), "a\n").unwrap();
    commit(root, "base");
    git(root, &["branch", "base"]);

    // nothing changed, then a doc comment, an untracked .md and a shell comment
    assert!(alone(root).is_some());
    std::fs::write(root.join("c/src/lib.rs"), "/// why\nfn f() {}\n").unwrap();
    std::fs::write(root.join("notes.md"), "words\n").unwrap();
    std::fs::write(root.join("x.sh"), "# c\na\n").unwrap();
    let why = alone(root).unwrap();
    assert!(why.contains("the 3 changed file(s)"), "{why}");

    // the files of a process decision's directory, its ident.json and refs.json among them, count as comments
    let ident = root.join("docs/process/BUILDER_SCHEDULING_POLICY");
    std::fs::create_dir_all(&ident).unwrap();
    for name in ["ident.json", "refs.json", "why.md"] {
        std::fs::write(ident.join(name), "{}\n").unwrap();
    }
    let why = alone(root).unwrap();
    assert!(why.contains("the 6 changed file(s)"), "{why}");
    // and a measurement run saved under it, its scripts too; a Rust source there is code
    let saved = ident.join("measurements/results/2026-12-19T01-00-39Z");
    std::fs::create_dir_all(&saved).unwrap();
    for name in ["commands.txt", "counts.tsv", "class.py", "probe.sh"] {
        std::fs::write(saved.join(name), "1\n").unwrap();
    }
    let why = alone(root).unwrap();
    assert!(why.contains("the 10 changed file(s)"), "{why}");
    std::fs::write(saved.join("count.rs"), "fn f() {}\n").unwrap();
    assert_eq!(alone(root), None);
    std::fs::remove_file(saved.join("count.rs")).unwrap();
    // a record no list names is a document by its place; a setting is code
    std::fs::write(root.join("docs/process/new-record.json"), "{}\n").unwrap();
    let why = alone(root).unwrap();
    std::fs::remove_file(root.join("docs/process/new-record.json")).unwrap();
    std::fs::create_dir_all(root.join(".settings")).unwrap();
    std::fs::write(root.join(".settings/knobs.json"), "{}\n").unwrap();
    assert_eq!(alone(root), None);
    for dir in ["docs", ".settings"] {
        std::fs::remove_dir_all(root.join(dir)).unwrap();
    }

    // code, past three files shortened; a file not text is code
    for (i, name) in ["a.rs", "b.rs", "d.rs"].iter().enumerate() {
        std::fs::write(root.join(name), format!("fn x{i}() {{}}\n")).unwrap();
    }
    std::fs::write(root.join("bin.dat"), [0xff_u8, 0xfe]).unwrap();
    assert_eq!(alone(root), None);
}

// Catches a light tree's deletion sent to a crate's tests, which are refused there, and one a Rust builder's tree would leave untested.
// Asserts CHECK_RUN_AT_LATEST_STAGE.comments_compile_nothing.
#[test]
fn a_deletion_compiles_nothing_in_a_light_tree_alone() {
    let dir = karo_os::tempdir::TempDir::new("s1513-deletion");
    for (name, ends) in [("light1", true), ("b1", false)] {
        let root = dir.path().join(name);
        std::fs::create_dir_all(&root).unwrap();
        held(&root);
        std::fs::write(root.join("a.rs"), "fn f() {}\n").unwrap();
        std::fs::write(root.join("b.rs"), "fn g() {}\n").unwrap();
        commit(&root, "base");
        git(&root, &["branch", "base"]);
        std::fs::remove_file(root.join("a.rs")).unwrap();
        let why = alone(&root).unwrap_or_default();
        assert_eq!(why.contains("`Deletion safe: "), ends, "{why}");
        std::fs::write(root.join("b.rs"), "fn h() {}\n").unwrap();
        assert_eq!(alone(&root), None);
    }
}

// Catches a move of research data, its bytes unchanged (S1627, 2026-12-25), or a page of the record rewritten (S154, 2026-12-25), read as
// code in a light tree, and the reason asked for a file gone beside it counting that page.
// Asserts CHECK_RUN_AT_LATEST_STAGE.comments_compile_nothing.
#[test]
fn the_research_record_moved_or_written_compiles_nothing_in_a_light_tree() {
    let dir = karo_os::tempdir::TempDir::new("s1809-move");
    let root = dir.path().join("light1");
    let works = root.join("research/sources/010-works-cited");
    std::fs::create_dir_all(works.join("a")).unwrap();
    held(&root);
    std::fs::write(works.join("1.html"), "<p>1</p>\n").unwrap();
    commit(&root, "base");
    git(&root, &["branch", "base"]);
    std::fs::rename(works.join("1.html"), works.join("a/1.html")).unwrap();
    let why = alone(&root).unwrap();
    assert!(
        why.contains("0 file(s) of the research record are written and 1 moved"),
        "{why}"
    );
    std::fs::write(works.join("a/1.html"), "<p>2</p>\n").unwrap();
    let why = alone(&root).unwrap();
    assert!(why.contains("1 file(s) are gone or only lose"), "{why}");
    std::fs::write(works.join("1.html"), "<p>3</p>\n").unwrap();
    let why = alone(&root).unwrap();
    assert!(
        why.contains("2 file(s) of the research record are written and 0 moved"),
        "{why}"
    );
    std::fs::write(root.join("a.rs"), "fn a() {}\n").unwrap();
    assert_eq!(alone(&root), None);
}
