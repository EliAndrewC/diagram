// The start through the lane tree's launcher. A stale `l7r-gate` is built before the detached spawn, so that a build longer than
// the start's wait never reads as "holds no lock", and a build that fails starts nothing and says why.

use std::path::{Path, PathBuf};

use serde_json::json;
use std::time::Duration;

use l7r_gate_core::ci::fixtures::repo;

use super::{holder, start, stop};

// The start's wait in these tests. It has to hold the slowest honest spawn on a loaded machine (0.75 s at the most over some 400
// starts) and the fake launcher's own 0.5 s; at 0.3 s the tests failed now and then. A lock seen ends the wait at once, so a long
// wait costs a green run nothing.
const WAIT_S: f64 = 3.0;

// A stand-in for `scripts/gates/l7r-gate.sh`. Asked with `L7R_GATE_PRINT_FRESH`, it "builds": it takes 3.5 s where `<it>.stale`
// exists, longer than [`WAIT_S`], notes the build in `<it>.builds` and prints its path, or fails as cargo does where `<it>.fail`
// exists. Without that variable it runs as the runner. It then makes the same build first where still stale (a `run-built` line),
// but none under `L7R_GATE_STALE_OK`; with `L7R_GATE_NO_BUILD`, where `<it>.missing` exists, it exits 1 unbuilt, as the real
// launcher does with no binary. It takes the lock after a slow spawn of 0.5 s, as on a loaded machine, and holds it.
fn fake_launcher(dir: &Path) -> PathBuf {
    let gates = dir.join("gates");
    std::fs::create_dir_all(&gates).unwrap();
    let exe = gates.join("l7r-gate.sh");
    l7r_gate_core::write_executable(
        &exe,
        "#!/bin/sh\n\
         if [ -n \"$L7R_GATE_PRINT_FRESH\" ]; then\n\
           [ -e \"$0.fail\" ] && { echo 'error[E0425]: cannot find value `x`' >&2; exit 1; }\n\
           [ -e \"$0.stale\" ] && { sleep 3.5; rm -f \"$0.stale\"; echo built >> \"$0.builds\"; }\n\
           echo \"$0\"; exit 0\n\
         fi\n\
         [ -n \"$L7R_GATE_NO_BUILD\" ] && [ -e \"$0.missing\" ] && { echo 'l7r-gate: not built' >&2; exit 1; }\n\
         [ -z \"$L7R_GATE_STALE_OK\" ] && [ -e \"$0.stale\" ] && { sleep 3.5; rm -f \"$0.stale\"; echo run-built >> \"$0.builds\"; }\n\
         sleep 0.5\n\
         exec 9<>\"$3/l7r-lane/lane.lock\"\nflock -w 1 9 || exit 0\necho $$ > \"$3/l7r-lane/lane.lock\"\nexec sleep 30\n",
    );
    exe
}

