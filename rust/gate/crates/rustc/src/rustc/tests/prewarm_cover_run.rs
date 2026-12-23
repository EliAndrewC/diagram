// A FIX-UP'S COVERAGE PRE-WARM GOES ON PAST ITS BUILDER'S TEST RUN, THE GATE'S RED CRATES FIRST (468 T254): 468 T229's `--cover`
// pre-warm warmed 0 coverage builds in 2 of 2 fix-ups - the builder's first `rust-test` or `lint-fix`, 2 to 3 min after the
// handout, ended it with its coverage builds still queued behind 34 or 35 test builds, and a test or lint run never builds them
// (`docs/process/POOL_TREE_PREWARMED/measurements/2026-12-05/468-t235-fixup-cover-prewarm/results.md`). A coverage build has its own cover
// directory, so a test or lint run takes the test builds and lint passes from the pre-warm and the coverage builds go on until a coverage
// run starts; and the red crates named after `--cover` have their coverage builds asked before anything else.

use std::path::Path;

use serde_json::json;

use super::prewarm::{builds, git, knobs, moved_tree, until_calls};
use super::prewarm_slow::{Slow, SLOW, SLOW_EACH};
use super::runlock::me;
use super::world_with;
use crate::rustc::prewarm::run;
use crate::rustc::runlock::RECORD;

// `--since <commit> --cover [<red crate> ...]`: a fix-up's pre-warm.
fn covered(commit: &str, red: &[&str]) -> Vec<String> {
    let mut words = vec![
        "--since".to_owned(),
        commit.to_owned(),
        "--cover".to_owned(),
    ];
    words.extend(red.iter().map(|r| (*r).to_owned()));
    words
}

// A run of the checks in the tree whose `rust <cmd>` is at work: one live member of the tree's record (this process).
fn staged(dir: &Path, cmd: &str) {
    std::fs::write(
        dir.join(RECORD),
        json!({"members": [{"token": "staged", "pid": me().pid, "start": me().start, "run": {"pid": 4242, "start": 7},
            "run_what": "make crate-checks", "cmd": cmd, "t": 0.0}]})
        .to_string(),
    )
    .unwrap();
}

// The test build the pre-warm asks of `crate_dir`'s crate.
fn test_of(root: &Path, crate_dir: &str) -> String {
    format!(
        "test --no-run --quiet --message-format=json-render-diagnostics --manifest-path {}",
        root.join(crate_dir).join("Cargo.toml").display()
    )
}

// The coverage build the pre-warm asks of `crate_dir`'s crate.
fn cover_of(root: &Path, crate_dir: &str) -> String {
    format!(
        "test --no-run --lib --quiet --message-format=json-render-diagnostics --manifest-path {}",
        root.join(crate_dir).join("Cargo.toml").display()
    )
}

fn file(root: &Path, name: &str) -> String {
    std::fs::read_to_string(root.join(".git").join(name))
        .unwrap_or_default()
        .trim()
        .to_owned()
}

#[test]
fn a_test_run_takes_the_test_builds_and_lint_and_the_coverage_builds_go_on() {
    let (root, from) = moved_tree("a");
    let world = world_with(&root, SLOW);
    let head = git(&root, &["rev-parse", "HEAD"]);
    let done = std::thread::scope(|s| {
        let slow = Slow::lay(&world);
        let going = s.spawn(|| run(&world, &covered(&from, &[]), &knobs(60_000)));
        // the builder's `make rust-test` starts while `a`'s test build is in flight
        until_calls(&world, 1);
        staged(&world.target, "test");
        std::thread::sleep(std::time::Duration::from_millis(150));
        drop(slow);
        going.join().unwrap()
    });
    std::fs::remove_file(world.target.join(RECORD)).unwrap();
    let said = &done.stdout;
    assert_eq!(done.code, 0);
    assert!(said.contains("prewarm: a run of the checks started in this tree and has the test builds and lint passes from here - 1 crate(s) left to it, and 4 lint pass(es) with them; its 2 coverage build(s) go on until a coverage run starts\n"), "{said}");
    assert_eq!(
        builds(&world),
        [
            test_of(&root, "rust/a"),
            cover_of(&root, "rust/a"),
            cover_of(&root, "rust/b")
        ],
        "{said}"
    );
    assert!(
        said.contains("prewarm: rust/b - its coverage build is warm ("),
        "{said}"
    );
    // the coverage builds all ended green: their base advances; the test builds' does not, `b`'s left to the run
    assert_eq!(
        (
            file(&root, "prewarm-built"),
            file(&root, "prewarm-cover-built")
        ),
        (String::new(), head)
    );
}

#[test]
fn a_coverage_run_that_starts_ends_it_once_the_coverage_build_in_flight_is_done() {
    let (root, from) = moved_tree("a");
    let world = world_with(&root, SLOW_EACH);
    let done = std::thread::scope(|s| {
        let held = Slow::lay(&world);
        let slow = Slow::lay_named(&world, "slow-cover");
        let going = s.spawn(|| run(&world, &covered(&from, &[]), &knobs(60_000)));
        until_calls(&world, 1);
        staged(&world.target, "lint");
        // `a`'s test build, held until the lint run is noted, ends: its coverage build is asked next, and held
        drop(held);
        // `a`'s coverage build in flight when the run's `rust cover` step starts
        until_calls(&world, 2);
        staged(&world.target, "cover");
        std::thread::sleep(std::time::Duration::from_millis(150));
        drop(slow);
        going.join().unwrap()
    });
    std::fs::remove_file(world.target.join(RECORD)).unwrap();
    let said = &done.stdout;
    assert!(said.contains("prewarm: a coverage run started in this tree and has the coverage builds from here - 0 crate(s) left to it, and 1 coverage build(s) with them\n"), "{said}");
    assert_eq!(
        builds(&world),
        [test_of(&root, "rust/a"), cover_of(&root, "rust/a")],
        "{said}"
    );
    assert_eq!(file(&root, "prewarm-cover-built"), "");
}

#[test]
fn the_gate_s_red_crates_coverage_builds_are_asked_first_moved_or_not() {
    // `b` moved and `a` did not: the gate found `a` red, so its coverage build comes first all the same
    let (root, from) = moved_tree("b");
    let world = world_with(&root, "exit 0");
    let done = run(&world, &covered(&from, &["rust/a"]), &knobs(60_000));
    let said = &done.stdout;
    assert_eq!(done.code, 0, "{said}");
    assert!(
        said.contains(
            "prewarm: the gate's red crate(s) rust/a - their coverage build(s) asked first\n"
        ),
        "{said}"
    );
    assert_eq!(
        builds(&world),
        [
            cover_of(&root, "rust/a"),
            test_of(&root, "rust/b"),
            cover_of(&root, "rust/b")
        ],
        "{said}"
    );
    // a red crate that also moved is asked once, first; one the workspace does not hold is passed over
    let (root, from) = moved_tree("a");
    let world = world_with(&root, "exit 0");
    let done = run(
        &world,
        &covered(&from, &["rust/b", "rust/gone"]),
        &knobs(60_000),
    );
    let said = &done.stdout;
    assert!(
        said.contains(
            "prewarm: the gate's red crate(s) rust/b - their coverage build(s) asked first\n"
        ),
        "{said}"
    );
    assert_eq!(
        builds(&world),
        [
            cover_of(&root, "rust/b"),
            test_of(&root, "rust/a"),
            test_of(&root, "rust/b"),
            cover_of(&root, "rust/a")
        ],
        "{said}"
    );
}
