//! The correctness tier's runner as the build of the lane's tree (feature 461 T184): its loop compares its build with the lane
//! tree's tool before each step and goes on as the tree's launcher where they differ - the same pid, its lock handed down - and
//! asks no build while the tree is held, the lane is held or the tree's HEAD has not moved since it last asked.

use std::path::{Path, PathBuf};
use std::time::Duration;

use l7r_gate_core::ci::fixtures::{commit, git, scratch};
use serde_json::json;

use super::outrun;
use crate::runner::check::{holder, lock_path, stop};
use crate::snapshot::lines;

/// The lane tree's launcher stand-in: it "builds" - failing where `<common>/build-fails` exists - and prints its binary,
/// `<common>/tool`, whose id the test writes beside it (`tool.build.json`); run as a runner handed its lock (`L7R_LANE_LOCK_FD`) it
/// writes the descriptor and its words to `<common>/handed-down` and sleeps, the descriptor kept. It finds the common directory
/// from its tree's `.git` file with shell builtins alone, forking nothing (468 T138): a `$(git ...)` whose fork failed at a full
/// process table left it empty, so the stand-in printed `/tool` - no id, the ask `None` - and the tests asking `Some` went red.
const STAMPED: &str = "#!/bin/sh\n\
    read -r _ g < \"${0%/scripts/gates/*}/.git\"; c=${g%/worktrees/*}\n\
    [ -e \"$c/build-fails\" ] && { echo 'error[E0425]: cannot find value `x`' >&2; exit 1; }\n\
    [ -n \"$L7R_GATE_PRINT_FRESH\" ] && { echo \"$c/tool\"; exit 0; }\n\
    [ -n \"$L7R_LANE_LOCK_FD\" ] && { echo \"$L7R_LANE_LOCK_FD $*\" > \"$c/handed-down\"; exec sleep 30; }\n\
    exit 0\n";

const OWN: &str = r#"{"commit": "aaaaaaaaaaaa1111", "dirty": {}}"#;

pub(super) struct World {
    _dir: l7r_shared::tempdir::TempDir,
    pub(super) common: PathBuf,
    pub(super) land: PathBuf,
}

/// A clone with the tiers' branches, the lane's tree in the pool's registry at its HEAD with [`STAMPED`] its launcher, and the
/// tree's tool built from that HEAD: not [`OWN`].
pub(super) fn world(tag: &str) -> World {
    let dir = scratch(tag);
    let clone = dir.path().join("repo");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q", "-b", "main"]);
    git(&clone, &["config", "user.email", "t@t"]);
    git(&clone, &["config", "user.name", "t"]);
    let script = clone.join("scripts/gates/l7r-gate.sh");
    std::fs::create_dir_all(script.parent().unwrap()).unwrap();
    l7r_gate_core::write_executable(&script, STAMPED);
    commit(&clone, "a.txt", "a\n");
    for r in [
        "refs/heads/staging",
        "refs/heads/develop",
        "refs/remotes/origin/main",
    ] {
        git(&clone, &["update-ref", r, "HEAD"]);
    }
    let land = dir.path().join("repo-land");
    git(
        &clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &land.to_string_lossy(),
            "HEAD",
        ],
    );
    let common = clone.join(".git");
    let entry = l7r_shared::builder_pool::Tree {
        tree: land.clone(),
        feature: String::new(),
        tasks: vec![l7r_shared::builder_pool::LANE.to_owned()],
        since: "2026-11-29T00:00:00Z".to_owned(),
    };
    l7r_shared::builder_pool::write(&common, &[entry]).unwrap();
    let head = git(&land, &["rev-parse", "HEAD"]);
    std::fs::write(
        common.join("tool.build.json"),
        format!(r#"{{"commit": "{head}", "dirty": {{}}}}"#),
    )
    .unwrap();
    World {
        _dir: dir,
        common,
        land,
    }
}

/// Where the runner of the test below leaves what it said, should it ever return.
fn returned(common: &Path) -> PathBuf {
    common.with_extension("returned")
}

