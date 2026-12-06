//! A BATCH'S FIX-UP'S PRE-WARM WARMS THE COVERAGE BUILDS TOO (468 T229): its builder runs `make crate-checks`, whose coverage build
//! compiled 20 to 38 crates cold (218-432 s, 11 fix-ups on 2026-12-05) while the pre-warm warmed the test builds alone - so its
//! handout starts `rust prewarm --since <commit> --cover`, and any other handout the pre-warm as before.

use l7r_gate_core::ci::fixtures::{commit, git, put};

use super::{common_of, env, warm_world, words};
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
    let b1 = dir.join("repo/.worktrees/b1");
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
    // no open repair entry names the batch's ref: its log is kept by the batch's own id (468 T255)
    assert!(
        fixup
            .stderr
            .contains("/prewarm-9001-1.log (L7R_PREWARM=0 for none)"),
        "{}",
        fixup.stderr
    );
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
    let b1 = dir.join("repo/.worktrees/b1");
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

/// 468 T255: a fix-up's pre-warm leaves its trace past its tree's next handouts - the pool log's `prewarm` line says whether
/// `--cover` was asked, and its log is kept by its repair id (`prewarm-<r<n>>.log`), not as `prewarm.log`, which the tree's next two
/// handouts set aside and then cut (r267's on b1, 2026-12-06T01:46Z, was gone by 02:27Z).
#[test]
fn a_fix_up_s_pre_warm_says_cover_on_its_pool_line_and_keeps_its_log_by_its_repair_id() {
    let (dir, root) = warm_world("pool-prewarm-cover-kept");
    let e = env(&dir);
    let b1 = dir.join("repo/.worktrees/b1");
    run(&words(&["take", "T01", "9001"]), &root, &e);
    run(&words(&["release", "T01", "9001"]), &root, &e);
    commit(&root, "rust/a/src/lib.rs", "//! the batch\n");
    let base = git(&root, &["rev-parse", "HEAD"]);
    let at = "refs/l7r/batch/lane-9";
    git(&root, &["update-ref", at, &base]);
    // the lane's open fix-up entry r7, handed out at that ref
    put(&common_of(&root), "l7r-lane/repairs.jsonl",
        "{\"repair\": \"r7\", \"feature\": \"9001-x\", \"tasks\": [\"T01\"], \"kind\": \"fixup\", \"ejected\": [], \"batch\": \"lane-9\", \"why\": \"fixup\", \"units\": [\"rust/a cover-run\"], \"attempt\": \"/l/lane-9-1.log\"}\n",
    );
    put(&common_of(&root), "l7r-lane/lane.jsonl",
        &format!("{{\"event\": \"batch\", \"batch\": \"lane-9\", \"changes\": [\"aaa\"]}}\n{{\"event\": \"fixup\", \"batch\": \"lane-9\", \"n\": 1, \"repair\": \"r7\", \"base\": \"{base}\", \"ref\": \"{at}\", \"carried\": [\"aaa\"]}}\n"),
    );
    let fixup = run(
        &words(&["take", "T01", "9001", &format!("at={at}")]),
        &root,
        &e,
    );
    assert_eq!(fixup.code, 0, "{}", fixup.stderr);
    let own = std::path::PathBuf::from(git(&b1, &["rev-parse", "--absolute-git-dir"]));
    let kept = own.join("prewarm-r7.log");
    assert!(
        fixup
            .stderr
            .contains(&format!("; log {} (", kept.display())),
        "{}",
        fixup.stderr
    );
    // the gate's red crate, from the entry's unit, named after `--cover`: its coverage build asked first (468 T254); the entry by
    // its id, read again as the pre-warm goes for the later reds (468 T276)
    assert_eq!(
        noted(&b1, 1),
        [format!(
            "rust prewarm --since {} --cover --repair r7 rust/a in {}",
            git(&root, &["rev-parse", "HEAD~1"]),
            b1.display()
        )]
    );
    // two ordinary handouts after it, each moving a crate: the fix-up's log stands
    for (n, task) in ["T02", "T03"].iter().enumerate() {
        run(&words(&["release", "T01", "9001"]), &root, &e);
        run(&words(&["release", "T02", "9001"]), &root, &e);
        commit(&root, "rust/a/src/lib.rs", &format!("//! after {n}\n"));
        let plain = run(&words(&["take", task, "9001"]), &root, &e);
        assert_eq!(plain.code, 0, "{}", plain.stderr);
        noted(&b1, n + 2);
    }
    assert!(kept.is_file(), "{}", kept.display());
    let lines: Vec<String> = std::fs::read_to_string(common_of(&root).join("builder-pool.log"))
        .unwrap()
        .lines()
        .filter(|l| l.contains("\"event\":\"prewarm\""))
        .map(str::to_owned)
        .collect();
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert!(
        lines[0].contains(", --cover, log prewarm-r7.log, pid "),
        "{lines:?}"
    );
    assert!(
        lines[1].contains(", no --cover, pid ") && lines[2].contains(", no --cover, pid "),
        "{lines:?}"
    );
}
