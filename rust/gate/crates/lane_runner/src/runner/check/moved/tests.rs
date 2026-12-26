// The correctness tier's runner as the build of the lane's tree. Its loop compares its build with that tree's tool before each
// step, and goes on as the tree's launcher where they differ, with the same pid and its lock handed down. It asks for no build
// while another holds the tree, while the lane is held, or while the HEAD it last asked at has not moved.

use std::path::{Path, PathBuf};
use std::time::Duration;

use l7r_gate_core::ci::fixtures::{commit, git, scratch};
use l7r_gate_task_tree::told::Told;
use l7r_os::tempdir::TempDir;
use serde_json::json;

use super::outrun;
use crate::runner::check::{holder, lock_path, stop};
use crate::tier::lines;

// A stand-in for the lane tree's launcher. It "builds", failing where `<common>/build-fails` exists, and prints its binary,
// `<common>/tool`, whose id the test writes beside it in `tool.build.json`. Asked for no wait it says that develop's build is owed while
// `<common>/owed` exists, and each such ask is a line of `<common>/asked`. Run as a runner that was handed its lock
// (`L7R_LANE_LOCK_FD`) it writes the descriptor and its words to `<common>/handed-down` and sleeps, keeping the descriptor. It
// finds the common directory from its tree's `.git` file with shell builtins alone: a `$(git ...)` whose fork fails on a crowded
// machine would leave the path empty, and the tests would fail for no fault of the code.
const STAMPED: &str = "#!/bin/sh\n\
    read -r _ g < \"${0%/scripts/gates/*}/.git\"; c=${g%/worktrees/*}\n\
    [ -e \"$c/build-fails\" ] && { echo 'error[E0425]: cannot find value `x`' >&2; exit 1; }\n\
    [ -n \"$L7R_GATE_TOOLS_AHEAD\" ] && echo ask >> \"$c/asked\"\n\
    [ -n \"$L7R_GATE_TOOLS_AHEAD\" ] && [ -e \"$c/owed\" ] && { echo \"$c/tool\"; echo owed; exit 0; }\n\
    [ -n \"$L7R_GATE_PRINT_FRESH\" ] && { echo \"$c/tool\"; exit 0; }\n\
    [ -n \"$L7R_LANE_LOCK_FD\" ] && { echo \"$L7R_LANE_LOCK_FD $*\" > \"$c/handed-down\"; exec sleep 30; }\n\
    exit 0\n";

const OWN: &str = r#"{"commit": "aaaaaaaaaaaa1111", "dirty": {}}"#;

pub(super) struct World {
    // The clone's repository, described and not made (`task_tree`'s `told`), or the directory of a real one.
    _repo: Result<Told, TempDir>,
    pub(super) common: PathBuf,
    pub(super) land: PathBuf,
}

// A clone with the tiers' branches, and the lane's tree in the pool's registry with [`STAMPED`] for its launcher. The tree's tool
// is built from its HEAD, which is not [`OWN`].
pub(super) fn world(tag: &str) -> World {
    let dir = scratch(tag);
    let clone = dir.path().join("repo");
    let told = l7r_gate_task_tree::told::empty(dir, &clone);
    // The locks are part of what these tests read.
    told.real_locks();
    made(Ok(told), &clone)
}

// [`world`] on a real repository, for a runner in a process of its own.
fn real_world(tag: &str) -> World {
    let dir = scratch(tag);
    let clone = dir.path().join("repo");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q", "-b", "main"]);
    made(Err(dir), &clone)
}

