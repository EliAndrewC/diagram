// THE GATE'S LATER REDS JOIN THE FRONT (468 T276): a fix-up is handed out at its gate's FIRST red, while the gate still runs, and
// the lane appends each later red to the one repair entry in place (468 T20, `repairs::amend`) - so the red crates named after
// `--cover` at the handout were that first red alone. r274 named rust/gate/crates/lane while rust/guard and rust/guard/shared went
// red within a minute; r277 named lane while rust/gate/crates/measure and rust/guard did
// (`docs/process/POOL_TREE_PREWARMED/measurements/2026-12-06/468-t257-cover-prewarm/results.md`). With `--repair <id>` the pre-warm reads
// the entry again as it goes, and a crate red since has its coverage build asked next.

use std::path::Path;

use serde_json::json;

use super::prewarm::{builds, knobs, moved_tree, until_calls};
use super::prewarm_slow::{Slow, SLOW_EACH};
use super::world_with;
use crate::rustc::prewarm::run;

// The repair entry `r7` of the clone at `root` (its git directory the common one), its red `units`.
fn entry(root: &Path, units: &[&str]) {
    let lane = root.join(".git/l7r-lane");
    std::fs::create_dir_all(&lane).unwrap();
    let other = json!({"repair": "r6", "kind": "fixup", "why": "fixup", "units": ["rust/b lint"]});
    let own = json!({"repair": "r7", "kind": "fixup", "why": "fixup", "units": units});
    std::fs::write(
        lane.join("repairs.jsonl"),
        format!("{other}\n{own}\nnot json\n"),
    )
    .unwrap();
}

// The coverage build the pre-warm asks of `crate_dir`'s crate.
fn cover_of(root: &Path, crate_dir: &str) -> String {
    format!(
        "test --no-run --lib --quiet --message-format=json-render-diagnostics --manifest-path {}",
        root.join(crate_dir).join("Cargo.toml").display()
    )
}

// `--since <commit> --cover --repair r7 <red crate>`: a fix-up's pre-warm, its entry named.
fn words(commit: &str, red: &str) -> Vec<String> {
    ["--since", commit, "--cover", "--repair", "r7", red]
        .map(str::to_owned)
        .to_vec()
}

#[test]
fn a_crate_red_after_the_handout_has_its_coverage_build_asked_next() {
    // `b` moved; the gate's first red was `a`'s lint, and `b`'s cover step goes red while `a`'s coverage build is in flight
    let (root, from) = moved_tree("b");
    let world = world_with(&root, SLOW_EACH);
    entry(&root, &["rust/a lint"]);
    let done = std::thread::scope(|s| {
        let slow = Slow::lay_named(&world, "slow-cover");
        let going = s.spawn(|| run(&world, &words(&from, "rust/a"), &knobs(60_000)));
        until_calls(&world, 1);
        entry(&root, &["rust/a lint", "rust/b/src/lib.rs cover-run"]);
        drop(slow);
        going.join().unwrap()
    });
    let said = &done.stdout;
    assert_eq!(done.code, 0, "{said}");
    assert!(
        said.contains(
            "prewarm: the gate's red crate(s) rust/a - their coverage build(s) asked first\n"
        ),
        "{said}"
    );
    assert!(
        said.contains(
            "prewarm: red since in its repair r7: rust/b - its coverage build asked next\n"
        ),
        "{said}"
    );
    let test_b = format!(
        "test --no-run --quiet --message-format=json-render-diagnostics --manifest-path {}",
        root.path().join("rust/b/Cargo.toml").display()
    );
    assert_eq!(
        builds(&world),
        [cover_of(&root, "rust/a"), cover_of(&root, "rust/b"), test_b],
        "{said}"
    );
}

