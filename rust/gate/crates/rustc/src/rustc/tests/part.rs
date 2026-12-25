// A filtered run's own green, and the whole run that a green part leaves to the coverage run after it (`kept/part.rs`).

use super::reach::part_of;
use super::side::{built, two_binaries};
use super::*;
use crate::Reply;

fn words(of: &[&str]) -> Vec<String> {
    of.iter().map(|w| (*w).to_owned()).collect()
}

// The command line's `test` over `world`'s tree and fake cargo, `more` its words after the crate, and the calls it made.
fn ran(root: &Path, world: &World, fresh: bool, more: &[&str]) -> (Reply, Vec<String>) {
    let here = || World {
        cargo: world.cargo.clone(),
        path_dir: world.path_dir.clone(),
        target: world.target.clone(),
        no_reuse: fresh,
        ..part_of(root)(Vec::new())
    };
    let before = calls(world).len();
    let taker = super::runlock::taker(std::process::id().into(), 60_000);
    let args = words(&[&["test", "--crate", "rust/a"][..], more].concat());
    let done = crate::rustc::checks(&args, "test", &here, &taker);
    let mut made = calls(world).split_off(before);
    made.retain(|c| c != "--version");
    (done, made)
}

fn kept(root: &Path, name: &str) -> bool {
    root.join(".git/rust-checks").join(name).exists()
}

// A second filtered run over an unchanged tree: without a green of its own it would ask cargo for the crate's build and run its tests
// again.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.filtered_green_kept.
#[test]
fn a_filtered_run_again_on_unmoved_code_builds_and_runs_nothing() {
    let (root, world) = built("part");
    let (first, made) = ran(&root, &world, false, &["--only", "carry phase"]);
    assert_eq!(first.code, 0, "{}", first.stderr);
    assert_eq!(made.len(), 3, "{made:?}");
    // the same words in another order are the same part
    let (again, made) = ran(&root, &world, false, &["--only", "phase carry"]);
    assert_eq!((again.code, made), (0, vec![]), "{}", again.stdout);
    assert!(
        again.stdout.contains(
            "rust-checks: test ONLY \"phase carry\" unchanged on rust/a - its last green result stands (kept "
        ),
        "{}",
        again.stdout
    );
    // another filter, a fresh run and an edit each run
    let (_, made) = ran(&root, &world, false, &["--only", "carry"]);
    assert_eq!(made.len(), 3, "{made:?}");
    let (_, made) = ran(&root, &world, true, &["--only", "carry"]);
    assert!(!made.is_empty());
    std::fs::write(root.join("rust/a/src/lib.rs"), "pub fn f() {}\n").unwrap();
    let (_, made) = ran(&root, &world, false, &["--only", "carry phase"]);
    assert_eq!(made.len(), 3, "{made:?}");
    assert!(!kept(&root, "test-a") && !kept(&root, "binary-a"));
}

// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.filtered_green_kept.
#[test]
fn a_red_filtered_run_keeps_nothing() {
    let (root, world) = built("part-red");
    fakes::binary(&world.target.join("a-lib"), "red", |_| fakes::says(101, ""));
    for _ in 0..2 {
        let (done, made) = ran(&root, &world, false, &["--only", "carry"]);
        assert_eq!(done.code, 1);
        assert!(!made.is_empty());
    }
    assert!(!kept(&root, "part-a") && !kept(&root, "parted-a"));
}

// Outside a repository no key can be read, so a green part keeps nothing and runs again.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.filtered_green_kept.
#[test]
fn a_green_part_outside_a_repository_is_kept_nowhere() {
    let (root, ..) = two_crates();
    let _none = fakes::outside();
    let world = fakes::world_of(&root, binary_cargo);
    for _ in 0..2 {
        let (done, made) = ran(&root, &world, false, &["--only", "carry"]);
        assert_eq!(done.code, 0, "{}", done.stderr);
        assert!(!made.is_empty());
    }
    assert!(!kept(&root, "part-a") && !kept(&root, "parted-a"));
}

// `make rust-test ONLY=` green, then `make builder-checks` on the same code: the whole run is the coverage run's, which runs every
// test, so nothing builds or runs here and no green of the crate is kept.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.whole_left_to_coverage.
#[test]
fn a_green_part_leaves_the_whole_run_to_the_coverage_after_it() {
    let (root, world) = built("part-cover");
    let (_, made) = ran(&root, &world, false, &["--only", "carry"]);
    assert_eq!(made.len(), 3, "{made:?}");
    let (left, made) = ran(&root, &world, false, &["--cover-next"]);
    assert_eq!((left.code, made), (0, vec![]), "{}", left.stderr);
    assert!(left.stdout.contains("rust-checks: test on rust/a left to the coverage run after it, which runs every test of it - a filtered run was green on this code (kept "), "{}", left.stdout);
    assert!(
        left.stdout
            .ends_with("rust-checks: test clean on 0 crate(s)\n"),
        "{}",
        left.stdout
    );
    assert!(!kept(&root, "test-a"));
    // with no coverage after it the whole crate runs
    let (_, made) = ran(&root, &world, false, &[]);
    assert_eq!(made.len(), 3, "{made:?}");
}

// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.whole_left_to_coverage.
#[test]
fn the_whole_crate_runs_before_its_coverage_where_no_part_answers_for_this_code() {
    // no filtered run at all
    let (root, world) = built("part-none");
    let (_, made) = ran(&root, &world, false, &["--cover-next"]);
    assert_eq!(made.len(), 3, "{made:?}");
    // a fresh run
    let (root, world) = built("part-fresh");
    ran(&root, &world, false, &["--only", "carry"]);
    let (_, made) = ran(&root, &world, true, &["--cover-next"]);
    assert!(!made.is_empty());
    // the code edited since
    let (root, world) = built("part-edit");
    ran(&root, &world, false, &["--only", "carry"]);
    std::fs::write(root.join("rust/a/src/lib.rs"), "pub fn f() {}\n").unwrap();
    let (_, made) = ran(&root, &world, false, &["--cover-next"]);
    assert_eq!(made.len(), 3, "{made:?}");
    // a crate with an integration test, which no coverage run runs
    let (root, world) = built("part-it");
    std::fs::create_dir_all(root.join("rust/a/tests")).unwrap();
    std::fs::write(root.join("rust/a/tests/it.rs"), "\n").unwrap();
    ran(&root, &world, false, &["--only", "carry"]);
    let (_, made) = ran(&root, &world, false, &["--cover-next"]);
    assert_eq!(made.len(), 3, "{made:?}");
}

#[test]
fn the_coverage_flag_is_a_test_run_s_alone() {
    let (root, _) = built("part-words");
    let world = fakes::world_of(&root, two_binaries);
    for cmd in ["lint", "cover", "check"] {
        assert_eq!(dispatch(&world, &words(&[cmd, "--cover-next"])).code, 2);
    }
    assert!(parse(&words(&["test", "--cover-next"])).is_some());
}
