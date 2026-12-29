use std::cell::RefCell;
use std::rc::Rc;

use karo_gate_core::ci::fixtures::{git, put};

use super::Edits;

// Catches a directory left at its old place, a neighbor whose name opens with a directory's taken out with it, and an index written
// again for each directory: the commands that write it are one read, one edit and one tree, however many paths move.
#[test]
fn a_tree_is_edited_by_one_write_of_the_index_however_many_directories_move() {
    let (_dir, root) = crate::held::repo("tree-edit");
    for f in [
        "old/a/1.md",
        "old/a/2.md",
        "old/b/1.md",
        "old/a-c/1.md",
        "keep.md",
    ] {
        put(&root, f, f);
    }
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "before"]);
    let was = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["rm", "-r", "-q", "old/a", "old/b"]);
    put(&root, "new/a/1.md", "moved");
    put(&root, "new/b/1.md", "moved too");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "after"]);
    let now = git(&root, &["rev-parse", "HEAD"]);

    let asked = Rc::new(RefCell::new(Vec::new()));
    let before = karo_os::spawn::answering(None);
    let (seen, held) = (Rc::clone(&asked), before.clone());
    karo_os::spawn::answering(Some(Rc::new(move |cmd, input| {
        // `git -C <tree> <what> ...`
        let what = cmd.get_args().nth(2).unwrap_or_default();
        seen.borrow_mut().push(what.to_string_lossy().into_owned());
        held.as_ref().and_then(|h| h(cmd, input))
    })));
    let mut edits = Edits::default();
    edits
        .out_of(&root, &was, &["old/a", "old/b", "new/a", "new/b"])
        .unwrap();
    let put_in = edits.put_from(&root, &now, &["new/a", "new/b"]).unwrap();
    let text = |path: &str, text: &str| ("100644".to_owned(), path.to_owned(), text.to_owned());
    edits
        .put_texts(&root, &[text("x.md", "x\n"), text("y.md", "y\n")])
        .unwrap();
    edits.out("keep.md");
    let made = edits.made(&root, &was).unwrap();
    karo_os::spawn::answering(before);

    assert_eq!(put_in, ["new/a/1.md", "new/b/1.md"]);
    let listed = git(&root, &["ls-tree", "-r", "--name-only", &made]);
    // the fixture's own files stay
    let own = |f: &&str| !f.starts_with("rust/") && !f.starts_with("specs/");
    let files: Vec<&str> = listed.lines().filter(own).collect();
    assert_eq!(
        files,
        ["new/a/1.md", "new/b/1.md", "old/a-c/1.md", "x.md", "y.md"]
    );
    assert_eq!(git(&root, &["show", &format!("{made}:y.md")]), "y");
    assert_eq!(
        git(&root, &["show", &format!("{made}:new/a/1.md")]),
        "moved"
    );
    let want = [
        "ls-tree",
        "ls-tree",
        "hash-object",
        "hash-object",
        "read-tree",
        "update-index",
        "write-tree",
    ];
    assert_eq!(*asked.borrow(), want);
}

// Catches a whole tree taken out where no path is named, and a git that failed taken for a tree with nothing in it.
#[test]
fn no_path_is_no_edit_and_a_git_that_fails_is_an_error() {
    let (_dir, root) = crate::held::repo("tree-edit-none");
    let tree = git(&root, &["rev-parse", "HEAD^{tree}"]);
    let mut edits = Edits::default();
    edits.out_of(&root, "HEAD", &[]).unwrap();
    edits.put_texts(&root, &[]).unwrap();
    assert_eq!(edits.made(&root, "HEAD").unwrap(), tree);
    let why = edits.out_of(&root, "nowhere", &["a"]).unwrap_err();
    let failed = why.starts_with("git ls-tree ") && why.contains(" failed: ");
    assert!(failed, "{why}");
}
