// A start over a real repository and real processes, one case a road: the lane's tree brought by `git` before a real launcher runs, and
// a runner that replaces itself by a real `exec`. What the start decides of each other state is tested beside this module.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::json;

use crate::runner::{holder, runner_exe, start, stop, work_cli};

// The start's wait in these tests. It has to hold the slowest honest spawn on a loaded machine (0.75 s at the most over some 400
// starts). A lock seen ends the wait at once, so a long wait costs a green run nothing.
// PROCESS: NONE
const WAIT_S: f64 = 3.0;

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

// A stand-in for the lane tree's launcher, committed in the test's repository. Like cargo it fails on a conflict's markers in a
// `rust/` file, whether it is asked to print or to run, as the real launcher builds where stale in both cases. Else it prints its
// path (`KARO_GATE_PRINT_FRESH`), or runs as the runner, taking the lock and holding it.
const BUILDS_FROM_RUST: &str = "#!/bin/sh\n\
    t=\"$(cd \"$(dirname \"$0\")/../..\" && pwd)\"\n\
    grep -rqs '^<<<<<<<' \"$t/rust\" && { echo 'error: this file contains an unclosed delimiter' >&2; exit 1; }\n\
    [ -n \"$KARO_GATE_PRINT_FRESH\" ] && { echo \"$0\"; exit 0; }\n\
    exec 9<>\"$3/karo-lane/lane.lock\"\nflock -w 1 9 || exit 0\necho $$ > \"$3/karo-lane/lane.lock\"\nexec sleep 30\n";

// The main checkout, its bare `origin`, and beside the coordinator's tree the lane's tree, in the pool's registry and at
// `origin/main`. `origin/main` and a hand-in's commit (the sha returned) each changed `rust/x.rs` in another way, so that commit,
// picked onto the lane's tree, stops in conflict and leaves the tree as a stopped carry does.
struct Stopped {
    _dir: karo_os::tempdir::TempDir,
    checkout: PathBuf,
    common: PathBuf,
    land: PathBuf,
    theirs: String,
}

