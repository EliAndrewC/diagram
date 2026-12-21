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
    // 500 T09: a light tree builds no guard to run a suite on, so its CHECKS line leaves guard-messages to the landing tier
    assert!(light.stdout.contains("CHECKS, first tier only: `make builder-checks CRATE=\"<the crates you changed>\"`; guard messages, closing-checks, static, hooks-test, coverage: the landing tier's"), "{}", light.stdout);
    assert!(!light.stdout.contains("make guard-messages"));
    // r661: its SHAPE line leaves out the code half, so the longest light block, the sweep hint's, is under the cap too
    let shape = "\nSHAPE: one edit in many places (a rename, a moved path): one search for every site, every edit, one check run.\n";
    let swept = super::super::hinted(&words(&["T02", "9001", "fix"]), &root, &e, "", true);
    assert_eq!(swept.code, 0, "{}", swept.stderr);
    assert!(swept.stdout.contains(super::super::LIGHT_LINE));
    assert!(swept.stdout.contains(&format!("{shape}{HINT}")));
    let n = real_length(&swept.stdout, &dir);
    assert!(n < 2000, "{n}");
}

// 497 T72 (2026-12-20, 08:13Z to 08:59Z: 495 T55, a docs task, refused about once a minute for a Rust task above it with light1 free):
// each set of builders ranks its own work, so a light task departs from no Rust pick, nor a Rust one from a light pick; within a set
// the first still stands, and at a light count of 0 the two are one ranking.
#[test]
fn a_brief_departs_only_from_a_pick_its_own_builders_could_take() {
    let (dir, root) = world("brief-light-sets");
    let mut e = env(&dir);
    put(
        &root,
        "specs/9001-x/tasks.md",
        "# Tasks\n\n- [ ] T01 [kind: docs/tooling] a guide\n- [ ] T03 [kind: local/tooling] code\n",
    );
    put(
        &root,
        "docs/settings/builder-policy.txt",
        "9002 all note=the GM, 2026-11-28, a test's words\n",
    );
    let first = |line: &str| put(&root, "specs/9002-y/tasks.md", line);
    let refused = |e: &crate::builder_tree::Env, t: &str| {
        let r = super::run(&words(&[t, "9001", "fix"]), &root, e, "");
        assert_eq!(r.code, 2, "{}", r.stdout);
        assert!(
            r.stderr.contains("its pick is 9002 T05"),
            "{t}: {}",
            r.stderr
        );
    };
    first("- [ ] T05 [kind: local/tooling] code first\n");
    refused(&e, "T01");
    e.lights = 1;
    refused(&e, "T03");
    let light = super::run(&words(&["T01", "9001", "fix"]), &root, &e, "");
    assert_eq!(light.code, 0, "{}", light.stderr);
    assert!(!light.stderr.contains("departs"), "{}", light.stderr);
    crate::builder_tree::run(&words(&["release", "T01", "9001"]), &root, &e);
    // a light pick first: the light task is held to it, the Rust one is not
    first("- [ ] T05 [kind: docs/tooling] a guide first\n");
    refused(&e, "T01");
    let rust = super::run(&words(&["T03", "9001", "fix"]), &root, &e, "");
    assert_eq!(rust.code, 0, "{}", rust.stderr);
}
