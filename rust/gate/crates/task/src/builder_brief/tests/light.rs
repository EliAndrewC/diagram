// 497 T07: a light tree's block says what the tree cannot do, and stays under the block's cap; a Rust tree's says nothing of it.

use super::{checked, env, put, world};

#[test]
fn a_light_tree_s_block_says_that_nothing_compiles_there() {
    let (dir, root) = world("brief-light");
    let mut e = env(&dir);
    let clone = crate::builder_tree::pool(&root).unwrap().clone;
    put(
        &clone,
        "specs/9001-x/tasks.md",
        "# Tasks\n\n- [ ] T01 [kind: docs/tooling] a guide\n",
    );
    e.lights = 1;
    let light = checked(&dir, &root, &e, &["T01", "9001", "fix"]);
    assert!(light.stderr.contains("a LIGHT tree"), "{}", light.stderr);
    assert!(light.stdout.contains(super::super::LIGHT_LINE));
}