fn made(repo: Result<Told, TempDir>, clone: &Path) -> World {
    git(clone, &["config", "user.email", "t@t"]);
    git(clone, &["config", "user.name", "t"]);
    let script = clone.join("scripts/gates/l7r-gate.sh");
    std::fs::create_dir_all(script.parent().unwrap()).unwrap();
    l7r_gate_core::write_executable(&script, STAMPED);
    commit(clone, "a.txt", "a\n");
    for r in [
        "refs/heads/staging",
        "refs/heads/develop",
        "refs/remotes/origin/main",
    ] {
        git(clone, &["update-ref", r, "HEAD"]);
    }
    let land = clone.with_file_name("repo-land");
    git(
        clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &land.to_string_lossy(),
            "HEAD",
        ],
    );
    // The described tree writes its files with no executable bit, which git's checkout would keep.
    l7r_gate_core::write_executable(&land.join("scripts/gates/l7r-gate.sh"), STAMPED);
    let common = clone.join(".git");
    let entry = l7r_text::builder_pool::Tree {
        tree: land.clone(),
        feature: String::new(),
        tasks: vec![l7r_text::builder_pool::LANE.to_owned()],
        since: "2026-11-29T00:00:00Z".to_owned(),
    };
    l7r_text::builder_pool::write(&common, &[entry]).unwrap();
    let head = git(&land, &["rev-parse", "HEAD"]);
    std::fs::write(
        common.join("tool.build.json"),
        format!(r#"{{"commit": "{head}", "dirty": {{}}}}"#),
    )
    .unwrap();
    World {
        _repo: repo,
        common,
        land,
    }
}

// Where the runner of the test below leaves what it said, should it ever return.
fn returned(common: &Path) -> PathBuf {
    common.with_extension("returned")
}

// The child of the test below: this test binary run again as the tier's runner, in the common directory that `T184_RUNNER_COMMON`
// names. Where the tree's tool moved it never returns, and one that does return writes a file that the test below looks for. When
// the harness runs this test on its own, the runner is given a directory that does not exist, which it refuses before it takes its
// lock.
#[test]
fn the_tier_s_runner_of_the_test_below() {
    let none = std::env::temp_dir().join(format!("t184-no-common-{}", std::process::id()));
    let named = std::env::var("T184_RUNNER_COMMON").ok();
    if named.is_some() {
        // the child stands in for the program, so it reads the environment it was given
        l7r_text::env::started();
    }
    let common = named.map_or(none, PathBuf::from);
    let done = crate::runner::check::work_cli(&common, &|k| std::env::var(k).ok());
    std::fs::write(returned(&common), done.stdout + &done.stderr).unwrap();
    let said = std::fs::read_to_string(returned(&common)).unwrap();
    std::fs::remove_file(returned(&common)).unwrap();
    assert_eq!(
        said,
        format!("lane: {} is no git directory\n", common.display())
    );
}

// The runner starts again on the lane tree's new build. It writes a `stop` line that says so and goes on as the tree's launcher
// under the same pid, the tier's lock held by the descriptor handed down, so `make lane-stop NOW=1` ends it and nothing comes up
// after.
#[test]
fn a_tier_runner_whose_lane_tree_s_tool_moved_goes_on_as_that_build_same_pid_lock_kept() {
    let w = real_world("check-work-moved");
    let mut child = std::process::Command::new("setsid")
        .arg(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "runner::check::moved::tests::the_tier_s_runner_of_the_test_below",
        ])
        .env("T184_RUNNER_COMMON", &w.common)
        // Allows this child its `exec`.
        .env(crate::runner::EXEC_CHILD, "1")
        .env("L7R_GATE_BUILD", OWN)
        .env("LANE_IDLE_S", "0")
        .env_remove("L7R_LANE_LOCK_FD")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let down = w.common.join("handed-down");
    // The stand-in's `echo >` makes the file before it writes the line, so the whole line is waited for.
    let _ = (0..1500).find(|_| {
        std::thread::sleep(Duration::from_millis(20));
        // Both are read at every poll. Behind a `||`, the second would be a line that no run reaches whenever the first holds at
        // once.
        let back = returned(&w.common).exists();
        std::fs::read_to_string(&down).is_ok_and(|s| s.ends_with('\n')) || back
    });
    let why = std::fs::read_to_string(returned(&w.common)).unwrap_or_default();
    assert!(!returned(&w.common).exists(), "{why}");
    assert!(down.exists());
    // The tree's launcher now runs as the tier's runner and was handed the tier's lock.
    let said = std::fs::read_to_string(&down).unwrap();
    let words = format!("lane --work --tier check {}", w.common.display());
    assert!(said.trim_end().ends_with(&words), "{said}");
    assert_eq!(holder(&w.common), Some(child.id()));
    let head = git(&w.land, &["rev-parse", "HEAD"]);
    let own = lines(&w.common);
    let events: Vec<&str> = own.iter().filter_map(|l| l["event"].as_str()).collect();
    // The old build ran no snapshot: there are its start, the build of the tool, and its stop naming the move.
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
    assert!(!crate::locks::held_at(&lock_path(&w.common)));
}

