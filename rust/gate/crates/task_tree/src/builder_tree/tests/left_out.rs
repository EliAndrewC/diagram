// The task a make left out is the one the tree is held for. Catches another tree's task taken, one of several dropped, a task taken
// against a T= or F= that names another, one taken in the coordinator's or a free tree, and one taken without a word.

use super::{env, layout_world, words};
use crate::builder_tree::run;

// Asserts BUILDER_TREES_FROM_POOL.task_left_out.
#[test]
fn a_task_left_out_is_what_the_tree_is_held_for_and_nothing_where_that_is_unsettled() {
    let (dir, root) = layout_world("pool-left-out");
    let e = env(&dir);
    let take = |t: &str| run(&words(&["take", t, "9001-x"]), &root, &e);
    assert_eq!(take("T01,T02").code, 0);
    assert_eq!(take("T03").code, 0);
    let at = |name: &str| dir.join("repo/.worktrees").join(name);
    let asked = |tree: &str, t: &str, f: &str, exported: &str| {
        let r = run(&words(&["left-out", t, f, exported]), &at(tree), &e);
        assert_eq!(r.code, 0, "{}", r.stderr);
        (r.stdout, r.stderr)
    };
    let ask = |tree: &str, t: &str, f: &str| asked(tree, t, f, "");
    let took = |out: &str, said: &str| {
        let said = format!("make: took {said}, what this tree is held for\n");
        (format!("{out}\n"), said)
    };
    let both = took("9001 T01,T02", "T=T01,T02 F=9001");
    assert_eq!(ask("b1", "", ""), both);
    assert_eq!(ask("b1", "", "9001-x"), both);
    assert_eq!(ask("b2", "", ""), took("9001 T03", "T=T03 F=9001"));
    // the feature alone left out: the task given stays as it was given
    assert_eq!(ask("b1", "T02", ""), took("9001 T02", "F=9001"));
    assert_eq!(ask("b1", "feature", ""), took("9001 ", "F=9001"));
    // another task of the tree's feature, unless the caller exports another feature
    let other = took("9001 T03", "F=9001");
    assert_eq!(ask("b1", "T03", ""), other);
    assert_eq!(asked("b1", "T03", "", "9001-x"), other);
    let none = (String::new(), String::new());
    assert_eq!(asked("b1", "T03", "", "9002-y"), none);
    // a feature the tree is not held for, a free tree, the coordinator's, no repository at all
    assert_eq!(ask("b1", "", "9002"), none);
    assert_eq!(run(&words(&["release", "T03", "9001"]), &root, &e).code, 0);
    assert_eq!(ask("b2", "", ""), none);
    // a standalone task's tree has no feature to read a `T<n>` in
    assert_eq!(
        run(&words(&["take", "S5", "standalone"]), &root, &e).code,
        0
    );
    let alone = took("standalone S5", "T=S5 F=standalone");
    assert_eq!(ask("b2", "", ""), alone);
    assert_eq!(ask("b2", "T03", ""), none);
    for place in [&root, &dir.to_path_buf()] {
        let r = run(&words(&["left-out", "", ""]), place, &e);
        assert_eq!(
            (r.stdout, r.stderr, r.code),
            (none.0.clone(), none.1.clone(), 0)
        );
    }
}
