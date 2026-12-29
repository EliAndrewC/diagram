// What a tree read once says of itself, held to what git says of its files.

use std::collections::BTreeSet;

use karo_gate_core::ci::fixtures::{git, held_repo, put};

use super::read_rows;

// Would catch a tree read once judged as holding other work than its files show: a file edited, one deleted, one new and staged, one new in a
// new directory; and one with no reading handed on taken for a tree with no change.
#[test]
fn the_rows_of_a_tree_read_once_name_what_its_status_names() {
    let root = held_repo("held-rows");
    for path in ["a.rs", "b.rs", "c.rs"] {
        put(&root, path, "one\n");
    }
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the base"]);
    put(&root, "a.rs", "two\n");
    std::fs::remove_file(root.join("b.rs")).unwrap();
    put(&root, "new.rs", "new\n");
    put(&root, "dir/new.rs", "new\n");
    assert_eq!(read_rows(&root), None);
    let named = |rows: &str| -> BTreeSet<String> {
        rows.split_terminator('\0').map(str::to_owned).collect()
    };
    let status = git(&root, &["status", "--porcelain", "-z", "-uall"]);
    git(&root, &["add", "-A"]);
    let read = format!("{} {}", git(&root, &["write-tree"]), root.display());
    let rows = karo_base::untracked::given(&read, || read_rows(&root)).unwrap();
    // the fixture trims what git prints, the first row's leading space with it
    assert_eq!(named(&rows), named(&format!(" {}", status.trim_start())));
}
