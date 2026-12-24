// A tree's content ids on real `git` (491 D4). No description stands in for it: the subject is what git's own index and hash say of a
// file tracked, edited, untracked and deleted, which every kept result's key is made of.

use super::super::fakes::git;
use super::*;

// Asserts COVERAGE_FLOOR_FULL.clean_result_stands.
#[test]
fn a_tree_s_content_is_its_index_and_what_differs_from_it() {
    let dir = scratch("ids");
    git(&dir, &["init", "-q"]);
    std::fs::write(dir.join("a"), "1").unwrap();
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "c"]);
    let before = content_ids(&dir);
    std::fs::write(dir.join("a"), "2").unwrap();
    std::fs::write(dir.join("b"), "3").unwrap();
    let after = content_ids(&dir);
    assert!(before["a"] != after["a"] && after.contains_key("b") && !before.contains_key("b"));
    // one id for one content, edited, staged or committed; a deleted file's is empty
    git(&dir, &["add", "-A"]);
    assert_eq!(content_ids(&dir), after);
    git(&dir, &["commit", "-qm", "d"]);
    assert_eq!(content_ids(&dir), after);
    std::fs::remove_file(dir.join("a")).unwrap();
    assert_eq!(content_ids(&dir)["a"], "");
}