// Stops the runner a start may have left, whatever the start said: one that a start gave up on may still come up afterward.
fn reap(common: &Path) {
    for _ in 0..150 {
        if holder(common).is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let _ = stop(common, true, 5.0);
}

#[test]
fn a_stale_launcher_is_built_before_the_spawn_so_a_long_build_is_no_failed_start() {
    let dir = repo("lane-start-build");
    let common = dir.path().join(".git");
    let exe = fake_launcher(dir.path());
    std::fs::write(exe.with_extension("sh.stale"), "").unwrap();
    // The build (3.5 s) outlasts the wait ([`WAIT_S`]), as a rebuild of the lane's tree can outlast `START_WAIT_S`.
    let started = start(&common, &exe, "setsid", WAIT_S);
    let pid = holder(&common);
    reap(&common);
    assert_eq!(started.stderr, "");
    assert_eq!(started.code, 0);
    assert_eq!(
        started.stdout,
        format!("lane: the runner started (pid {})\n", pid.unwrap())
    );
    assert_eq!(
        std::fs::read_to_string(exe.with_extension("sh.builds")).unwrap(),
        "built\n"
    );
}

#[test]
fn a_build_that_fails_or_a_launcher_that_cannot_run_starts_nothing_and_says_why() {
    let dir = repo("lane-start-build-fails");
    let common = dir.path().join(".git");
    let exe = fake_launcher(dir.path());
    std::fs::write(exe.with_extension("sh.fail"), "").unwrap();
    let failed = start(&common, &exe, "setsid", WAIT_S);
    reap(&common);
    assert_eq!(failed.code, 1);
    let said = failed.stderr.as_str();
    assert!(said.contains("could not be built (exit 1)"));
    assert!(said.contains("error[E0425]: cannot find value `x`"));
    assert!(!super::lock_path(&common).exists());
    // The build's words are kept, and the refusal names the file.
    let kept = common.join("l7r-lane").join(crate::built::BUILD_LOG);
    assert!(said.ends_with(&format!(
        "lane: the build's words are kept in {}\n",
        kept.display()
    )));
    assert!(std::fs::read_to_string(&kept)
        .unwrap()
        .contains("error[E0425]: cannot find value `x`"));
    let gone = dir.path().join("nowhere/l7r-gate.sh");
    let missing = start(&common, &gone, "setsid", WAIT_S);
    assert_eq!(missing.code, 1);
    let named = format!("lane: {}: ", gone.display());
    assert!(missing.stderr.starts_with(&named));
    assert!(!super::lock_path(&common).exists());
}

// A stand-in for the lane tree's launcher, committed in the test's repository. Like cargo it fails on a conflict's markers in a
// `rust/` file, whether it is asked to print or to run, as the real launcher builds where stale in both cases. Else it prints its
// path (`L7R_GATE_PRINT_FRESH`), or runs as the runner, taking the lock and holding it.
const BUILDS_FROM_RUST: &str = "#!/bin/sh\n\
    t=\"$(cd \"$(dirname \"$0\")/../..\" && pwd)\"\n\
    grep -rqs '^<<<<<<<' \"$t/rust\" && { echo 'error: this file contains an unclosed delimiter' >&2; exit 1; }\n\
    [ -n \"$L7R_GATE_PRINT_FRESH\" ] && { echo \"$0\"; exit 0; }\n\
    exec 9<>\"$3/l7r-lane/lane.lock\"\nflock -w 1 9 || exit 0\necho $$ > \"$3/l7r-lane/lane.lock\"\nexec sleep 30\n";

// The main checkout, its bare `origin`, and beside the coordinator's tree the lane's tree, in the pool's registry and at
// `origin/main`. `origin/main` and a hand-in's commit (the sha returned) each changed `rust/x.rs` in another way, so that commit,
// picked onto the lane's tree, stops in conflict and leaves the tree as a stopped carry does.
struct Stopped {
    _dir: l7r_base::tempdir::TempDir,
    checkout: PathBuf,
    common: PathBuf,
    land: PathBuf,
    theirs: String,
}

fn stopped_world(tag: &str) -> Stopped {
    use l7r_gate_core::ci::fixtures::{git, put, scratch};
    let dir = scratch(tag);
    let (origin, checkout) = (dir.path().join("origin.git"), dir.path().join("repo"));
    std::fs::create_dir_all(&checkout).unwrap();
    git(
        dir.path(),
        &[
            "init",
            "-q",
            "--bare",
            "-b",
            "main",
            &origin.to_string_lossy(),
        ],
    );
    git(&checkout, &["init", "-q", "-b", "main"]);
    git(&checkout, &["config", "user.email", "t@t"]);
    git(&checkout, &["config", "user.name", "t"]);
    git(
        &checkout,
        &["remote", "add", "origin", &origin.to_string_lossy()],
    );
    let script = checkout.join("scripts/gates/l7r-gate.sh");
    std::fs::create_dir_all(script.parent().unwrap()).unwrap();
    l7r_gate_core::write_executable(&script, BUILDS_FROM_RUST);
    put(&checkout, "rust/x.rs", "base\n");
    git(&checkout, &["add", "-A"]);
    git(&checkout, &["commit", "-qm", "the world"]);
    let base = git(&checkout, &["rev-parse", "HEAD"]);
    put(&checkout, "rust/x.rs", "theirs\n");
    git(&checkout, &["commit", "-qam", "461 T01: the hand-in"]);
    let theirs = git(&checkout, &["rev-parse", "HEAD"]);
    git(&checkout, &["update-ref", "refs/l7r/done/461-T01", &theirs]);
    git(&checkout, &["reset", "-q", "--hard", &base]);
    put(&checkout, "rust/x.rs", "ours\n");
    git(&checkout, &["commit", "-qam", "main moved"]);
    git(&checkout, &["push", "-q", "origin", "main"]);
    git(&checkout, &["fetch", "-q", "origin"]);
    // The trees stand under `<checkout>/.worktrees/`, which the checkout's own status passes over.
    put(&checkout, ".git/info/exclude", "/.worktrees/\n");
    let trees = checkout.join(l7r_base::layout::WORKTREES);
    let [land, coordinator] = ["land", "coordinator"].map(|role| {
        let tree = trees.join(role);
        let at = tree.to_string_lossy().into_owned();
        git(
            &checkout,
            &["worktree", "add", "-q", "--detach", &at, "origin/main"],
        );
        tree
    });
    let common = checkout.join(".git");
    let held = l7r_base::builder_pool::Tree {
        tree: land.clone(),
        feature: String::new(),
        tasks: vec![l7r_base::builder_pool::LANE.to_owned()],
        since: "2026-11-28T00:00:00Z".to_owned(),
    };
    l7r_base::builder_pool::write(&common, &[held]).unwrap();
    l7r_gate_core::ci::layout_world::name_coordinator(&common, &coordinator);
    let w = Stopped {
        _dir: dir,
        checkout,
        common,
        land,
        theirs,
    };
    w.pick();
    w
}

impl Stopped {
    // Picks the hand-in onto the lane's tree. It stops in conflict, the pick left in progress.
    fn pick(&self) {
        let done = l7r_gate_core::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(&self.land)
                .args(["cherry-pick", &self.theirs]),
        )
        .unwrap();
        assert!(!done.status.success());
        assert!(self.picking());
    }

    fn picking(&self) -> bool {
        l7r_gate_core::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(&self.land)
                .args(["rev-parse", "-q", "--verify", "CHERRY_PICK_HEAD"]),
        )
        .unwrap()
        .status
        .success()
    }

    // Writes the lane's log as a runner whose carry stopped leaves it: the batch, its stopped `carry`, and the runner's own `stop`,
    // which names no batch.
    fn stopped_carry(&self) {
        let lines = [
            (
                "batch",
                json!({"batch": "lane-1", "changes": [self.theirs]}),
            ),
            (
                "carry",
                json!({"batch": "lane-1", "code": 2, "conflict": ["rust/x.rs"]}),
            ),
            (
                "stop",
                json!({"pid": 1, "why": "error: lane: batch lane-1: the carry stopped"}),
            ),
        ];
        for (event, fields) in lines {
            crate::log::append(&self.common, "2026-11-28T01:00:00Z", event, &fields).unwrap();
        }
    }

    fn start(&self) -> l7r_gate_core::Reply {
        let exe = super::runner_exe(&self.common, Path::new("/nowhere/l7r-gate"));
        assert_eq!(exe, self.land.join("scripts/gates/l7r-gate.sh"));
        start(&self.common, &exe, "setsid", WAIT_S)
    }
}

