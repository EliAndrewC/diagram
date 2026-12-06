//! A BATCH'S FIX-UP'S PRE-WARM WARMS THE COVERAGE BUILDS TOO (468 T229): its builder runs `make crate-checks`, whose coverage build
//! compiled 20 to 38 crates cold (218-432 s, 11 fix-ups on 2026-12-05) while the pre-warm warmed the test builds alone - so its
//! handout starts `rust prewarm --since <commit> --cover`, and any other handout the pre-warm as before.

use l7r_gate_core::ci::fixtures::{commit, git};

use super::{env, warm_world, words};
use crate::builder_tree::run;

/// The fixture's gate wrapper's lines for `tree`, waited for until there are `n` (it runs detached).
fn noted(tree: &std::path::Path, n: usize) -> Vec<String> {
    let marker = tree.with_extension("prewarm");
    let began = std::time::Instant::now();
    let mut said = String::new();
    while said.lines().count() < n && began.elapsed().as_secs() < 60 {
        std::thread::sleep(std::time::Duration::from_millis(5));
        said = std::fs::read_to_string(&marker).unwrap_or_default();
    }
    said.lines().map(str::to_owned).collect()
}

#[test]
fn a_fix_up_s_handout_at_its_batch_warms_the_coverage_builds_and_an_ordinary_one_does_not() {
    let (dir, root) = warm_world("pool-prewarm-cover");
    let e = env(&dir);
    let b1 = dir.join("repo-b1");
    run(&words(&["take", "T01", "9001"]), &root, &e);
    let first = git(&b1, &["rev-parse", "HEAD"]);
    run(&words(&["release", "T01", "9001"]), &root, &e);
    // the batch as the lane carried it moved a crate
    commit(&root, "rust/a/src/lib.rs", "//! the batch\n");
    let batch = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/l7r/batch/9001-1", &batch]);
    let fixup = run(
        &words(&["take", "T01", "9001", "at=refs/l7r/batch/9001-1"]),
        &root,
        &e,
    );
    assert_eq!(fixup.code, 0, "{}", fixup.stderr);
    assert!(fixup.stderr.contains("builder-tree: pre-warming it in the background - the test and coverage builds of the crates moved since its cache was last warm ("), "{}", fixup.stderr);
    assert_eq!(
        noted(&b1, 1),
        [format!(
            "rust prewarm --since {first} --cover in {}",
            b1.display()
        )]
    );
    // an ordinary handout after it: the test builds alone
    run(&words(&["release", "T01", "9001"]), &root, &e);
    commit(&root, "rust/a/src/lib.rs", "//! after\n");
    let plain = run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(plain.code, 0, "{}", plain.stderr);
    assert!(
        plain.stderr.contains("the test builds of the crates moved"),
        "{}",
        plain.stderr
    );
    let lines = noted(&b1, 2);
    assert!(
        lines[1].starts_with("rust prewarm --since ") && !lines[1].contains("--cover"),
        "{lines:?}"
    );
}

/// 468 T239: a fix-up's handout at a commit its tree's test builds are already warm for still starts the pre-warm with `--cover`,
/// whose coverage builds count from their own base (`rustc/prewarm.rs`'s `prewarm-cover-built`), which no ordinary builder's run
/// advances; an ordinary handout there starts none, as before.
#[test]
fn a_fix_up_s_handout_with_its_test_builds_warm_still_starts_the_coverage_pre_warm() {
    let (dir, root) = warm_world("pool-prewarm-cover-warm");
    let e = env(&dir);
    let b1 = dir.join("repo-b1");
    run(&words(&["take", "T01", "9001"]), &root, &e);
    run(&words(&["release", "T01", "9001"]), &root, &e);
    let head = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/l7r/batch/9001-1", &head]);
    // an ordinary builder's pre-warm warmed the test builds for this commit
    let own = git(&b1, &["rev-parse", "--absolute-git-dir"]);
    std::fs::write(
        std::path::Path::new(&own).join("prewarm-built"),
        format!("{head}\n"),
    )
    .unwrap();
    let plain = run(&words(&["take", "T02", "9001"]), &root, &e);
    assert!(
        plain.stderr.contains("nothing to pre-warm"),
        "{}",
        plain.stderr
    );
    run(&words(&["release", "T02", "9001"]), &root, &e);
    let fixup = run(
        &words(&["take", "T01", "9001", "at=refs/l7r/batch/9001-1"]),
        &root,
        &e,
    );
    assert_eq!(fixup.code, 0, "{}", fixup.stderr);
    assert!(
        fixup
            .stderr
            .contains("the test and coverage builds of the crates moved"),
        "{}",
        fixup.stderr
    );
    assert_eq!(
        noted(&b1, 1),
        [format!(
            "rust prewarm --since {head} --cover in {}",
            b1.display()
        )]
    );
}
