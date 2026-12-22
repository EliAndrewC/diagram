// A check passed stays passed across its fix-up (feature 468 T19, `across.rs`): a crate green at the red attempt is not run again
// at the fix-up's attempt where the lane says the fix keeps that check, and no green is kept for the fixed code.

use super::kept::{binary_world, test_runs};
use super::*;

// `world` told `vars`, its target and calls kept.
fn told(world: Held<World>, vars: &[(&str, &str)]) -> Held<World> {
    world.map(|w| World {
        root: l7r_base::env::Rooted::with(w.root.path().to_path_buf(), vars),
        ..w
    })
}

// Both crates' sources and their test binary moved, as a lint fix moves them: every key moves, so a plain run runs both.
fn fixed(root: &Path, world: &World, tag: &str) {
    std::fs::write(root.join("rust/a/src/lib.rs"), format!("//! {tag}\n")).unwrap();
    std::fs::write(root.join("rust/b/src/lib.rs"), format!("//! {tag}\n")).unwrap();
    test_binary(&world.target.join("exe"), tag);
}

const ACROSS: &str = "L7R_KEPT_ACROSS";
const ATTEMPT: &str = "L7R_LANE_ATTEMPT";

// RED FIRST (468 T19): before it, the fix-up's attempt ran both crates' tests again, their keys moved by the fix.
// Asserts COVERAGE_FLOOR_FULL.clean_result_stands.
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

// A check the fix-up keeps not, a red attempt the crate was not marked green at, a fresh run and a filtered one all run as before.
// Asserts COVERAGE_FLOOR_FULL.clean_result_stands.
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

// `git` in `root`, as the test's own committer; its output.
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

// RED FIRST (468 T23): a fix-up answering a coverage gap or a test red keeps its checks only in the crates its commit does not touch
// (`untouched`): the crate it touched runs again, the other stands on its red attempt's green; a commit git cannot read keeps nothing.
// Asserts COVERAGE_FLOOR_FULL.clean_result_stands.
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

// The fix-up's commit of `file` in `root`, `text` written there: its sha.
fn fix_up(root: &Path, file: &str, text: &str) -> String {
    std::fs::write(root.join(file), text).unwrap();
    git(root, &["add", file]);
    git(root, &["commit", "-qm", "the fix-up"]);
    git(root, &["rev-parse", "HEAD"])
}