#[test]
fn a_late_red_already_built_or_unknown_is_not_asked_again() {
    // `a` red at the handout, then `a` again (already built), a crate the workspace does not hold, and a suite: nothing more asked
    let (root, from) = moved_tree("b");
    let world = world_with(&root, SLOW_EACH);
    entry(&root, &["rust/a lint"]);
    let done = std::thread::scope(|s| {
        let slow = Slow::lay_named(&world, "slow");
        let going = s.spawn(|| run(&world, &words(&from, "rust/a"), &knobs(60_000)));
        // `b`'s test build, after `a`'s coverage build, held while the entry grows
        until_calls(&world, 2);
        entry(
            &root,
            &[
                "rust/a lint",
                "rust/a cover-run",
                "rust/gone lint",
                "hooks suite",
            ],
        );
        drop(slow);
        going.join().unwrap()
    });
    let said = &done.stdout;
    assert!(!said.contains("red since"), "{said}");
    assert_eq!(
        builds(&world)
            .iter()
            .filter(|b| b.contains("--lib"))
            .count(),
        2,
        "{said}"
    );
    // no entry file at all, and an id it does not hold: the red named at the handout alone, as before
    let (root, from) = moved_tree("b");
    let world = world_with(&root, "exit 0");
    let done = run(&world, &words(&from, "rust/a"), &knobs(60_000));
    assert_eq!(done.code, 0, "{}", done.stdout);
    assert!(!done.stdout.contains("red since"), "{}", done.stdout);
    entry(&root, &[]);
    let mut asked = words(&from, "rust/a");
    asked[4] = "r99".to_owned();
    let done = run(&world, &asked, &knobs(60_000));
    assert!(!done.stdout.contains("red since"), "{}", done.stdout);
}

#[test]
fn repair_with_no_id_is_a_usage_error() {
    let (root, from) = moved_tree("b");
    let world = world_with(&root, "exit 0");
    let done = run(
        &world,
        &["--since", &from, "--cover", "--repair"].map(str::to_owned),
        &knobs(60_000),
    );
    assert_eq!(done.code, 2, "{}", done.stdout);
}

#[test]
fn the_entry_is_read_again_only_where_it_moved_and_a_crate_built_is_not_asked_again() {
    use crate::rustc::prewarm::late::Late;
    use crate::rustc::prewarm::Job;
    let (root, _) = moved_tree("b");
    let world = world_with(&root, "exit 0");
    let (a, b) = (
        root.path().join("rust/a/Cargo.toml"),
        root.path().join("rust/b/Cargo.toml"),
    );
    entry(&root, &["rust/a lint"]);
    let mut todo =
        std::collections::VecDeque::from([(a.clone(), Job::Cover), (b.clone(), Job::Cover)]);
    let mut late = Late::of(&world, Some("r7"), &todo, std::slice::from_ref(&a));
    // read once, nothing new; unchanged, not read again
    assert_eq!(late.join(&world, &mut todo), "");
    assert_eq!(late.join(&world, &mut todo), "");
    // `b`'s coverage build done, then `b` red: built already, not asked again
    todo.pop_back();
    entry(&root, &["rust/a lint", "rust/b lint", "rust/b format"]);
    assert_eq!(late.join(&world, &mut todo), "");
    assert!(todo == [(a.clone(), Job::Cover)]);
    // no id named: never read
    let mut none = Late::of(&world, None, &todo, &[]);
    assert_eq!(none.join(&world, &mut todo), "");
}

#[test]
fn a_late_red_never_queued_nor_asked_is_added_before_the_rest() {
    use crate::rustc::prewarm::late::Late;
    use crate::rustc::prewarm::Job;
    // only `b` moved: `a`'s coverage build was never queued, so `a` red since is added at the front
    let (root, _) = moved_tree("b");
    let world = world_with(&root, "exit 0");
    let (a, b) = (
        root.path().join("rust/a/Cargo.toml"),
        root.path().join("rust/b/Cargo.toml"),
    );
    entry(&root, &[]);
    let mut todo = std::collections::VecDeque::from([(b.clone(), Job::Cover)]);
    let mut late = Late::of(&world, Some("r7"), &todo, &[]);
    assert_eq!(late.join(&world, &mut todo), "");
    entry(&root, &["rust/a lint"]);
    assert_eq!(
        late.join(&world, &mut todo),
        "prewarm: red since in its repair r7: rust/a - its coverage build asked next\n"
    );
    assert!(todo == [(a.clone(), Job::Cover), (b, Job::Cover)]);
    // asked once: red again, never asked twice
    entry(&root, &["rust/a lint", "rust/a format"]);
    assert_eq!(late.join(&world, &mut todo), "");
}