// The loop asks before each step: where the tool moved it ends with that `stop` line and runs no step.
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
    // The step and the sleep that the loop was handed and never called.
    assert_eq!((run.step)(), Ok(false));
    (run.sleep)(0.0);
    assert_eq!(lines(&w.common).pop().unwrap()["why"], "moved under it");
}

// Catches a runner that every filing onto `develop` sent back to the start of its step (five times in 18 minutes, 2026-12-24): a
// move whose build is the running program leaves it running, its step made, with no line that it moved; one of another program ends
// the loop before the next step.
#[test]
fn a_move_of_documents_alone_leaves_the_runner_running_and_one_of_the_program_replaces_it() {
    let w = world("check-moved-documents");
    let clone = w.common.parent().unwrap();
    let by = l7r_lane::tiers::By {
        why: "t",
        who: "test",
        utc: "2026-12-24T12:00:00Z",
    };
    l7r_lane::tiers::set(clone, l7r_lane_facts::knobs::HAND_IN_BASE, "staged", by).unwrap();
    let own = r#"{"commit": "documents-alone", "dirty": {}}"#;
    let tool = w.common.join("tool");
    std::os::unix::fs::symlink(std::env::current_exe().unwrap(), &tool).unwrap();
    let mut seen = None;
    let mut asked = || outrun(&w.common, Some(&w.land), Some(own), &mut seen).map(|m| m.why);
    let steps = std::cell::Cell::new(0);
    // each step moves `develop`: the first a filing's, the second a tool's
    let mut step = || {
        steps.set(steps.get() + 1);
        commit(&w.land, "note.md", &format!("{}\n", steps.get()));
        git(&w.land, &["update-ref", "refs/heads/develop", "HEAD"]);
        let head = git(&w.land, &["rev-parse", "HEAD"]);
        let id = format!(r#"{{"commit": "{head}", "dirty": {{}}}}"#);
        std::fs::write(w.common.join("tool.build.json"), id).unwrap();
        if steps.get() == 2 {
            std::fs::remove_file(&tool).unwrap();
            std::fs::write(&tool, "another program").unwrap();
        }
        Ok(true)
    };
    let mut run = crate::runner::check::Run {
        common: &w.common,
        pid: 4242,
        idle_s: 30.0,
        poll_s: 5.0,
        now: &|| 0.0,
        sleep: &|_| (),
        step: &mut step,
        moved: &mut asked,
    };
    let why = crate::runner::check::work(&mut run).unwrap();
    assert!(why.contains("tool moved under this runner"), "{why}");
    assert_eq!(steps.get(), 2);
    let own = lines(&w.common);
    let events: Vec<&str> = own.iter().filter_map(|l| l["event"].as_str()).collect();
    assert_eq!(events, ["start", "rebuilt", "rebuilt", "rebuilt", "stop"]);
}

// Sets the clone's `hand-in-base` to `staged`.
fn staged(w: &World) {
    let by = l7r_lane::tiers::By {
        why: "t",
        who: "test",
        utc: "2026-12-24T18:30:00Z",
    };
    let clone = w.common.parent().unwrap();
    l7r_lane::tiers::set(clone, l7r_lane_facts::knobs::HAND_IN_BASE, "staged", by).unwrap();
}

// Catches a promotion that stands still for the tools: while develop's build is owed each step runs, on the build that stands and with
// no `rebuild` line for the status line to show, and once it is there it is taken before the step after.
#[test]
fn a_batch_is_formed_while_a_refresh_runs_and_the_new_build_is_taken_before_the_one_after() {
    let w = world("check-moved-owed");
    staged(&w);
    let put = |name: &str, text: &str| std::fs::write(w.common.join(name), text).unwrap();
    put("tool.build.json", OWN);
    put("owed", "");
    let mut seen = None;
    let mut asked = || outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).map(|m| m.why);
    let steps = std::cell::Cell::new(0);
    let mut step = || {
        steps.set(steps.get() + 1);
        // the refresh ends during the second step
        if steps.get() == 2 {
            put("tool.build.json", r#"{"commit": "bbbbbbbbbbbb2222"}"#);
            std::fs::remove_file(w.common.join("owed")).unwrap();
        }
        Ok(true)
    };
    let mut run = crate::runner::check::Run {
        common: &w.common,
        pid: 4242,
        idle_s: 30.0,
        poll_s: 5.0,
        now: &|| 0.0,
        sleep: &|_| (),
        step: &mut step,
        moved: &mut asked,
    };
    let why = crate::runner::check::work(&mut run).unwrap();
    assert!(why.contains("the tree's tool now of bbbbbbbbbb"), "{why}");
    assert_eq!(steps.get(), 2);
    let own = lines(&w.common);
    let events: Vec<&str> = own.iter().filter_map(|l| l["event"].as_str()).collect();
    assert_eq!(events, ["start", "rebuilt", "stop"]);
}

// Catches a tip marked as seen on the answer "not built yet", whose build no later ask would then start or take: it is asked for at
// every step until the refresh has made it or failed, and not after. A newer kept build is taken while the tip's own is still owed.
#[test]
fn an_owed_build_is_asked_for_at_each_step_until_it_is_there_and_a_newer_kept_one_is_taken_meanwhile(
) {
    let w = world("check-moved-again");
    staged(&w);
    let put = |name: &str, text: &str| std::fs::write(w.common.join(name), text).unwrap();
    put("tool.build.json", OWN);
    put("owed", "");
    // a validation batch holds the lane's tree, which this ask does not touch
    let _batch = crate::tree_lock::take(&w.common, "a batch")
        .unwrap()
        .unwrap();
    let mut seen = None;
    let mut ask = || outrun(&w.common, Some(&w.land), Some(OWN), &mut seen);
    let asked = || {
        std::fs::read_to_string(w.common.join("asked"))
            .unwrap()
            .lines()
            .count()
    };
    assert_eq!((ask(), ask()), (None, None));
    assert_eq!(asked(), 2);
    assert!(lines(&w.common).is_empty());
    put("tool.build.json", r#"{"commit": "bbbbbbbbbbbb2222"}"#);
    assert!(ask().is_some());
    put("tool.build.json", OWN);
    std::fs::remove_file(w.common.join("owed")).unwrap();
    assert_eq!((ask(), ask()), (None, None));
    assert_eq!(asked(), 4);
}

// It asks once for each HEAD of the lane's tree. It never asks with no lane's tree, under a hold or while another holds the tree,
// and a build that fails leaves the runner on its own build.
#[test]
fn the_ask_is_made_once_a_head_and_never_while_the_tree_or_the_lane_is_held() {
    let w = world("check-outrun");
    let head = git(&w.land, &["rev-parse", "HEAD"]);
    let mut seen = None;
    // No lane's tree, or one that is no repository: nothing is asked.
    assert!(outrun(&w.common, None, Some(OWN), &mut seen).is_none());
    assert!(outrun(&w.common, Some(Path::new("/nowhere")), Some(OWN), &mut seen).is_none());
    assert_eq!(seen, None);
    // A hold stands: it does not ask now, but does once the hold is lifted.
    let standing = l7r_lane::lane_hold::Hold {
        utc: "2026-11-29T05:00:00Z".to_owned(),
        reason: "a landing by hand".to_owned(),
        who: "the tree c".to_owned(),
        wind_down: false,
    };
    l7r_lane::lane_hold::write(&w.common, &standing).unwrap();
    assert!(outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).is_none());
    l7r_lane::lane_hold::remove(&w.common).unwrap();
    // A batch holds the tree: put off.
    let batch = crate::tree_lock::take(&w.common, "a batch")
        .unwrap()
        .unwrap();
    assert!(outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).is_none());
    assert_eq!(seen, None);
    drop(batch);
    // Asked: the tool moved.
    let m = outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).unwrap();
    assert_eq!(m.launcher, w.land.join("scripts/gates/l7r-gate.sh"));
    assert_eq!(seen.as_deref(), Some(head.as_str()));
    // The same HEAD: not asked again.
    assert!(outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).is_none());
    // A new HEAD whose build fails: the runner stays on its own build, and the HEAD is marked as asked.
    commit(&w.land, "b.txt", "b\n");
    git(&w.land, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    std::fs::write(w.common.join("build-fails"), "").unwrap();
    assert!(outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).is_none());
    assert_eq!(seen, Some(git(&w.land, &["rev-parse", "HEAD"])));
}