/// The child of the test below: this test binary run again as the correctness tier's runner, in the common directory
/// `T184_RUNNER_COMMON` names - where the lane tree's tool moved it never returns. Run by the harness on its own it is given a
/// directory that is none, which the runner refuses before its lock, so the mark the test below finds absent is one a return writes.
#[test]
fn the_tier_s_runner_of_the_test_below() {
    let none = std::env::temp_dir().join(format!("t184-no-common-{}", std::process::id()));
    let common = std::env::var("T184_RUNNER_COMMON").map_or(none, PathBuf::from);
    let done = crate::runner::check::work_cli(&common, &|k| std::env::var(k).ok());
    std::fs::write(returned(&common), done.stdout + &done.stderr).unwrap();
    let said = std::fs::read_to_string(returned(&common)).unwrap();
    std::fs::remove_file(returned(&common)).unwrap();
    assert_eq!(
        said,
        format!("lane: {} is no git directory\n", common.display())
    );
}

/// THE CORRECTNESS TIER'S RUNNER STARTS AGAIN ON THE LANE TREE'S NEW BUILD (461 T184): where that tool is no longer its build, it
/// writes its `stop` line saying so and goes on as the tree's launcher under the SAME pid, the tier's lock held by the descriptor
/// handed down - so `make lane-stop NOW=1` ends it, and nothing comes up after.
#[test]
fn a_tier_runner_whose_lane_tree_s_tool_moved_goes_on_as_that_build_same_pid_lock_kept() {
    let w = world("check-work-moved");
    let mut child = std::process::Command::new("setsid")
        .arg(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "runner::check::moved::tests::the_tier_s_runner_of_the_test_below",
        ])
        .env("T184_RUNNER_COMMON", &w.common)
        // its exec is a child's (486 T18)
        .env(crate::runner::EXEC_CHILD, "1")
        .env("L7R_GATE_BUILD", OWN)
        .env("LANE_IDLE_S", "0")
        .env_remove("L7R_LANE_LOCK_FD")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let down = w.common.join("handed-down");
    // the stand-in's `echo >` makes the file before it writes the line: wait for the whole line (468 T138: read empty once in 800 runs)
    let _ = (0..1500).find(|_| {
        std::thread::sleep(Duration::from_millis(20));
        // both read every poll: a `||` whose first read held at once left its second a line no run reached (repair r214)
        let back = returned(&w.common).exists();
        std::fs::read_to_string(&down).is_ok_and(|s| s.ends_with('\n')) || back
    });
    let why = std::fs::read_to_string(returned(&w.common)).unwrap_or_default();
    assert!(!returned(&w.common).exists(), "{why}");
    assert!(down.exists());
    // the tree's launcher runs as the tier's runner, handed the tier's lock
    let said = std::fs::read_to_string(&down).unwrap();
    let words = format!("lane --work --tier check {}", w.common.display());
    assert!(said.trim_end().ends_with(&words), "{said}");
    assert_eq!(holder(&w.common), Some(child.id()));
    let head = git(&w.land, &["rev-parse", "HEAD"]);
    let own = lines(&w.common);
    let events: Vec<&str> = own.iter().filter_map(|l| l["event"].as_str()).collect();
    // no snapshot run on the old build: its start, and its stop naming the move
    assert_eq!(events, ["start", "rebuild", "rebuilt", "stop"]);
    assert_eq!(own[3]["why"], json!(format!("the lane's tree's tool moved under this runner (its build is of aaaaaaaaaa, the tree's tool now of {}): the runner goes on as the tree's, the same pid (461 T153)", &head[..10])));
    let stopped = stop(&w.common, true, 5.0);
    assert_eq!(
        stopped.stdout,
        format!(
            "lane: the correctness tier's runner (pid {}) stopped at once (NOW=1)\n",
            child.id()
        )
    );
    assert!(!child.wait().unwrap().success());
    assert_eq!(holder(&w.common), None);
    assert!(!crate::runner::held_at(&lock_path(&w.common)));
}