#[test]
fn a_stopped_carry_s_conflict_in_the_lane_s_tree_is_reset_away_before_the_build_so_the_runner_starts_to_resume_it(
) {
    let w = stopped_world("lane-start-stopped-carry");
    w.stopped_carry();
    let started = w.start();
    let pid = holder(&w.common);
    reap(&w.common);
    assert_eq!(started.stderr, "");
    assert_eq!(started.code, 0);
    assert_eq!(
        started.stdout,
        format!(
            "lane: the lane's tree {} held batch lane-1's stopped carry (a cherry-pick in progress): brought to origin/main before the build, as the runner's resume brings it\nlane: the runner started (pid {})\n",
            w.land.display(),
            pid.unwrap()
        )
    );
    assert!(!w.picking());
    assert_eq!(
        std::fs::read_to_string(w.land.join("rust/x.rs")).unwrap(),
        "ours\n"
    );
}

#[test]
fn a_pick_in_progress_with_no_stopped_carry_open_is_left_as_it_is_and_the_build_says_why() {
    let w = stopped_world("lane-start-pick-not-the-lane-s");
    // A batch whose carry ended 0 is no stopped carry: the pick in the tree is not the lane's, and the start leaves it.
    crate::log::append(
        &w.common,
        "t",
        "batch",
        &json!({"batch": "lane-1", "changes": [w.theirs]}),
    )
    .unwrap();
    crate::log::append(
        &w.common,
        "t",
        "carry",
        &json!({"batch": "lane-1", "code": 0, "conflict": []}),
    )
    .unwrap();
    let left = w.start();
    reap(&w.common);
    assert_eq!(left.code, 1);
    assert!(left.stderr.contains("could not be built (exit 1)"));
    assert!(left.stderr.contains("unclosed delimiter"));
    assert!(w.picking());
}

// A stand-in for a launcher too old to know the lane: it "builds" well enough, but run as the runner it knows no `lane` subcommand
// and ends without taking the lock.
const NO_LANE: &str = "#!/bin/sh\n\
    [ -n \"$L7R_GATE_PRINT_FRESH\" ] && { echo \"$0\"; exit 0; }\n\
    echo \"l7r-gate: unknown subcommand $1\" >&2; exit 2\n";

