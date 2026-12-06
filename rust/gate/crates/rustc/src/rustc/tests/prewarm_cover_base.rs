//! THE COVERAGE BUILDS COUNT FROM THEIR OWN BASE (468 T239): a fix-up's `--cover` pre-warm (468 T229) counted the crates whose
//! coverage build to warm from the one base the test pre-warms advance (`prewarm-built`). Once 468 T237 let that base move, an
//! ordinary builder's pre-warm moved it past commits whose coverage builds no one warmed (builders run no coverage), so the next
//! fix-up asked a coverage build only of the crates moved since the tree's last test pre-warm. The coverage builds keep their own
//! base (`prewarm-cover-built`), advanced only where every coverage build asked ended green.

use std::path::Path;

use super::prewarm::{builds, built, git, knobs, moved_tree, since, until_calls};
use super::prewarm_slow::{Slow, SLOW_EACH};
use super::runlock::{me, stage};
use super::world_with;
use crate::rustc::prewarm::run;
use crate::rustc::runlock::RECORD;

/// `--since <commit> --cover`: a fix-up's pre-warm.
fn covered(commit: &str) -> Vec<String> {
    vec![
        "--since".to_owned(),
        commit.to_owned(),
        "--cover".to_owned(),
    ]
}

/// The commit the tree keeps as its coverage builds' warm one, empty where none is kept.
fn cover_built(root: &Path) -> String {
    std::fs::read_to_string(root.join(".git/prewarm-cover-built"))
        .unwrap_or_default()
        .trim()
        .to_owned()
}

/// The tree's record of the builds warm at a commit (468 T237), empty where none is kept.
fn jobs(root: &Path) -> String {
    std::fs::read_to_string(root.join(".git/prewarm-jobs")).unwrap_or_default()
}

/// The coverage build the pre-warm asks of `crate_dir`'s crate.
fn cover_of(root: &Path, crate_dir: &str) -> String {
    format!(
        "test --no-run --lib --quiet -j 10 --message-format=json-render-diagnostics --manifest-path {}",
        root.join(crate_dir).join("Cargo.toml").display()
    )
}

/// `rust/b`'s library changed and committed: the new HEAD.
fn move_b(root: &Path, text: &str) -> String {
    std::fs::write(root.join("rust/b/src/lib.rs"), text).unwrap();
    git(root, &["commit", "-qam", text]);
    git(root, &["rev-parse", "HEAD"])
}

#[test]
fn a_fix_up_s_coverage_builds_count_from_their_own_base_past_an_ordinary_pre_warm_s() {
    let (root, from) = moved_tree("a");
    let world = world_with(&root, "exit 0");
    let two = git(&root, &["rev-parse", "HEAD"]);
    // a fix-up's pre-warm that built everything: both bases at its commit
    assert_eq!(run(&world, &covered(&from), &knobs(60_000)).code, 0);
    assert_eq!(
        (built(&root), cover_built(&root)),
        (two.clone(), two.clone())
    );
    // then `b` moves and an ordinary builder's pre-warm warms its test build alone: the test base moves on, the coverage base stays
    let three = move_b(&root, "//! three\n");
    assert_eq!(run(&world, &since(&two), &knobs(60_000)).code, 0);
    assert_eq!(
        (built(&root), cover_built(&root)),
        (three.clone(), two.clone())
    );
    // the next fix-up's handout counts its test builds from `three`, its coverage builds from `two`: `b`'s is asked
    let before = builds(&world).len();
    let done = run(&world, &covered(&three), &knobs(60_000));
    assert_eq!(
        builds(&world)[before..],
        [cover_of(&root, "rust/b")],
        "{}",
        done.stdout
    );
    assert!(
        done.stdout.contains(&format!(
            "prewarm: 1 crate(s) whose coverage build moved since {two} (the tree's coverage base, prewarm-cover-built)\n"
        )),
        "{}",
        done.stdout
    );
    assert_eq!(cover_built(&root), three);
}

#[test]
fn with_no_coverage_base_kept_or_one_git_cannot_diff_the_coverage_builds_count_from_since() {
    let (root, from) = moved_tree("a");
    let world = world_with(&root, "exit 0");
    std::fs::write(
        root.join(".git/prewarm-cover-built"),
        format!("{}\n", "0".repeat(40)),
    )
    .unwrap();
    let done = run(&world, &covered(&from), &knobs(60_000));
    assert!(
        done.stdout.contains(&format!(
            "prewarm: 2 crate(s) whose coverage build moved since {from} (no coverage base kept that git can diff from: the test builds' base)\n"
        )),
        "{}",
        done.stdout
    );
    let asked = builds(&world)
        .into_iter()
        .filter(|b| b.contains("--lib"))
        .count();
    assert_eq!(asked, 2, "{:?}", builds(&world));
}

#[test]
fn a_pre_warm_cut_short_after_its_coverage_builds_advances_their_base_alone() {
    let (root, from) = moved_tree("b");
    let world = world_with(&root, SLOW_EACH);
    let head = git(&root, &["rev-parse", "HEAD"]);
    // a real run starts while `b`'s coverage build, the second, is in flight: it ends there, its lint passes left
    let done = std::thread::scope(|s| {
        let slow = Slow::lay_named(&world, "slow-cover");
        let going = s.spawn(|| run(&world, &covered(&from), &knobs(60_000)));
        until_calls(&world, 2);
        stage(&world.target, 4242, me().start);
        // the run noted while the coverage build is in flight, which goes on to its end
        std::thread::sleep(std::time::Duration::from_millis(150));
        drop(slow);
        going.join().unwrap()
    });
    std::fs::remove_file(world.target.join(RECORD)).unwrap();
    assert!(
        done.stdout
            .contains("0 crate(s) left to it, and 2 lint pass(es) with them"),
        "{}",
        done.stdout
    );
    assert_eq!(
        (built(&root), cover_built(&root)),
        (String::new(), head.clone())
    );
    // the record keeps the test build for the test base, the coverage build no longer needed beside its base
    assert_eq!(jobs(&root), format!("{head}\trust/b\ttest\n"));
}

#[test]
fn an_ordinary_pre_warm_that_advances_keeps_the_coverage_builds_a_cut_short_fix_up_left_warm() {
    let (root, from) = moved_tree("b");
    let world = world_with(&root, "exit 0");
    let head = git(&root, &["rev-parse", "HEAD"]);
    let kept = format!("{head}\trust/b\tcover\n");
    std::fs::write(root.join(".git/prewarm-cover-built"), format!("{from}\n")).unwrap();
    std::fs::write(root.join(".git/prewarm-jobs"), &kept).unwrap();
    assert_eq!(run(&world, &since(&from), &knobs(60_000)).code, 0);
    assert_eq!(built(&root), head);
    assert_eq!(jobs(&root), kept);
    // and the next fix-up leaves it out
    let before = builds(&world).len();
    let done = run(&world, &covered(&head), &knobs(60_000));
    assert!(
        done.stdout.contains(
            "prewarm: 1 build(s) warm at this commit from an earlier pre-warm, not asked again\n"
        ),
        "{}",
        done.stdout
    );
    assert!(builds(&world)[before..].is_empty(), "{:?}", builds(&world));
    assert_eq!((cover_built(&root), jobs(&root)), (head, String::new()));
}
