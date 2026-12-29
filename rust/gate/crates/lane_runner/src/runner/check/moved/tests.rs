// The correctness tier's runner as the build of the lane's tree. Its loop compares its build with that tree's tool before each
// step, and goes on as the tree's launcher where they differ, with the same pid and its lock handed down. It asks for no build
// while another holds the tree, while the lane is held, or while the HEAD it last asked at has not moved.

use std::path::{Path, PathBuf};
use std::time::Duration;

use karo_gate_core::ci::fixtures::{commit, git, scratch};
use karo_gate_task_tree::told::Told;
use karo_os::tempdir::TempDir;
use serde_json::json;

use super::outrun;
use crate::runner::check::{holder, lock_path, stop};
use crate::tier::lines;

mod e2e;

// A stand-in for the lane tree's launcher. It "builds", failing where `<common>/build-fails` exists, and prints its binary,
// `<common>/tool`, whose id the test writes beside it in `tool.build.json`. Asked for no wait it says that develop's build is owed while
// `<common>/owed` exists, and each such ask is a line of `<common>/asked`. Run as a runner that was handed its lock
// (`KARO_LANE_LOCK_FD`) it writes the descriptor and its words to `<common>/handed-down` and sleeps, keeping the descriptor. It
// finds the common directory from its tree's `.git` file with shell builtins alone: a `$(git ...)` whose fork fails on a crowded
// machine would leave the path empty, and the tests would fail for no fault of the code.
const STAMPED: &str = "#!/bin/sh\n\
    read -r _ g < \"${0%/scripts/gates/*}/.git\"; c=${g%/worktrees/*}\n\
    [ -e \"$c/build-fails\" ] && { echo 'error[E0425]: cannot find value `x`' >&2; exit 1; }\n\
    [ -n \"$KARO_GATE_TOOLS_AHEAD\" ] && echo ask >> \"$c/asked\"\n\
    [ -n \"$KARO_GATE_TOOLS_AHEAD\" ] && [ -e \"$c/owed\" ] && { echo \"$c/tool\"; echo owed; exit 0; }\n\
    [ -n \"$KARO_GATE_PRINT_FRESH\" ] && { echo \"$c/tool\"; exit 0; }\n\
    [ -n \"$KARO_LANE_LOCK_FD\" ] && { echo \"$KARO_LANE_LOCK_FD $*\" > \"$c/handed-down\"; exec sleep 30; }\n\
    exit 0\n";

const OWN: &str = r#"{"commit": "aaaaaaaaaaaa1111", "dirty": {}}"#;

pub(super) struct World {
    // The clone's repository, described and not made (`task_tree`'s `told`), or the directory of a real one.
    _repo: Result<Told, TempDir>,
    pub(super) common: PathBuf,
    pub(super) land: PathBuf,
}

// A clone with the tiers' branches, and the tree that starts the runners, the registry's coordinator's, with [`STAMPED`] for its
// launcher. The tree's tool is built from its HEAD, which is not [`OWN`].
pub(super) fn world(tag: &str) -> World {
    let dir = scratch(tag);
    let clone = dir.path().join("repo");
    let told = karo_gate_task_tree::told::empty(dir, &clone);
    // The locks are part of what these tests read.
    told.real_locks();
    made(Ok(told), &clone)
}

