// A hold's growth where git could not read the tree. The grown holds a brief asks for are `task_brief`'s `tree_tests/grow.rs`.

use std::path::Path;

// Asserts REPAIR_TREE_AT_ITS_REF.grown_for_joined_change.
#[test]
fn unmerged_paths_git_could_not_read_refuse_the_growth() {
    use crate::builder_tree::grow::unmerged_refusal;
    let tree = Path::new("/t");
    assert_eq!(
        unmerged_refusal(Ok(Vec::new()), tree, "9001 T01", "9001 T01,T02"),
        None
    );
    assert_eq!(
        unmerged_refusal(
            Err("\n  unread".to_owned()),
            tree,
            "9001 T01",
            "9001 T01,T02"
        ),
        Some("builder-tree: refused - /t cannot grow to 9001 T01,T02:\n  unread\n".to_owned())
    );
}