// A tree whose HEAD `origin/main` does not hold is at an open batch's carry, which is unlanded code: the batch let the lock go
// while it waits for its review or its fix-up. The ask is put off with the HEAD not marked as seen, and made once `origin/main`
// holds it.
#[test]
fn a_tree_at_an_open_batch_s_carry_is_not_asked_until_origin_main_holds_its_head() {
    let w = world("check-outrun-carry");
    let mut seen = None;
    commit(&w.land, "carried.txt", "a batch's carry\n");
    let head = git(&w.land, &["rev-parse", "HEAD"]);
    assert!(outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).is_none());
    assert_eq!(seen, None);
    // Landed: `origin/main` is at the carry, so the tree holds landed code and the ask is made.
    git(&w.land, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    assert!(outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).is_some());
    assert_eq!(seen.as_deref(), Some(head.as_str()));
}

// Under the staged tiers the runner is develop's build of the tools. So the ask follows the tip of `develop`: it is made even while
// the lane's tree stands at a carry that `origin/main` lacks, and made again only once `develop` moves.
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
    // The lane's tree moves again and `develop` does not: not asked.
    commit(&w.land, "again.txt", "another carry\n");
    assert!(outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).is_none());
    // `develop` moves: asked.
    git(&w.land, &["update-ref", "refs/heads/develop", "HEAD"]);
    assert!(outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).is_some());
}