/// The loop asks before each step: where the tool moved it ends with that `stop` line and runs no step.
#[test]
fn the_loop_ends_on_a_moved_tool_with_its_stop_line_before_any_step() {
    let w = world("check-loop-moved");
    let steps = std::cell::Cell::new(0);
    let mut step = || Ok(steps.replace(steps.get() + 1) > 0);
    let mut moved = || Some("moved under it".to_owned());
    let mut run = crate::runner::check::Run {
        common: &w.common,
        pid: 4242,
        idle_s: 30.0,
        poll_s: 5.0,
        now: &|| 0.0,
        sleep: &|s| assert!(s >= 0.0),
        step: &mut step,
        moved: &mut moved,
    };
    assert_eq!(
        crate::runner::check::work(&mut run),
        Ok("moved under it".to_owned())
    );
    assert_eq!(steps.get(), 0);
    // the step and the sleep the loop was handed, as the loop would have run them
    assert_eq!((run.step)(), Ok(false));
    (run.sleep)(0.0);
    assert_eq!(lines(&w.common).pop().unwrap()["why"], "moved under it");
}

/// It asks once a HEAD of the lane's tree, never with no lane's tree, under a hold or while the tree is held, and a build that
/// fails leaves the runner on its own build.
#[test]
fn the_ask_is_made_once_a_head_and_never_while_the_tree_or_the_lane_is_held() {
    let w = world("check-outrun");
    let head = git(&w.land, &["rev-parse", "HEAD"]);
    let mut seen = None;
    // no lane's tree, or one that is no repository: nothing asked
    assert!(outrun(&w.common, None, Some(OWN), &mut seen).is_none());
    assert!(outrun(&w.common, Some(Path::new("/nowhere")), Some(OWN), &mut seen).is_none());
    assert_eq!(seen, None);
    // a hold standing: not asked, and asked again once it is lifted
    let standing = l7r_shared::lane_hold::Hold {
        utc: "2026-11-29T05:00:00Z".to_owned(),
        reason: "a landing by hand".to_owned(),
        who: "the tree c".to_owned(),
    };
    l7r_shared::lane_hold::write(&w.common, &standing).unwrap();
    assert!(outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).is_none());
    l7r_shared::lane_hold::remove(&w.common).unwrap();
    // the tree held by a batch: put off
    let batch = crate::tree_lock::take(&w.common, "a batch")
        .unwrap()
        .unwrap();
    assert!(outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).is_none());
    assert_eq!(seen, None);
    drop(batch);
    // asked: it moved
    let m = outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).unwrap();
    assert_eq!(m.launcher, w.land.join("scripts/gates/l7r-gate.sh"));
    assert_eq!(seen.as_deref(), Some(head.as_str()));
    // the same HEAD: not asked again
    assert!(outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).is_none());
    // a new HEAD whose build fails: the runner stays on its own build, the HEAD marked asked
    commit(&w.land, "b.txt", "b\n");
    git(&w.land, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    std::fs::write(w.common.join("build-fails"), "").unwrap();
    assert!(outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).is_none());
    assert_eq!(seen, Some(git(&w.land, &["rev-parse", "HEAD"])));
}

/// A tree whose HEAD origin/main does not hold - an open batch's carry, its lock let go while the batch waits for its review or its
/// fix-up - is unlanded code: the ask put off, the HEAD not marked seen, and asked once origin/main holds it (lane-22's review, f31).
#[test]
fn a_tree_at_an_open_batch_s_carry_is_not_asked_until_origin_main_holds_its_head() {
    let w = world("check-outrun-carry");
    let mut seen = None;
    commit(&w.land, "carried.txt", "a batch's carry\n");
    let head = git(&w.land, &["rev-parse", "HEAD"]);
    assert!(outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).is_none());
    assert_eq!(seen, None);
    // landed: origin/main at the carry, so the tree is landed code and the ask is made
    git(&w.land, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    assert!(outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).is_some());
    assert_eq!(seen.as_deref(), Some(head.as_str()));
}

