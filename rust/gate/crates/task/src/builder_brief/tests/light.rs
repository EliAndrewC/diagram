// 497 T07: a light tree's block says what the tree cannot do, and stays under the block's cap; a Rust tree's says nothing of it.

use super::{checked, env, put, real_length, words, world, HINT};

#[test]
fn a_light_tree_s_block_says_that_nothing_compiles_there() {
    let (dir, root) = world("brief-light");
    let mut e = env(&dir);
    let clone = crate::builder_tree::pool(&root).unwrap().clone;
    put(
        &clone,
        "specs/9001-x/tasks.md",
        "# Tasks\n\n- [ ] T01 [kind: docs/tooling] a guide\n- [ ] T02 [kind: docs/tooling] a rename\n",
    );
    e.lights = 2;
    let light = checked(&dir, &root, &e, &["T01", "9001", "fix"]);
    assert!(light.stderr.contains("a LIGHT tree"), "{}", light.stderr);
    assert!(light.stdout.contains(super::super::LIGHT_LINE));
    // r661: its SHAPE line leaves out the code half, so the longest light block, the sweep hint's, is under the cap too
    let shape = "\nSHAPE: one edit in many places (a rename, a moved path): one search for every site, every edit, one check run.\n";
    let swept = super::super::hinted(&words(&["T02", "9001", "fix"]), &root, &e, "", true);
    assert_eq!(swept.code, 0, "{}", swept.stderr);
    assert!(swept.stdout.contains(super::super::LIGHT_LINE));
    assert!(swept.stdout.contains(&format!("{shape}{HINT}")));
    let n = real_length(&swept.stdout, &dir);
    assert!(n < 2000, "{n}");
}