fn made(repo: Result<Told, TempDir>, clone: &Path) -> World {
    git(clone, &["config", "user.email", "t@t"]);
    git(clone, &["config", "user.name", "t"]);
    let script = clone.join("scripts/gates/karo-gate.sh");
    std::fs::create_dir_all(script.parent().unwrap()).unwrap();
    karo_gate_core::write_executable(&script, STAMPED);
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
    karo_gate_core::write_executable(&land.join("scripts/gates/karo-gate.sh"), STAMPED);
    let common = clone.join(".git");
    karo_gate_core::ci::layout_world::name_coordinator(&common, &land);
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
    let own = r#"{"commit": "documents-alone", "dirty": {}}"#;
    let tool = w.common.join("tool");
    std::os::unix::fs::symlink(std::env::current_exe().unwrap(), &tool).unwrap();
    let mut seen = None;
    let mut asked = || outrun(&w.common, &w.land, Some(own), &mut seen).map(|m| m.why);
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

// Catches a promotion that stands still for the tools: while develop's build is owed each step runs, on the build that stands and with
// no `rebuild` line for the status line to show, and once it is there it is taken before the step after.
#[test]
fn a_batch_is_formed_while_a_refresh_runs_and_the_new_build_is_taken_before_the_one_after() {
    let w = world("check-moved-owed");
    let put = |name: &str, text: &str| std::fs::write(w.common.join(name), text).unwrap();
    put("tool.build.json", OWN);
    put("owed", "");
    let mut seen = None;
    let mut asked = || outrun(&w.common, &w.land, Some(OWN), &mut seen).map(|m| m.why);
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
    let put = |name: &str, text: &str| std::fs::write(w.common.join(name), text).unwrap();
    put("tool.build.json", OWN);
    put("owed", "");
    // a validation batch holds the lane's tree, which this ask does not touch
    let _batch = crate::tree_lock::take(&w.common, "a batch")
        .unwrap()
        .unwrap();
    let mut seen = None;
    let mut ask = || outrun(&w.common, &w.land, Some(OWN), &mut seen);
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

// It asks once for each tip of `develop`, never of a launcher's tree that is no repository, and a build that fails leaves the runner on
// its own build.
#[test]
fn the_ask_is_made_once_a_tip_and_a_failed_build_leaves_the_runner_on_its_own() {
    let w = world("check-outrun");
    let head = git(&w.land, &["rev-parse", "refs/heads/develop"]);
    let mut seen = None;
    assert!(outrun(&w.common, Path::new("/nowhere"), Some(OWN), &mut seen).is_none());
    assert_eq!(seen, None);
    // Asked: the tool moved.
    let m = outrun(&w.common, &w.land, Some(OWN), &mut seen).unwrap();
    assert_eq!(m.launcher, w.land.join("scripts/gates/karo-gate.sh"));
    assert_eq!(seen.as_deref(), Some(head.as_str()));
    // The same tip: not asked again.
    assert!(outrun(&w.common, &w.land, Some(OWN), &mut seen).is_none());
    // A new tip whose build fails: the runner stays on its own build, and the tip is marked as asked.
    commit(&w.land, "b.txt", "b\n");
    git(&w.land, &["update-ref", "refs/heads/develop", "HEAD"]);
    std::fs::write(w.common.join("build-fails"), "").unwrap();
    assert!(outrun(&w.common, &w.land, Some(OWN), &mut seen).is_none());
    assert_eq!(seen, Some(git(&w.land, &["rev-parse", "HEAD"])));
}

// The runner is develop's build of the tools. So the ask follows the tip of `develop`: it is made even while
// the lane's tree stands at a carry that `origin/main` lacks, and made again only once `develop` moves.
#[test]
fn the_ask_follows_develop_not_the_lane_tree() {
    let w = world("check-outrun-develop");
    let mut seen = None;
    commit(&w.land, "carried.txt", "a batch's carry\n");
    let develop = git(&w.land, &["rev-parse", "refs/heads/develop"]);
    assert!(outrun(&w.common, &w.land, Some(OWN), &mut seen).is_some());
    assert_eq!(seen.as_deref(), Some(develop.as_str()));
    // The lane's tree moves again and `develop` does not: not asked.
    commit(&w.land, "again.txt", "another carry\n");
    assert!(outrun(&w.common, &w.land, Some(OWN), &mut seen).is_none());
    // `develop` moves: asked.
    git(&w.land, &["update-ref", "refs/heads/develop", "HEAD"]);
    assert!(outrun(&w.common, &w.land, Some(OWN), &mut seen).is_some());
}

// Catches a runner that promotes and starts builders for days as the binary it was started from: a hold on validation, under which
// it goes on, stops no ask of `develop`'s build, which is made apart from the lane's tree.
#[test]
fn under_a_hold_the_check_runner_still_follows_develop() {
    let w = world("check-outrun-held");
    let hold = karo_lane::lane_hold::Hold {
        utc: "2026-12-22T19:24:00Z".to_owned(),
        reason: "validation held".to_owned(),
        who: "the tree c".to_owned(),
        wind_down: false,
    };
    karo_lane::lane_hold::write(&w.common, &hold).unwrap();
    let mut seen = None;
    assert!(outrun(&w.common, &w.land, Some(OWN), &mut seen).is_some());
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
    let env = |k: &str| (k == "KARO_GATE_BUILD").then(|| OWN.to_owned());
    let done = crate::runner::stand_in::on_clock(&|_| (), |clock| {
        crate::runner::check::work_cli_with(&w.common, &env, refused, clock)
    });
    let said = format!(
        "lane: {}: no such launcher",
        w.land.join("scripts/gates/karo-gate.sh").display()
    );
    assert_eq!((done.stderr, done.code), (format!("{said}\n"), 1));
    let own = lines(&w.common);
    assert_eq!(own.len(), 4);
    assert_eq!(own[3]["why"], json!(format!("error: {said}")));
    assert!(!crate::locks::held_at(&lock_path(&w.common)));
}

// The tier's real `exec` of a launcher that is gone returns its error. It runs in a child of the test binary
// (`runner::exec_tests`).
#[test]
fn the_tier_s_real_exec_of_a_launcher_that_is_gone_returns_its_error() {
    let test = "runner::check::moved::tests::the_tier_s_real_exec_of_a_launcher_that_is_gone_returns_its_error";
    let kind = crate::runner::exec_tests::in_a_child(test, || {
        super::exec_live(
            Path::new("/nowhere/karo-gate.sh"),
            Path::new("/nowhere/.git"),
            9,
        )
    });
    assert!(kind.as_deref().is_none_or(|k| k == "NotFound"), "{kind:?}");
}

// An ask that builds says so in the lane's log, with the tier's `rebuilt` line once it is settled and no `rebuild` line, since this
// runner stands still for no build. An ask that builds nothing writes none.
#[test]
fn the_ask_that_builds_writes_its_rebuilt_line_and_one_that_builds_nothing_none() {
    let w = world("check-outrun-lines");
    let mut seen = None;
    let pid = std::process::id();
    // No id was handed to this runner: nothing is built and nothing said.
    assert!(outrun(&w.common, &w.land, None, &mut seen).is_none());
    assert!(lines(&w.common).is_empty());
    seen = None;
    assert!(outrun(&w.common, &w.land, Some(OWN), &mut seen).is_some());
    let own = lines(&w.common);
    let events: Vec<&str> = own.iter().filter_map(|l| l["event"].as_str()).collect();
    assert_eq!(events, ["rebuilt"]);
    assert_eq!(own[0]["pid"], json!(pid));
    assert_eq!(
        (&own[0]["tier"], &own[0]["moved"], &own[0]["ok"]),
        (&json!("check"), &json!(true), &json!(true))
    );
    assert!(own[0]["seconds"].as_f64().is_some_and(|s| s >= 0.0));
    // A build that fails writes its `rebuilt` line too, with `ok` false.
    commit(&w.land, "b.txt", "b\n");
    git(&w.land, &["update-ref", "refs/heads/develop", "HEAD"]);
    std::fs::write(w.common.join("build-fails"), "").unwrap();
    assert!(outrun(&w.common, &w.land, Some(OWN), &mut seen).is_none());
    let own = lines(&w.common);
    assert_eq!(
        (&own[1]["event"], &own[1]["moved"], &own[1]["ok"]),
        (&json!("rebuilt"), &json!(false), &json!(false))
    );
}