// The stopped world with no pick in progress. `origin/main` was given the old launcher and then the lane's own back, and the lane's
// tree stands at the old one, behind `origin/main`. With `ahead` the tree has one more commit on it, so that it is off
// `origin/main`, as somebody's own work there would leave it.
fn stale_world(tag: &str, ahead: bool) -> Stopped {
    use l7r_gate_core::ci::fixtures::git;
    let w = stopped_world(tag);
    git(&w.land, &["cherry-pick", "--abort"]);
    let script = w.checkout.join("scripts/gates/l7r-gate.sh");
    l7r_gate_core::write_executable(&script, NO_LANE);
    git(
        &w.checkout,
        &["commit", "-qam", "the launcher before the lane crate"],
    );
    let old = git(&w.checkout, &["rev-parse", "HEAD"]);
    l7r_gate_core::write_executable(&script, BUILDS_FROM_RUST);
    git(&w.checkout, &["commit", "-qam", "the lane crate"]);
    git(&w.checkout, &["push", "-q", "origin", "main"]);
    git(&w.land, &["checkout", "-q", "--detach", &old]);
    if ahead {
        l7r_gate_core::ci::fixtures::put(&w.land, "rust/y.rs", "a landing's\n");
        git(&w.land, &["add", "-A"]);
        git(&w.land, &["commit", "-qm", "a landing alone's commit"]);
    }
    w
}

#[test]
fn a_lane_tree_behind_origin_main_is_brought_to_it_before_the_build_so_its_launcher_knows_the_lane()
{
    let w = stale_world("lane-start-stale-tree", false);
    let old = l7r_gate_core::ci::fixtures::git(&w.land, &["rev-parse", "HEAD"]);
    let started = w.start();
    let pid = holder(&w.common);
    reap(&w.common);
    assert_eq!(started.stderr, "");
    assert_eq!(started.code, 0);
    assert_eq!(
        started.stdout,
        format!(
            "lane: the lane's tree {} was at {}, behind origin/main (its launcher may predate the runner): brought to origin/main before the build\nlane: the runner started (pid {})\n",
            w.land.display(),
            old.get(..10).unwrap(),
            pid.unwrap()
        )
    );
    // The tree is at `origin/main` now: the next start brings nothing and says nothing of it.
    let again = w.start();
    let pid = holder(&w.common);
    reap(&w.common);
    assert_eq!(
        (again.stdout, again.code),
        (
            format!("lane: the runner started (pid {})\n", pid.unwrap()),
            0
        )
    );
}

#[test]
fn a_lane_tree_off_origin_main_is_left_as_it_is() {
    let w = stale_world("lane-start-tree-ahead", true);
    let head = l7r_gate_core::ci::fixtures::git(&w.land, &["rev-parse", "HEAD"]);
    let left = w.start();
    reap(&w.common);
    assert_eq!(left.code, 1);
    assert!(left.stderr.contains("holds no lock after"));
    assert_eq!(
        l7r_gate_core::ci::fixtures::git(&w.land, &["rev-parse", "HEAD"]),
        head
    );
}

#[test]
fn a_reset_that_fails_starts_nothing_and_says_both_why() {
    let w = stopped_world("lane-start-reset-fails");
    w.stopped_carry();
    l7r_gate_core::ci::fixtures::git(
        &w.checkout,
        &["remote", "set-url", "origin", "/nowhere/origin.git"],
    );
    let failed = w.start();
    reap(&w.common);
    assert_eq!(failed.code, 1);
    assert!(failed
        .stderr
        .starts_with("builder-tree lane: the lane's tree "));
    assert!(failed
        .stderr
        .contains("could not be brought to origin/main"));
    assert!(failed.stderr.contains("could not be built (exit 1)"));
    assert!(w.picking());
}

// While a landing by hand holds the lock of the lane's tree, a start neither resets nor builds that tree. Both are left to the
// runner, which takes the lock first, and the start says so and names the holder.
#[test]
fn a_hand_landing_holding_the_lane_s_tree_is_left_its_tree_by_a_start() {
    use l7r_gate_core::ci::fixtures::{git, put};
    // The lane's tree is behind `origin/main` with the lane's own launcher, so a start would bring it forward if the tree were
    // free.
    let w = stopped_world("lane-start-tree-held");
    git(&w.land, &["cherry-pick", "--abort"]);
    put(&w.checkout, "later.txt", "a later landing's\n");
    git(&w.checkout, &["add", "-A"]);
    git(&w.checkout, &["commit", "-qm", "a later landing"]);
    git(&w.checkout, &["push", "-q", "origin", "HEAD:main"]);
    let old = git(&w.land, &["rev-parse", "HEAD"]);
    let held = crate::tree_lock::take(&w.common, "a hand landing of 462 T563 (pid 1)")
        .unwrap()
        .unwrap();
    let started = w.start();
    let pid = holder(&w.common);
    reap(&w.common);
    drop(held);
    assert_eq!(started.stderr, "");
    assert_eq!(started.code, 0);
    assert_eq!(
        started.stdout,
        format!(
            "lane: the lane's tree is held by a hand landing of 462 T563 (pid 1): its reset and build are left to the runner, which waits for it (461 T113)\nlane: the runner started (pid {})\n",
            pid.unwrap()
        )
    );
    assert_eq!(git(&w.land, &["rev-parse", "HEAD"]), old);
}

