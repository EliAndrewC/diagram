// The changed-line count on the real git, whose own index it must leave alone.

use l7r_base::testkit::clone_at;

use super::{changed_lines, commit_all, git};

// A stale entry, which a plain work-tree diff would write back, leaves the clone's index as it was.
#[test]
fn the_count_of_changed_lines_leaves_the_index_as_it_was() {
    let root = clone_at("cascade-index");
    std::fs::write(root.join("c.txt"), "kept\n").unwrap();
    commit_all(&root);
    std::fs::write(root.join("a.txt"), "1\n2\n").unwrap();
    git(&root, &["add", "-A"]);
    l7r_base::tool::stale(&root.join("c.txt"));
    let index = || std::fs::read(root.join(".git/index")).unwrap();
    let before = index();
    assert_eq!(changed_lines(&root, "HEAD"), 2);
    assert!(index() == before, "the count rewrote the index");
}