/// THE TOOLS FROM DEVELOP (464 T62): under the staged tiers the runner is develop's tools build, so the ask is keyed on develop's
/// tip, made though the lane's tree stands at an open batch's carry origin/main lacks, and made again only once develop moves.
#[test]
fn under_the_staged_tiers_the_ask_follows_develop_not_the_lane_tree() {
    let w = world("check-outrun-develop");
    let clone = w.common.parent().unwrap();
    std::fs::create_dir_all(clone.join("docs/settings")).unwrap();
    std::fs::write(
        clone.join("docs/settings/switches.json"),
        r#"{"hand-in-base": {"state": "staged", "why": "t", "who": "t", "utc": "t"}}"#,
    )
    .unwrap();
    let mut seen = None;
    commit(&w.land, "carried.txt", "a batch's carry\n");
    let develop = git(&w.land, &["rev-parse", "refs/heads/develop"]);
    assert!(outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).is_some());
    assert_eq!(seen.as_deref(), Some(develop.as_str()));
    // the lane's tree moves again, develop does not: not asked
    commit(&w.land, "again.txt", "another carry\n");
    assert!(outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).is_none());
    // develop moves: asked
    git(&w.land, &["update-ref", "refs/heads/develop", "HEAD"]);
    assert!(outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).is_some());
}

/// An `exec` that fails, as one whose launcher is gone.
fn refused(_: &Path, _: &Path, _: i32) -> std::io::Error {
    std::io::Error::other("no such launcher")
}

#[test]
fn an_exec_that_fails_ends_the_tier_s_runner_with_a_second_stop_line_its_lock_let_go() {
    let w = world("check-exec-fails");
    let env = |k: &str| (k == "L7R_GATE_BUILD").then(|| OWN.to_owned());
    let done = crate::runner::check::work_cli_with(&w.common, &env, refused);
    let said = format!(
        "lane: {}: no such launcher",
        w.land.join("scripts/gates/l7r-gate.sh").display()
    );
    assert_eq!((done.stderr, done.code), (format!("{said}\n"), 1));
    let own = lines(&w.common);
    assert_eq!(own.len(), 5);
    assert_eq!(own[4]["why"], json!(format!("error: {said}")));
    assert!(!crate::runner::held_at(&lock_path(&w.common)));
}

/// The tier's real exec of a launcher that is gone returns its error, run in a child of the test binary (486 T18,
/// `runner::exec_tests`).
#[test]
fn the_tier_s_real_exec_of_a_launcher_that_is_gone_returns_its_error() {
    let test = "runner::check::moved::tests::the_tier_s_real_exec_of_a_launcher_that_is_gone_returns_its_error";
    let kind = crate::runner::exec_tests::in_a_child(test, || {
        super::exec_live(
            Path::new("/nowhere/l7r-gate.sh"),
            Path::new("/nowhere/.git"),
            9,
        )
    });
    assert!(kind.as_deref().is_none_or(|k| k == "NotFound"), "{kind:?}");
}

/// 470 T134: the ask that builds says so on the lane's log - a `rebuild` line of the tier's as the build starts and a `rebuilt` line
/// as it ends, its seconds, whether the tool moved and whether it built - so the status line reads `rebuilding tools since H:MM`
/// for the minutes the build takes (check-1249's 4.5, 2026-12-05). An ask that builds nothing writes neither.
#[test]
fn the_ask_that_builds_writes_its_rebuild_and_rebuilt_lines_and_one_that_builds_nothing_none() {
    let w = world("check-outrun-lines");
    let mut seen = None;
    let pid = std::process::id();
    // no id handed to this runner: nothing built, nothing said
    assert!(outrun(&w.common, Some(&w.land), None, &mut seen).is_none());
    assert!(lines(&w.common).is_empty());
    seen = None;
    assert!(outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).is_some());
    let own = lines(&w.common);
    let events: Vec<&str> = own.iter().filter_map(|l| l["event"].as_str()).collect();
    assert_eq!(events, ["rebuild", "rebuilt"]);
    assert_eq!(
        (&own[0]["tier"], &own[0]["pid"]),
        (&json!("check"), &json!(pid))
    );
    assert_eq!(
        (&own[1]["tier"], &own[1]["moved"], &own[1]["ok"]),
        (&json!("check"), &json!(true), &json!(true))
    );
    assert!(own[1]["seconds"].as_f64().is_some_and(|s| s >= 0.0));
    // a build that fails ends its rebuild too, `ok` false
    commit(&w.land, "b.txt", "b\n");
    git(&w.land, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    std::fs::write(w.common.join("build-fails"), "").unwrap();
    assert!(outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).is_none());
    let own = lines(&w.common);
    assert_eq!(
        (&own[3]["event"], &own[3]["moved"], &own[3]["ok"]),
        (&json!("rebuilt"), &json!(false), &json!(false))
    );
}