// While another holds the lane's tree the spawned launcher builds nothing either: it is told to run the tool there is. Otherwise a
// stale tool would be built outside the tree's lock, and the start would say "holds no lock" of a runner that comes up later. A
// tree with no tool built starts no runner, and the refusal says why and names the holder.
#[test]
fn a_start_under_a_held_lane_tree_spawns_the_launcher_unbuilt() {
    let dir = repo("lane-start-held-unbuilt");
    let common = dir.path().join(".git");
    let exe = fake_launcher(dir.path());
    std::fs::write(exe.with_extension("sh.stale"), "").unwrap();
    let held = crate::tree_lock::take(&common, "a hand landing of 461 T115 (pid 1)")
        .unwrap()
        .unwrap();
    let started = start(&common, &exe, "setsid", WAIT_S);
    let pid = holder(&common);
    reap(&common);
    assert_eq!(started.stderr, "");
    assert_eq!(started.code, 0, "{}", started.stdout);
    assert!(started.stdout.ends_with(&format!(
        "lane: the runner started (pid {})\n",
        pid.unwrap()
    )));
    assert!(!exe.with_extension("sh.builds").exists());
    assert!(exe.with_extension("sh.stale").exists());
    std::fs::write(exe.with_extension("sh.missing"), "").unwrap();
    let failed = start(&common, &exe, "setsid", WAIT_S);
    reap(&common);
    drop(held);
    assert_eq!(failed.code, 1);
    assert!(failed.stderr.ends_with("lane: the lane's tree was held by a hand landing of 461 T115 (pid 1), so its tool was not built before the spawn (461 T115): a tree with no tool built starts no runner - run make lane-start again once its holder lets it go\n"), "{}", failed.stderr);
}

#[test]
fn a_tree_lock_that_cannot_be_opened_starts_nothing_and_names_it() {
    let dir = repo("lane-start-tree-lock-error");
    let common = dir.path().join(".git");
    let exe = fake_launcher(dir.path());
    std::fs::create_dir(crate::tree_lock::path(&common)).unwrap();
    let failed = start(&common, &exe, "setsid", WAIT_S);
    assert_eq!(failed.code, 1);
    assert!(failed.stderr.contains(crate::tree_lock::LOCK));
    assert!(!super::lock_path(&common).exists());
}

// A runner killed after its batch's carry (`make lane-stop NOW=1`) leaves the lane's tree clean at the carried commit, off
// `origin/main` and with no pick in progress. That is neither a stopped carry nor a tree left behind. When `origin/main` then moves
// on, the start must bring the tree to it before the build, so that it spawns the tool of the tree on which the resume will run.
#[test]
fn an_open_batch_s_finished_carry_off_origin_main_is_brought_to_it_before_the_build() {
    use l7r_gate_core::ci::fixtures::{git, put};
    let w = stopped_world("lane-start-open-carry");
    git(&w.land, &["cherry-pick", "--abort"]);
    put(&w.land, "carried.txt", "the batch's change\n");
    git(&w.land, &["add", "-A"]);
    git(&w.land, &["commit", "-qm", "461 T02: carried"]);
    let carried = git(&w.land, &["rev-parse", "HEAD"]);
    put(
        &w.checkout,
        "rust/lane.rs",
        "the lane's own code, landed since\n",
    );
    git(&w.checkout, &["add", "-A"]);
    git(
        &w.checkout,
        &["commit", "-qm", "a landing of the lane's code"],
    );
    git(&w.checkout, &["push", "-q", "origin", "HEAD:main"]);
    let main = git(&w.checkout, &["rev-parse", "HEAD"]);
    for (event, fields) in [
        ("batch", json!({"batch": "lane-1", "changes": [carried]})),
        (
            "carry",
            json!({"batch": "lane-1", "code": 0, "conflict": []}),
        ),
        ("stop", json!({"pid": 1, "why": "make lane-stop NOW=1"})),
    ] {
        crate::log::append(&w.common, "2026-11-28T19:19:00Z", event, &fields).unwrap();
    }
    let started = w.start();
    let pid = holder(&w.common);
    reap(&w.common);
    assert_eq!(started.stderr, "");
    assert_eq!(git(&w.land, &["rev-parse", "HEAD"]), main);
    assert_eq!(
        started.stdout,
        format!(
            "lane: the lane's tree {} was at {}, open batch lane-1's carry, off origin/main: brought to origin/main before the build, as the runner's resume brings it, so the runner starts on that tree's tool (461 T153)\nlane: the runner started (pid {})\n",
            w.land.display(),
            carried.get(..10).unwrap(),
            pid.unwrap()
        )
    );
}