// Catches a runner that promotes and starts builders for days as the binary it was started from: a hold on validation, under which
// it goes on, stops no ask of `develop`'s build, which is made apart from the lane's tree.
#[test]
fn under_a_hold_at_staged_the_check_runner_still_follows_develop() {
    let w = world("check-outrun-held");
    let by = l7r_lane::tiers::By {
        why: "511 T23",
        who: "test",
        utc: "2026-12-23T12:00:00Z",
    };
    let clone = w.common.parent().unwrap();
    l7r_lane::tiers::set(clone, l7r_lane_facts::knobs::HAND_IN_BASE, "staged", by).unwrap();
    let hold = l7r_lane::lane_hold::Hold {
        utc: "2026-12-22T19:24:00Z".to_owned(),
        reason: "validation held".to_owned(),
        who: "the tree c".to_owned(),
        wind_down: false,
    };
    l7r_lane::lane_hold::write(&w.common, &hold).unwrap();
    let mut seen = None;
    assert!(outrun(&w.common, Some(&w.land), Some(OWN), &mut seen).is_some());
    assert_eq!(
        seen,
        Some(git(&w.land, &["rev-parse", "refs/heads/develop"]))
    );
}

// An `exec` that fails, as one whose launcher is gone does.
fn refused(_: &Path, _: &Path, _: i32) -> std::io::Error {
    std::io::Error::other("no such launcher")
}

#[test]
fn an_exec_that_fails_ends_the_tier_s_runner_with_a_second_stop_line_its_lock_let_go() {
    let w = world("check-exec-fails");
    let env = |k: &str| (k == "L7R_GATE_BUILD").then(|| OWN.to_owned());
    let done = crate::runner::stand_in::on_clock(&|_| (), |clock| {
        crate::runner::check::work_cli_with(&w.common, &env, refused, clock)
    });
    let said = format!(
        "lane: {}: no such launcher",
        w.land.join("scripts/gates/l7r-gate.sh").display()
    );
    assert_eq!((done.stderr, done.code), (format!("{said}\n"), 1));
    let own = lines(&w.common);
    assert_eq!(own.len(), 5);
    assert_eq!(own[4]["why"], json!(format!("error: {said}")));
    assert!(!crate::locks::held_at(&lock_path(&w.common)));
}

// The tier's real `exec` of a launcher that is gone returns its error. It runs in a child of the test binary
// (`runner::exec_tests`).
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

// An ask that builds says so in the lane's log, with a `rebuild` line of the tier's as the build starts and a `rebuilt` line as it
// ends. A build can take minutes, and the status line would otherwise show a runner that does nothing. An ask that builds nothing
// writes neither.
#[test]
fn the_ask_that_builds_writes_its_rebuild_and_rebuilt_lines_and_one_that_builds_nothing_none() {
    let w = world("check-outrun-lines");
    let mut seen = None;
    let pid = std::process::id();
    // No id was handed to this runner: nothing is built and nothing said.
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
    // A build that fails writes its `rebuilt` line too, with `ok` false.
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