fn stopped_world(tag: &str) -> Stopped {
    use karo_gate_core::ci::fixtures::{git, put, scratch};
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
    let script = checkout.join("scripts/gates/karo-gate.sh");
    std::fs::create_dir_all(script.parent().unwrap()).unwrap();
    karo_gate_core::write_executable(&script, BUILDS_FROM_RUST);
    put(&checkout, "rust/x.rs", "base\n");
    git(&checkout, &["add", "-A"]);
    git(&checkout, &["commit", "-qm", "the world"]);
    let base = git(&checkout, &["rev-parse", "HEAD"]);
    put(&checkout, "rust/x.rs", "theirs\n");
    git(&checkout, &["commit", "-qam", "461 T01: the hand-in"]);
    let theirs = git(&checkout, &["rev-parse", "HEAD"]);
    git(
        &checkout,
        &["update-ref", "refs/karo/done/461-T01", &theirs],
    );
    git(&checkout, &["reset", "-q", "--hard", &base]);
    put(&checkout, "rust/x.rs", "ours\n");
    git(&checkout, &["commit", "-qam", "main moved"]);
    git(&checkout, &["push", "-q", "origin", "main"]);
    git(&checkout, &["fetch", "-q", "origin"]);
    // The trees stand under `<checkout>/.worktrees/`, which the checkout's own status passes over.
    put(&checkout, ".git/info/exclude", "/.worktrees/\n");
    let trees = checkout.join(karo_text::layout::WORKTREES);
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
    let held = karo_text::builder_pool::Tree {
        tree: land.clone(),
        feature: String::new(),
        tasks: vec![karo_text::builder_pool::LANE.to_owned()],
        since: "2026-11-28T00:00:00Z".to_owned(),
    };
    karo_text::builder_pool::write(&common, &[held]).unwrap();
    karo_gate_core::ci::layout_world::name_coordinator(&common, &coordinator);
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
        let done = karo_gate_core::spawn::output(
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
        karo_gate_core::spawn::output(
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

    fn start(&self) -> karo_gate_core::Reply {
        let exe = runner_exe(&self.common, Path::new("/nowhere/karo-gate"));
        let tree = crate::built::launcher_tree(&self.common);
        assert_eq!(exe, tree.join("scripts/gates/karo-gate.sh"));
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

// A stand-in for a launcher too old to know the lane: it "builds" well enough, but run as the runner it knows no `lane` subcommand
// and ends without taking the lock.
const NO_LANE: &str = "#!/bin/sh\n\
    [ -n \"$KARO_GATE_PRINT_FRESH\" ] && { echo \"$0\"; exit 0; }\n\
    echo \"karo-gate: unknown subcommand $1\" >&2; exit 2\n";

// The stopped world with no pick in progress. `origin/main` was given the old launcher and then the lane's own back, and the lane's
// tree stands at the old one, behind `origin/main`.
fn stale_world(tag: &str) -> Stopped {
    use karo_gate_core::ci::fixtures::git;
    let w = stopped_world(tag);
    git(&w.land, &["cherry-pick", "--abort"]);
    let script = w.checkout.join("scripts/gates/karo-gate.sh");
    karo_gate_core::write_executable(&script, NO_LANE);
    git(
        &w.checkout,
        &["commit", "-qam", "the launcher before the lane crate"],
    );
    let old = git(&w.checkout, &["rev-parse", "HEAD"]);
    karo_gate_core::write_executable(&script, BUILDS_FROM_RUST);
    git(&w.checkout, &["commit", "-qam", "the lane crate"]);
    git(&w.checkout, &["push", "-q", "origin", "main"]);
    git(&w.land, &["checkout", "-q", "--detach", &old]);
    w
}

#[test]
fn a_lane_tree_behind_origin_main_is_brought_to_it_before_the_build_so_its_launcher_knows_the_lane()
{
    let w = stale_world("lane-start-stale-tree");
    let old = karo_gate_core::ci::fixtures::git(&w.land, &["rev-parse", "HEAD"]);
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

// A stand-in for the lane tree's launcher. It "builds", failing as cargo does where `<common>/build-fails` exists, and prints its
// binary, `<common>/tool`; the test writes the build's id beside that, in `tool.build.json`, where a reset of the tree does not
// reach. Run as the runner that another replaced itself with (`KARO_LANE_LOCK_FD`, the lock handed down) it sleeps and keeps that
// descriptor. Run by a start it takes the lock and holds it.
const STAMPED: &str = "#!/bin/sh\n\
    c=$(git -C \"$(dirname \"$0\")\" rev-parse --path-format=absolute --git-common-dir)\n\
    [ -e \"$c/build-fails\" ] && { echo 'error[E0425]: cannot find value `x`' >&2; exit 1; }\n\
    [ -n \"$KARO_GATE_PRINT_FRESH\" ] && { echo \"$c/tool\"; exit 0; }\n\
    [ -n \"$KARO_LANE_LOCK_FD\" ] && { echo \"$KARO_LANE_LOCK_FD\" > \"$c/handed-down\"; exec sleep 30; }\n\
    exec 9<>\"$3/karo-lane/lane.lock\"\nflock -w 1 9 || exit 0\necho $$ > \"$3/karo-lane/lane.lock\"\nexec sleep 30\n";

// The stopped world with no pick in progress, and [`STAMPED`] the launcher of `origin/main` and of the lane's tree.
fn stamped_world(tag: &str) -> Stopped {
    use karo_gate_core::ci::fixtures::git;
    let w = stopped_world(tag);
    git(&w.land, &["cherry-pick", "--abort"]);
    let script = w.checkout.join("scripts/gates/karo-gate.sh");
    karo_gate_core::write_executable(&script, STAMPED);
    git(&w.checkout, &["commit", "-qam", "the stamped launcher"]);
    git(&w.checkout, &["push", "-q", "origin", "main"]);
    git(
        &w.checkout,
        &["update-ref", "refs/heads/develop", "origin/main"],
    );
    for tree in [&w.land, &crate::built::launcher_tree(&w.common)] {
        git(tree, &["checkout", "-q", "--detach", "origin/main"]);
    }
    w
}

// The world of a runner over an open batch whose tree's tool, built from `main`, is not its own build.
fn moved_world(tag: &str) -> Stopped {
    let w = stamped_world(tag);
    let main = karo_gate_core::ci::fixtures::git(&w.checkout, &["rev-parse", "origin/main"]);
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
    let named = std::env::var("T153_RUNNER_COMMON").ok();
    if named.is_some() {
        // the child stands in for the program, so it reads the environment it was given
        karo_text::env::started();
    }
    let common = named.map_or(none, PathBuf::from);
    let done = work_cli(&common, &|k| std::env::var(k).ok());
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
            "runner::start_tests::e2e::the_runner_of_the_test_below",
        ])
        .env("T153_RUNNER_COMMON", &w.common)
        // Allows this child its `exec`.
        .env(crate::runner::EXEC_CHILD, "1")
        .env("KARO_GATE_BUILD", OWN)
        .env_remove("KARO_LANE_LOCK_FD")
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
    let main = karo_gate_core::ci::fixtures::git(&w.checkout, &["rev-parse", "origin/main"]);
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
    assert!(!crate::locks::held(&w.common));
}