// A stand-in for the lane tree's launcher. It "builds", failing as cargo does where `<common>/build-fails` exists, and prints its
// binary, `<common>/tool`; the test writes the build's id beside that, in `tool.build.json`, where a reset of the tree does not
// reach. Run as the runner that another replaced itself with (`L7R_LANE_LOCK_FD`, the lock handed down) it sleeps and keeps that
// descriptor. Run by a start it takes the lock and holds it.
const STAMPED: &str = "#!/bin/sh\n\
    c=$(git -C \"$(dirname \"$0\")\" rev-parse --path-format=absolute --git-common-dir)\n\
    [ -e \"$c/build-fails\" ] && { echo 'error[E0425]: cannot find value `x`' >&2; exit 1; }\n\
    [ -n \"$L7R_GATE_PRINT_FRESH\" ] && { echo \"$c/tool\"; exit 0; }\n\
    [ -n \"$L7R_LANE_LOCK_FD\" ] && { echo \"$L7R_LANE_LOCK_FD\" > \"$c/handed-down\"; exec sleep 30; }\n\
    exec 9<>\"$3/l7r-lane/lane.lock\"\nflock -w 1 9 || exit 0\necho $$ > \"$3/l7r-lane/lane.lock\"\nexec sleep 30\n";

// The stopped world with no pick in progress, and [`STAMPED`] the launcher of `origin/main` and of the lane's tree.
fn stamped_world(tag: &str) -> Stopped {
    use l7r_gate_core::ci::fixtures::git;
    let w = stopped_world(tag);
    git(&w.land, &["cherry-pick", "--abort"]);
    let script = w.checkout.join("scripts/gates/l7r-gate.sh");
    l7r_gate_core::write_executable(&script, STAMPED);
    git(&w.checkout, &["commit", "-qam", "the stamped launcher"]);
    git(&w.checkout, &["push", "-q", "origin", "main"]);
    git(&w.land, &["checkout", "-q", "--detach", "origin/main"]);
    w
}