// RED FIRST (468 T203; the GM 2026-12-05, "Validation re-runs only what the fix-up touched"): at `land-tier-checks`
// `fixup-partial` the lane tells the fix-up's attempt the scope `reach` - a crate's check runs again where the fix-up's commit
// reaches it, its own inputs or a crate it builds from (the kept key's reading, `Kept::reads_any`), and stands on its red
// attempt's green elsewhere. rust/b builds from rust/a: a commit to rust/a runs both, one to rust/b runs rust/b alone. Before it
// `reach` was a scope the run did not know, and kept nothing.
// Asserts COVERAGE_FLOOR_FULL.clean_result_stands.
#[test]
fn a_reach_keep_runs_the_crates_the_fix_up_s_commit_reaches_and_keeps_the_rest() {
    let (root, world) = binary_world();
    let b = root.join("rust/b/Cargo.toml");
    let manifest =
        "[package]\n[features]\ncounters = []\n[dependencies]\na = { path = \"../a\" }\n";
    std::fs::write(&b, manifest).unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the red attempt's tree"]);
    let world = told(world, &[(ATTEMPT, "lane-1-1")]);
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    assert_eq!(test_runs(&world), 2);
    // a commit to rust/b alone: rust/a, which builds from nothing it touched, stands on its red attempt's green, though its key
    // moved outside the commit (a stand-in for a key the batch moves)
    let sha = fix_up(&root, "rust/b/src/lib.rs", "//! b's fix\n");
    std::fs::write(root.join("rust/a/src/lib.rs"), "//! moved beside it\n").unwrap();
    test_binary(&world.target.join("exe"), "b's fix");
    let across = format!("{sha} lane-1-1 test,cover reach");
    let world = told(world, &[(ATTEMPT, "lane-1-2"), (ACROSS, across.as_str())]);
    let kept = answer(&world, "test", &[], false);
    assert_eq!(kept.code, 0);
    assert_eq!(test_runs(&world), 3, "rust/b alone run: {}", kept.stdout);
    let on = |c: &str| format!("test kept across fix-up {sha} on {c}");
    assert!(kept.stdout.contains(&on("rust/a")), "{}", kept.stdout);
    assert!(!kept.stdout.contains(&on("rust/b")));
    // a commit to rust/a reaches rust/b, which builds from it: both run, where `untouched` kept rust/b
    let sha = fix_up(&root, "rust/a/src/lib.rs", "//! a's fix\n");
    test_binary(&world.target.join("exe"), "a's fix");
    let across = format!("{sha} lane-1-1 test,cover reach");
    let world = told(world, &[(ATTEMPT, "lane-1-3"), (ACROSS, across.as_str())]);
    let ran = answer(&world, "test", &[], false);
    assert_eq!(test_runs(&world), 5, "both run: {}", ran.stdout);
    assert!(!ran.stdout.contains("kept across"));
    // RED FIRST (review f261): a check's own scope, `<check>:<scope>` - `test:untouched` (a coverage gap's class at fixup-partial)
    // runs rust/a, which the commit touches, and stands rust/b, which builds from it; before it `test:untouched` named no check
    // and both ran
    let sha = fix_up(&root, "rust/a/src/lib.rs", "//! a's gap fix\n");
    test_binary(&world.target.join("exe"), "a's gap fix");
    let across = format!("{sha} lane-1-1 cover:reach,test:untouched");
    let world = told(world, &[(ATTEMPT, "lane-1-4"), (ACROSS, across.as_str())]);
    let kept = answer(&world, "test", &[], false);
    assert_eq!(test_runs(&world), 6, "rust/a alone run: {}", kept.stdout);
    let on = |c: &str| format!("test kept across fix-up {sha} on {c}");
    assert!(kept.stdout.contains(&on("rust/b")), "{}", kept.stdout);
    // and bare among scoped ones (a lint fix-up's tests at fixup-partial): kept wherever marked, the commit's reach aside
    let sha = fix_up(&root, "rust/a/src/lib.rs", "//! a's lint fix\n");
    test_binary(&world.target.join("exe"), "a's lint fix");
    let across = format!("{sha} lane-1-1 lint:reach,test");
    let world = told(world, &[(ATTEMPT, "lane-1-5"), (ACROSS, across.as_str())]);
    let kept = answer(&world, "test", &[], false);
    assert_eq!(test_runs(&world), 6, "neither run: {}", kept.stdout);
}

// Catches: a fix-up that moves one crate's lock entry running every crate's checks again (502 T34, `changed/shift.rs`).
// Asserts COVERAGE_FLOOR_FULL.clean_result_stands.
#[test]
fn an_untouched_keep_reads_a_lock_change_for_the_crates_it_reaches() {
    let (root, world) = binary_world();
    let entry = |name: &str, deps: &str| {
        format!("[[package]]\nname = \"{name}\"\nversion = \"0.1.0\"\n{deps}\n")
    };
    for c in ["a", "b"] {
        let text = format!("[package]\nname = \"{c}\"\n");
        std::fs::write(root.join(format!("rust/{c}/Cargo.toml")), text).unwrap();
    }
    let on_out = "dependencies = [\n \"out\",\n]\n";
    let of_b = entry("b", on_out);
    let out = "[[package]]\nname = \"out\"\nversion = \"1.0.0\"\nsource = \"r\"\n";
    std::fs::write(root.join("rust/Cargo.toml"), "[workspace]\n").unwrap();
    let lock = format!("{}{of_b}{out}", entry("a", ""));
    std::fs::write(root.join("rust/Cargo.lock"), lock).unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the red attempt's tree"]);
    let world = told(world, &[(ATTEMPT, "lane-1-1")]);
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    let moved = format!("{}{of_b}{out}", entry("a", on_out));
    let sha = fix_up(&root, "rust/Cargo.lock", &moved);
    let across = format!("{sha} lane-1-1 test untouched");
    let world = told(world, &[(ACROSS, across.as_str())]);
    let kept = answer(&world, "test", &[], false).stdout;
    let stands = |c: &str| kept.contains(&format!("test kept across fix-up {sha} on rust/{c}"));
    assert_eq!((stands("a"), stands("b")), (false, true), "{kept}");
}
