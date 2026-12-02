//! A check passed stays passed across its fix-up (feature 468 T19, `across.rs`): a crate green at the red attempt is not run again
//! at the fix-up's attempt where the lane says the fix keeps that check, and no green is kept for the fixed code.

use super::kept::{binary_world, test_runs};
use super::*;

/// `world` told `vars`, its target and calls kept.
fn told(world: Held<World>, vars: &[(&str, &str)]) -> Held<World> {
    world.map(|w| World {
        root: l7r_shared::env::Rooted::with(w.root.path().to_path_buf(), vars),
        ..w
    })
}

/// Both crates' sources and their test binary moved, as a lint fix moves them: every key moves, so a plain run runs both.
fn fixed(root: &Path, world: &World, tag: &str) {
    std::fs::write(root.join("rust/a/src/lib.rs"), format!("//! {tag}\n")).unwrap();
    std::fs::write(root.join("rust/b/src/lib.rs"), format!("//! {tag}\n")).unwrap();
    test_binary(&world.target.join("exe"), tag);
}

const ACROSS: &str = "L7R_KEPT_ACROSS";
const ATTEMPT: &str = "L7R_LANE_ATTEMPT";

/// RED FIRST (468 T19): before it, the fix-up's attempt ran both crates' tests again, their keys moved by the fix.
#[test]
fn a_crate_green_at_the_red_attempt_is_kept_across_its_fix_up_and_its_next_run_runs_it() {
    let (root, world) = binary_world();
    let world = told(world, &[(ATTEMPT, "lane-1-1")]);
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    assert_eq!(test_runs(&world), 2);
    fixed(&root, &world, "the lint fix");
    let world = told(
        world,
        &[
            (ATTEMPT, "lane-1-2"),
            (ACROSS, "abc1234567 lane-1-1 test,cover"),
        ],
    );
    let kept = answer(&world, "test", &[], false);
    assert_eq!(kept.code, 0);
    assert_eq!(test_runs(&world), 2, "nothing run: {}", kept.stdout);
    assert!(kept.stdout.contains(
        "rust-checks: test kept across fix-up abc1234567 on rust/a - green at attempt lane-1-1, not run again"
    ));
    assert!(kept
        .stdout
        .contains("test kept across fix-up abc1234567 on rust/b"));
    // no green kept for the fixed code: the next landing's run, told nothing, runs both
    let world = told(world, &[]);
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    assert_eq!(test_runs(&world), 4);
}

/// A check the fix-up keeps not, a red attempt the crate was not marked green at, a fresh run and a filtered one all run as before.
#[test]
fn a_check_the_fix_up_does_not_keep_or_another_attempt_s_mark_runs_as_before() {
    let (root, world) = binary_world();
    let world = told(world, &[(ATTEMPT, "lane-1-1")]);
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    fixed(&root, &world, "one");
    let world = told(world, &[(ACROSS, "abc1234567 lane-1-1 cover")]);
    assert!(!answer(&world, "test", &[], false)
        .stdout
        .contains("kept across"));
    assert_eq!(test_runs(&world), 4);
    fixed(&root, &world, "two");
    let world = told(world, &[(ACROSS, "abc1234567 lane-9-1 test")]);
    assert!(!answer(&world, "test", &[], false)
        .stdout
        .contains("kept across"));
    assert_eq!(test_runs(&world), 6);
    // told nothing whole: no attempt, so no mark; a value short of its three words keeps nothing
    fixed(&root, &world, "three");
    let world = told(world, &[(ACROSS, "abc1234567 lane-1-1")]);
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    assert_eq!(test_runs(&world), 8);
    let world = told(world, &[(ATTEMPT, "lane-2-1")]);
    fixed(&root, &world, "four");
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    fixed(&root, &world, "five");
    let across = [(ACROSS, "abc1234567 lane-2-1 test")];
    let fresh = told(world, &across).map(|w| World {
        no_reuse: true,
        ..w
    });
    assert!(!answer(&fresh, "test", &[], false)
        .stdout
        .contains("kept across"));
    let only = told(fresh, &across).map(|w| World {
        no_reuse: false,
        only: vec!["x".to_owned()],
        ..w
    });
    assert!(!answer(&only, "test", &[], false)
        .stdout
        .contains("kept across"));
}

/// `git` in `root`, as the test's own committer; its output.
fn git(root: &Path, words: &[&str]) -> String {
    let done = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(words)
        .output()
        .unwrap();
    assert!(done.status.success(), "{words:?}: {done:?}");
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

/// RED FIRST (468 T23): a fix-up answering a coverage gap or a test red keeps its checks only in the crates its commit does not touch
/// (`untouched`): the crate it touched runs again, the other stands on its red attempt's green; a commit git cannot read keeps nothing.
#[test]
fn an_untouched_keep_runs_the_crate_the_fix_up_s_commit_touches_and_keeps_the_other() {
    let (root, world) = binary_world();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the red attempt's tree"]);
    let world = told(world, &[(ATTEMPT, "lane-1-1")]);
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    assert_eq!(test_runs(&world), 2);
    // the coverage fix adds a test to rust/a alone; rust/b's key moves outside its commit (a stand-in for a key a dependency moves)
    std::fs::write(root.join("rust/a/src/lib.rs"), "//! the gap's test\n").unwrap();
    std::fs::write(root.join("rust/b/src/lib.rs"), "//! moved beside it\n").unwrap();
    test_binary(&world.target.join("exe"), "the gap's test");
    git(&root, &["add", "rust/a/src/lib.rs"]);
    git(&root, &["commit", "-qm", "the coverage fix-up"]);
    let sha = git(&root, &["rev-parse", "HEAD"]);
    let across = format!("{sha} lane-1-1 test,cover untouched");
    let world = told(world, &[(ATTEMPT, "lane-1-2"), (ACROSS, across.as_str())]);
    let kept = answer(&world, "test", &[], false);
    assert_eq!(kept.code, 0);
    assert_eq!(test_runs(&world), 3, "rust/a alone run: {}", kept.stdout);
    assert!(!kept
        .stdout
        .contains(&format!("kept across fix-up {sha} on rust/a")));
    assert!(
        kept.stdout
            .contains(&format!("test kept across fix-up {sha} on rust/b")),
        "{}",
        kept.stdout
    );
    // a scope the run does not know, or a commit git cannot read, keeps nothing
    fixed(&root, &world, "moved");
    let world = told(
        world,
        &[
            (ATTEMPT, "lane-1-3"),
            (ACROSS, "0000000000 lane-1-2 test untouched"),
        ],
    );
    assert!(!answer(&world, "test", &[], false)
        .stdout
        .contains("kept across"));
    assert_eq!(test_runs(&world), 5);
    fixed(&root, &world, "sideways");
    let world = told(world, &[(ACROSS, "abc1234567 lane-1-3 test sideways")]);
    assert!(!answer(&world, "test", &[], false)
        .stdout
        .contains("kept across"));
    assert_eq!(test_runs(&world), 7);
}