#[test]
fn a_runner_is_compared_with_its_tree_s_tool_by_the_build_s_id_once_the_build_is_waited_for() {
    use super::Moved;
    use crate::built::tool_moved;
    let w = stamped_world("lane-tool-moved");
    let launcher = w.land.join("scripts/gates/l7r-gate.sh");
    let stamp = w.common.join("tool.build.json");
    let own = r#"{"commit": "aaaaaaaaaaaa1111", "dirty": {}}"#;
    // The launcher wrote no id: there is nothing to compare.
    assert_eq!(tool_moved(&w.common, &w.land, Some(own)), Ok(None));
    // The tree's tool is this runner's build.
    std::fs::write(&stamp, format!("{own}\n")).unwrap();
    assert_eq!(tool_moved(&w.common, &w.land, Some(own)), Ok(None));
    // It moved: the answer is the launcher to go on through, and why.
    std::fs::write(&stamp, r#"{"commit": "bbbbbbbbbbbb2222", "dirty": {}}"#).unwrap();
    let why = "the lane's tree's tool moved under this runner (its build is of aaaaaaaaaa, the tree's tool now of bbbbbbbbbb): the runner goes on as the tree's, the same pid (461 T153)".to_owned();
    assert_eq!(
        tool_moved(&w.common, &w.land, Some(own)),
        Ok(Some(Moved {
            launcher: launcher.clone(),
            why
        }))
    );
    // A runner handed no id, or a tree with no launcher, is never compared and builds nothing: here a build would fail.
    std::fs::write(w.common.join("build-fails"), "").unwrap();
    assert_eq!(tool_moved(&w.common, &w.land, None), Ok(None));
    assert_eq!(tool_moved(&w.common, &w.land, Some(" ")), Ok(None));
    assert_eq!(
        tool_moved(&w.common, &w.checkout.join("specs"), Some(own)),
        Ok(None)
    );
    // A build that fails is refused, its words kept in the file the refusal names.
    let kept = w.common.join("l7r-lane").join(crate::built::BUILD_LOG);
    let refused = tool_moved(&w.common, &w.land, Some(own)).unwrap_err();
    assert_eq!(
        refused,
        format!("lane: the lane's tree's tool did not build (exit 1), so the runner serves no batch as the build before it - its words: {}; fix what they name, then make lane-start (461 T153)", kept.display())
    );
    assert_eq!(
        std::fs::read_to_string(&kept).unwrap(),
        "error[E0425]: cannot find value `x`\n"
    );
    // A launcher that cannot run at all.
    std::fs::write(&launcher, "").unwrap();
    std::fs::set_permissions(
        &launcher,
        std::os::unix::fs::PermissionsExt::from_mode(0o644),
    )
    .unwrap();
    let refused = tool_moved(&w.common, &w.land, Some(own)).unwrap_err();
    assert!(refused.contains("did not build (exit -1)"));
    assert!(std::fs::read_to_string(&kept)
        .unwrap()
        .starts_with(&format!("{}: ", launcher.display())));
}

// An `exec` that fails, as one whose launcher is gone does.
fn refused(_: &Path, _: &Path, _: i32) -> std::io::Error {
    std::io::Error::other("no such launcher")
}

// The world of a runner over an open batch whose tree's tool, built from `main`, is not its own build.
fn moved_world(tag: &str) -> Stopped {
    let w = stamped_world(tag);
    let main = l7r_gate_core::ci::fixtures::git(&w.checkout, &["rev-parse", "origin/main"]);
    std::fs::write(
        w.common.join("tool.build.json"),
        format!(r#"{{"commit": "{main}", "dirty": {{}}}}"#),
    )
    .unwrap();
    crate::log::append(
        &w.common,
        "t",
        "batch",
        &json!({"batch": "lane-1", "changes": [w.theirs]}),
    )
    .unwrap();
    w
}

const OWN: &str = r#"{"commit": "aaaaaaaaaaaa1111", "dirty": {}}"#;

fn own(k: &str) -> Option<String> {
    (k == "L7R_GATE_BUILD").then(|| OWN.to_owned())
}

// Where the runner of the test below leaves what it said, should it ever return: beside the common directory it was given.
fn returned(common: &Path) -> PathBuf {
    common.with_extension("returned")
}

// The child of the test below: this test binary run again as the runner itself, in the common directory that `T153_RUNNER_COMMON`
// names. Where its tree's tool moved it never returns, since it is the launcher by then. A runner that does return writes what it
// said to [`returned`], so the file's absence in the test below means that it did not. When the harness runs this test on its own,
// the runner is given a directory that does not exist, which it refuses before it takes a lock.
#[test]
fn the_runner_of_the_test_below() {
    let none = std::env::temp_dir().join(format!("t153-no-common-{}", std::process::id()));
    let common = std::env::var("T153_RUNNER_COMMON").map_or(none, PathBuf::from);
    let done = super::work_cli(&common, &|k| std::env::var(k).ok());
    std::fs::write(returned(&common), done.stderr).unwrap();
    let said = std::fs::read_to_string(returned(&common)).unwrap();
    std::fs::remove_file(returned(&common)).unwrap();
    assert_eq!(
        said,
        format!("lane: {} is no git directory\n", common.display())
    );
}

// The replacement leaves no moment without a runner. The runner whose tree's tool moved goes on as the tree's launcher under the
// same pid, the lock held throughout by the descriptor handed down, so `make lane-stop NOW=1` asked after the move ends it and
// nothing comes up after.
#[test]
fn a_runner_whose_tree_s_tool_moved_goes_on_as_the_tree_s_build_same_pid_lock_kept_and_a_stop_now_ends_it(
) {
    let w = moved_world("lane-work-moved");
    // Through `setsid`, as every start spawns the runner: it has a session and a process group of its own, which a stop at once
    // ends.
    let mut child = std::process::Command::new("setsid")
        .arg(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "runner::start_tests::the_runner_of_the_test_below",
        ])
        .env("T153_RUNNER_COMMON", &w.common)
        // Allows this child its `exec`.
        .env(crate::runner::EXEC_CHILD, "1")
        .env("L7R_GATE_BUILD", OWN)
        .env_remove("L7R_LANE_LOCK_FD")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    // Waits, at most 30 s, for the launcher's own mark: the process is the tree's runner then. The sleep comes before each look so
    // that it always runs.
    let _ = (0..1500).find(|_| {
        std::thread::sleep(Duration::from_millis(20));
        w.common.join("handed-down").exists()
    });
    assert!(w.common.join("handed-down").exists());
    assert!(!returned(&w.common).exists());
    // The same pid holds the lock, by the descriptor handed down.
    assert_eq!(holder(&w.common), Some(child.id()));
    let main = l7r_gate_core::ci::fixtures::git(&w.checkout, &["rev-parse", "origin/main"]);
    let why = format!("the lane's tree's tool moved under this runner (its build is of aaaaaaaaaa, the tree's tool now of {}): the runner goes on as the tree's, the same pid (461 T153)", &main[..10]);
    let lines = crate::log::read(&w.common).to_vec();
    let events: Vec<&str> = lines.iter().filter_map(|l| l["event"].as_str()).collect();
    // The old build neither carried nor ran the batch: it is left open for the new image to resume.
    assert_eq!(events, ["batch", "start", "rebuild", "rebuilt", "stop"]);
    assert_eq!(lines[1]["why"], "resume lane-1");
    assert_eq!(lines[1]["built"], "aaaaaaaaaaaa1111");
    assert_eq!(lines[4]["why"], json!(why));
    // The tools' build is said in the log: the lane runner's lines carry no `tier`, and the build's end says that the tool moved.
    assert!(lines[2]["tier"].is_null());
    assert_eq!(
        (&lines[3]["moved"], &lines[3]["ok"]),
        (&json!(true), &json!(true))
    );
    assert!(crate::log::batches(&lines).pop().unwrap().open());
    // A stop at once, asked after the move, names and ends the runner there is, and no other comes up.
    let stopped = stop(&w.common, true, 5.0);
    assert_eq!(
        stopped.stdout,
        format!(
            "lane: the runner (pid {}) stopped at once (NOW=1)\n",
            child.id()
        )
    );
    assert!(!child.wait().unwrap().success());
    assert_eq!(holder(&w.common), None);
    assert!(!super::held(&w.common));
}

#[test]
fn an_exec_that_fails_ends_the_runner_with_a_second_stop_line_saying_so_its_lock_let_go() {
    let w = moved_world("lane-work-moved-exec-fails");
    let done = super::work_cli_with(&w.common, &own, refused);
    let launcher = w.land.join("scripts/gates/l7r-gate.sh");
    let said = format!("lane: {}: no such launcher", launcher.display());
    assert_eq!((done.stderr, done.code), (format!("{said}\n"), 1));
    let lines = crate::log::read(&w.common).to_vec();
    assert_eq!(lines.len(), 6);
    assert_eq!(lines[5]["event"], "stop");
    assert_eq!(lines[5]["why"], json!(format!("error: {said}")));
    assert!(!super::held(&w.common));
    // The real `exec` of a launcher that is gone is tested in `exec_tests`, in a child process.
}

// A stop asked while the runner built its tree's tool ends it there, without starting that build for nothing.
#[test]
fn a_stop_request_left_while_the_runner_found_its_tool_moved_ends_it_before_the_exec() {
    let w = moved_world("lane-work-moved-stop");
    std::fs::create_dir_all(w.common.join("l7r-lane")).unwrap();
    std::fs::write(super::stop_path(&w.common), std::process::id().to_string()).unwrap();
    let done = super::work_cli_with(&w.common, &own, refused);
    assert_eq!(
        (done.stdout.as_str(), done.code),
        ("lane: the runner stopped (make lane-stop)\n", 0)
    );
    assert_eq!(holder(&w.common), None);
    assert!(!super::stop_path(&w.common).exists());
    assert!(crate::log::batches(&crate::log::read(&w.common).to_vec())
        .pop()
        .unwrap()
        .open());
}

// The lock handed down is adopted only where the descriptor named is open in this process, is the lock's own file and holds the
// lock.
#[test]
fn a_runner_adopts_the_lock_handed_down_and_takes_its_own_for_any_other_value() {
    use std::os::fd::{AsRawFd as _, IntoRawFd as _};
    let dir = repo("lane-adopt");
    let common = dir.path().join(".git");
    let path = super::lock_path(&common);
    let idle = |fd: String| {
        move |k: &str| match k {
            "L7R_LANE_LOCK_FD" => Some(fd.clone()),
            _ => Some("0.01".to_owned()),
        }
    };
    // The lock is held by this process's descriptor, as the image before the `exec` leaves it.
    let lock = l7r_base::tool::flock_within(&path, 1.0).unwrap().unwrap();
    let fd = lock.into_raw_fd();
    let done = super::work_cli(&common, &idle(fd.to_string()));
    assert_eq!(done.stdout, "lane: the runner stopped (idle)\n");
    assert!(!super::held(&common));
    // No number, a standard stream, a descriptor not open, one of another file, one of the lock's file but not locked: each time
    // the runner takes the lock itself.
    let other = std::fs::File::open(dir.path().join(".git/HEAD")).unwrap();
    let unlocked = std::fs::File::open(&path).unwrap();
    for fd in [
        "x".to_owned(),
        "1".to_owned(),
        "9999".to_owned(),
        other.as_raw_fd().to_string(),
        unlocked.as_raw_fd().to_string(),
    ] {
        assert!(super::adopt(&common, &idle(fd.clone())).is_none(), "{fd}");
    }
    let done = super::work_cli(&common, &idle("x".to_owned()));
    assert_eq!(done.stdout, "lane: the runner stopped (idle)\n");
    assert!(!super::held(&common));
}
