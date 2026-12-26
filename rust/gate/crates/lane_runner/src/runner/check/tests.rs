// The correctness tier's runner: its own lock and stop request, a start with no tiers' branches, the start and both stops of a real
// detached process, the ends of its loop, `make lane`'s lines, and the lane's wake blind to its `start` and `stop` lines.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{commit, git};
use l7r_gate_core::Reply;
use l7r_gate_task_tree::told::Told;
use l7r_os::tempdir::TempDir;
use serde_json::json;

use super::{
    argv, holder, lock_path, ready, snapshot_ref, start, stop, stop_path, stop_within, work,
    work_cli, Run,
};
use crate::runner::stand_in::{holding, on_clock};
use crate::tier::{lines, TIER};

const WAIT_S: f64 = 3.0;

// `make lane`'s lines of the tier, each branch's tip read from the test's own clone.
fn status(common: &Path) -> String {
    super::status(common, &|r| {
        crate::git::git(common, &["rev-parse", "-q", "--verify", &snapshot_ref(r)])
            .map(|s| s.trim().to_owned())
    })
}

struct World {
    // The clone's repository, described and not made (`task_tree`'s `told`), or the directory of a real one.
    _repo: Result<Told, TempDir>,
    root: PathBuf,
    common: PathBuf,
}

// Ends a runner that still holds the tier's lock when its test ends, because an assertion failed before the test's own stop. Left
// alone, a stand-in could run on for days. A test that holds the lock itself (`holding`) is never signaled: its group is the test run's.
impl Drop for World {
    fn drop(&mut self) {
        if holder(&self.common).is_some_and(|pid| pid != std::process::id()) {
            let _ = stop(&self.common, true, 2.0);
        }
    }
}

// A clone one directory down, its repository described. With `branches` it has `staging`, `develop` and `origin/main` at its one
// commit.
fn world(tag: &str, branches: bool) -> World {
    let dir = TempDir::new(tag);
    let root = dir.join("clone");
    let told = l7r_gate_task_tree::told::empty(dir, &root);
    // The locks are what these tests read.
    told.real_locks();
    made(Ok(told), root, branches)
}

// [`world`] on a real repository, for a test whose threads beside the loop ask git themselves.
fn real_world(tag: &str) -> World {
    let dir = TempDir::new(tag);
    let root = dir.join("clone");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    made(Err(dir), root, true)
}

fn made(repo: Result<Told, TempDir>, root: PathBuf, branches: bool) -> World {
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    commit(&root, "a.txt", "a\n");
    if branches {
        for r in [
            "refs/heads/staging",
            "refs/heads/develop",
            "refs/remotes/origin/main",
        ] {
            git(&root, &["update-ref", r, "HEAD"]);
        }
    }
    let common = root.join(".git");
    World {
        _repo: repo,
        root,
        common,
    }
}

// The tier's detached runner on a clock that each sleep moves, `at` called with the seconds gone after each.
fn work_on(w: &World, env: &dyn Fn(&str) -> Option<String>, at: &dyn Fn(f64)) -> Reply {
    on_clock(at, |clock| {
        super::work_cli_with(&w.common, env, super::moved::exec_live, clock)
    })
}

// A stand-in for the launcher run as the tier's runner, whose fifth argument is the common directory ([`argv`]). It takes the
// tier's lock and holds it, reading no stop request.
fn fake_launcher(dir: &Path) -> PathBuf {
    let exe = dir.join("l7r-gate-fake.sh");
    l7r_gate_core::write_executable(
        &exe,
        "#!/bin/sh\nexec 9<>\"$5/l7r-lane/check.lock\"\nflock -w 1 9 || exit 0\necho $$ > \"$5/l7r-lane/check.lock\"\nexec sleep 30\n",
    );
    exe
}

#[test]
fn the_tier_s_runner_has_its_own_lock_stop_request_and_command_line() {
    let w = world("check-runner-paths", false);
    assert!(lock_path(&w.common).ends_with("l7r-lane/check.lock"));
    assert!(stop_path(&w.common).ends_with("l7r-lane/check-stop-request"));
    let words = argv(Path::new("/x/l7r-gate"), &w.common);
    assert_eq!(
        words[..5],
        ["/x/l7r-gate", "lane", "--work", "--tier", "check"]
    );
    assert_eq!(words[5], w.common.to_string_lossy());
}

#[test]
fn a_start_with_no_tiers_branches_starts_nothing_and_says_so() {
    let w = world("check-runner-unready", false);
    assert!(!ready(&w.common));
    let said = start(&w.common, &fake_launcher(&w.root), "setsid", WAIT_S);
    assert_eq!(said.code, 0);
    assert_eq!(said.stdout, "lane: the correctness tier has no staging and develop branches (make tiers-init makes them) - its runner is not started\n");
    assert!(holder(&w.common).is_none());
    assert_eq!(status(&w.common), "");
    assert_eq!(
        stop(&w.common, false, 0.1).stdout,
        "lane: no correctness tier's runner\n"
    );
}

// Asserts LANE_STOPPED_BY_COMMAND.stopped_by_command.
#[test]
fn the_tier_s_runner_starts_once_and_stops_asked_or_at_once() {
    let w = world("check-runner-spawn", true);
    let exe = fake_launcher(&w.root);
    let started = start(&w.common, &exe, "setsid", WAIT_S);
    assert_eq!(started.code, 0, "{}", started.stderr);
    let pid = holder(&w.common).unwrap();
    assert_eq!(
        started.stdout,
        format!("lane: the correctness tier's runner started (pid {pid})\n")
    );
    let again = start(&w.common, &exe, "setsid", WAIT_S);
    assert_eq!(
        again.stdout,
        format!("lane: the correctness tier's runner already runs (pid {pid})\n")
    );
    assert!(status(&w.common).starts_with(&format!(
        "lane: the correctness tier: its runner pid {pid}; develop at "
    )));
    // The stand-in reads no request, so the stop says that it is asked and leaves it.
    let asked = stop(&w.common, false, 0.0);
    assert!(
        asked.stdout.contains("is asked to stop"),
        "{}",
        asked.stdout
    );
    assert_eq!(
        std::fs::read_to_string(stop_path(&w.common)).unwrap(),
        pid.to_string()
    );
    let now = stop(&w.common, true, 5.0);
    assert_eq!(
        now.stdout,
        format!("lane: the correctness tier's runner (pid {pid}) stopped at once (NOW=1)\n")
    );
    assert!(holder(&w.common).is_none());
    let last = lines(&w.common).pop().unwrap();
    assert_eq!(
        (
            last["event"].as_str(),
            last["why"].as_str(),
            last["tier"].as_str()
        ),
        (Some("stop"), Some("make lane-stop NOW=1"), Some(TIER))
    );
    // A launcher that cannot run.
    let gone = start(&w.common, &w.root.join("nowhere.sh"), "setsid", 0.0);
    assert_eq!(gone.code, 1);
    assert!(
        gone.stderr.contains("holds no lock after 0 s"),
        "{}",
        gone.stderr
    );
    let no_setsid = start(&w.common, &exe, "/no/such/setsid", 0.0);
    assert_eq!(no_setsid.code, 1);
    assert!(no_setsid.stderr.starts_with("lane: /no/such/setsid: "));
}

#[test]
fn a_stop_that_cannot_leave_its_request_says_why() {
    let w = world("check-runner-stop-unwritable", true);
    let runner = holding(&lock_path(&w.common));
    std::fs::create_dir_all(stop_path(&w.common)).unwrap();
    let said = stop(&w.common, false, 0.0);
    drop(runner);
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
    assert!(said.stderr.contains("check-stop-request"));
}

// A stop in the runner's first instant, with its lock taken and its pid not yet in the file, must wait for the pid and not say "no
// runner". The window is held open here.
#[test]
fn a_stop_while_the_runner_writes_its_pid_waits_for_it() {
    let w = world("check-runner-stop-window", true);
    let lock = lock_path(&w.common);
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    let runner = l7r_os::tool::flock_within(&lock, 1.0).unwrap().unwrap();
    std::fs::create_dir_all(stop_path(&w.common)).unwrap();
    let said = std::thread::scope(|s| {
        s.spawn(|| {
            std::thread::sleep(std::time::Duration::from_millis(5));
            std::fs::write(&lock, std::process::id().to_string()).unwrap();
        });
        stop(&w.common, false, 0.0)
    });
    drop(runner);
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
    assert!(said.stderr.contains("check-stop-request"));
}

// A lock still held once the wait for the pid is over is a runner left alive: the stop says so, signals nothing and writes no
// `stop` line. It would catch the stop saying that there is no runner. With the lock let go there is none, and it says that.
// Asserts LANE_STOPPED_BY_COMMAND.outcome_said_last.
#[test]
fn a_stop_past_the_wait_says_the_lock_is_held_and_not_that_there_is_no_runner() {
    let w = world("check-runner-stop-unnamed", true);
    let lock = lock_path(&w.common);
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    let runner = l7r_os::tool::flock_within(&lock, 1.0).unwrap().unwrap();
    for now in [true, false] {
        let said = stop_within(&w.common, now, 0.0, 0.0);
        assert_eq!((said.code, said.stderr.as_str()), (0, ""));
        assert_eq!(said.stdout, "lane: the correctness tier's lock is held, but the lock file names no live holder of it (a runner taking it, not yet written) - nothing signaled; run make lane-stop again\n");
    }
    assert!(!stop_path(&w.common).exists());
    assert!(crate::log::read(&w.common).to_vec().is_empty());
    // Let go by name: a child another test forks holds a copy of the lock until it execs.
    l7r_os::tool::flock_released(&runner);
    let gone = stop_within(&w.common, true, 0.0, 0.0);
    assert_eq!(gone.stdout, "lane: no correctness tier's runner\n");
}

// The loop driven on a clock of its own, its steps answered from `steps` in turn and then with false.
fn drive(
    w: &World,
    steps: Vec<Result<bool, String>>,
    idle_s: f64,
) -> (Result<String, String>, usize) {
    let clock = Cell::new(0.0);
    let now = || clock.get();
    let sleep = |s: f64| clock.set(clock.get() + s);
    let queue = RefCell::new(steps.into_iter());
    let count = Cell::new(0);
    let mut step = || {
        count.set(count.get() + 1);
        queue.borrow_mut().next().unwrap_or(Ok(false))
    };
    let mut run = Run {
        common: &w.common,
        pid: 4242,
        idle_s,
        poll_s: 5.0,
        now: &now,
        sleep: &sleep,
        step: &mut step,
        moved: &mut || None,
    };
    let done = work(&mut run);
    (done, count.get())
}

#[test]
fn the_loop_ends_idle_on_a_stop_request_or_on_an_error_each_with_its_line() {
    let w = world("check-runner-loop", true);
    // A stale request that names another runner is dropped at the start.
    std::fs::create_dir_all(stop_path(&w.common).parent().unwrap()).unwrap();
    std::fs::write(stop_path(&w.common), "1").unwrap();
    // It idles out after 30 s with no snapshot run, and a run restarts the clock.
    let (done, steps) = drive(&w, vec![Ok(false), Ok(true)], 30.0);
    assert_eq!(done, Ok("idle".to_owned()));
    assert_eq!(steps, 8);
    assert!(!stop_path(&w.common).exists());
    let own = lines(&w.common);
    assert_eq!(own[0]["event"], "start");
    assert_eq!(own[0]["pid"], 4242);
    assert_eq!(own[1]["why"], "idle");
    // A request that names it.
    std::fs::write(stop_path(&w.common), "4242").unwrap();
    let (done, steps) = drive(&w, Vec::new(), 30.0);
    assert_eq!((done, steps), (Ok("make lane-stop".to_owned()), 0));
    assert!(!stop_path(&w.common).exists());
    // A step's error.
    let (done, _) = drive(&w, vec![Err("broke".to_owned())], 30.0);
    assert_eq!(done, Err("broke".to_owned()));
    let last = lines(&w.common).pop().unwrap();
    assert_eq!(last["why"], "error: broke");
}

#[test]
fn the_detached_runner_takes_its_lock_runs_the_step_and_ends_idle() {
    let w = world("check-runner-cli", true);
    let env = |k: &str| (k == "LANE_IDLE_S").then(|| "0".to_owned());
    let said = work_cli(&w.common, &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        said.stdout,
        "lane: the correctness tier's runner stopped (idle)\n"
    );
    // The pool made the tier's tree under the tier's reserved name.
    assert!(w.root.with_file_name("clone-check").is_dir());
    let pool = l7r_text::builder_pool::read_all(&w.common);
    assert!(pool.iter().any(l7r_text::builder_pool::Tree::check));
    assert!(!super::super::held_at(&lock_path(&w.common)));
    // A knob that is no number, and a directory that does not exist.
    let bad = |k: &str| (k == "LANE_POLL_S").then(|| "soon".to_owned());
    assert_eq!(work_cli(&w.common, &bad).code, 2);
    assert_eq!(work_cli(&w.root.join("nowhere"), &|_| None).code, 1);
    // A step that fails, with `develop` gone.
    git(&w.root, &["update-ref", "-d", "refs/heads/develop"]);
    let failed = work_cli(&w.common, &env);
    assert_eq!(failed.code, 1);
    assert!(
        failed
            .stderr
            .starts_with("lane: the correctness tier's runner failed: "),
        "{}",
        failed.stderr
    );
}

// A lock handed down by the image this one replaced is adopted: the runner works under it and lets it go at its end.
#[test]
fn the_detached_runner_adopts_the_lock_handed_down() {
    use std::os::fd::IntoRawFd as _;
    let w = world("check-runner-adopt", true);
    let fd = l7r_os::tool::flock_within(&lock_path(&w.common), 1.0)
        .unwrap()
        .unwrap()
        .into_raw_fd()
        .to_string();
    let env = |k: &str| match k {
        "LANE_IDLE_S" => Some("0".to_owned()),
        "L7R_LANE_LOCK_FD" => Some(fd.clone()),
        _ => None,
    };
    let said = work_cli(&w.common, &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        said.stdout,
        "lane: the correctness tier's runner stopped (idle)\n"
    );
    assert!(!super::super::held_at(&lock_path(&w.common)));
}

#[test]
fn a_lock_another_runner_holds_is_left_to_it() {
    let w = world("check-runner-raced", true);
    let runner = holding(&lock_path(&w.common));
    let said = work_on(&w, &|_| None, &|_| {});
    drop(runner);
    assert_eq!((said.code, said.stdout.as_str()), (0, ""));
    // A lock path that cannot be opened.
    let other = world("check-runner-lock-dir", true);
    std::fs::create_dir_all(lock_path(&other.common)).unwrap();
    let said = work_cli(&other.common, &|_| None);
    assert_eq!(said.code, 1);
    assert!(said.stderr.contains("check.lock"), "{}", said.stderr);
}

#[test]
fn make_lane_shows_the_tier_s_last_snapshot_and_its_state() {
    let w = world("check-runner-status", true);
    let append =
        |event: &str, fields: serde_json::Value| super::append(&w.common, event, &fields).unwrap();
    let head = git(&w.root, &["rev-parse", "HEAD"]);
    let short = &head[..10];
    assert_eq!(
        status(&w.common),
        format!("lane: the correctness tier: no runner; develop at {short}, staging at {short}\n")
    );
    append("snapshot", json!({"id": "check-1", "snapshot": head}));
    assert!(status(&w.common).ends_with(&format!(
        "lane: the correctness tier's last snapshot check-1 ({short}): running\n"
    )));
    append(
        "run",
        json!({"id": "check-1", "code": 2, "red": ["hooks-test", "rust-test"]}),
    );
    assert!(status(&w.common).ends_with("): red in hooks-test, rust-test\n"));
    append("snapshot", json!({"id": "check-2", "snapshot": head}));
    append("run", json!({"id": "check-2", "code": 0, "red": []}));
    append("moved", json!({"id": "check-2"}));
    let green = format!("check-2 ({short}): green, develop moved to it\n");
    assert!(status(&w.common).ends_with(&green));
    git(&w.root, &["update-ref", "-d", "refs/heads/develop"]);
    assert!(status(&w.common).contains("develop at none"));
}

#[test]
fn the_lane_s_wake_reads_none_of_the_tier_s_lines() {
    let all = vec![
        json!({"event": "start", "pid": 1}),
        json!({"event": "start", "pid": 2, "tier": TIER}),
        json!({"event": "owed", "why": "check-red", "tier": TIER}),
    ];
    assert_eq!(crate::tier::lane_only(&all), all[..1]);
}

// A stand-in runner that ignores TERM (`trap '' TERM`, which its `exec` keeps) and holds the tier's lock.
fn deaf_launcher(dir: &Path) -> PathBuf {
    let exe = dir.join("l7r-gate-deaf.sh");
    l7r_gate_core::write_executable(
        &exe,
        "#!/bin/sh\ntrap '' TERM\nexec 9<>\"$5/l7r-lane/check.lock\"\nflock -w 1 9 || exit 0\necho $$ > \"$5/l7r-lane/check.lock\"\nexec sleep 30\n",
    );
    exe
}

// Asserts LANE_STOPPED_BY_COMMAND.stopped_by_command.
#[test]
fn a_runner_deaf_to_term_is_killed_and_a_stop_line_that_cannot_be_written_is_said() {
    let w = world("check-runner-deaf", true);
    let exe = deaf_launcher(&w.root);
    assert_eq!(start(&w.common, &exe, "setsid", WAIT_S).code, 0);
    let pid = holder(&w.common).unwrap();
    // The lane's log is a directory, so the `stop` line cannot be written.
    let log = w.common.join("l7r-lane/lane.jsonl");
    let _ = std::fs::remove_file(&log);
    std::fs::create_dir_all(&log).unwrap();
    let now = stop(&w.common, true, 0.02);
    assert_eq!(
        now.stdout,
        format!("lane: the correctness tier's runner (pid {pid}) stopped at once (NOW=1)\n")
    );
    assert!(!now.stderr.is_empty());
    assert!(holder(&w.common).is_none());
}

// Asserts LANE_STOPPED_BY_COMMAND.stopped_by_command.
#[test]
fn a_runner_that_heeds_its_stop_request_is_said_stopped_after_its_snapshot() {
    let w = world("check-runner-heeds", true);
    let runner = holding(&lock_path(&w.common));
    let pid = std::process::id();
    let asked = std::thread::scope(|s| {
        s.spawn(|| {
            let asked = || stop_path(&w.common).exists();
            assert!(crate::locks::within(30.0, asked));
            crate::probe::release(runner);
        });
        stop(&w.common, false, 30.0)
    });
    assert_eq!(
        asked.stdout,
        format!("lane: the correctness tier's runner (pid {pid}) stopped after its snapshot in flight\n")
    );
}

#[test]
fn the_detached_runner_sleeps_its_poll_between_steps_until_idle() {
    let w = world("check-runner-polls", true);
    let env = |k: &str| Some(if k == "LANE_IDLE_S" { "15" } else { "5" }.to_owned());
    let slept = Cell::new(0.0);
    let said = work_on(&w, &env, &|gone| slept.set(gone));
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        said.stdout,
        "lane: the correctness tier's runner stopped (idle)\n"
    );
    assert!((slept.get() - 15.0).abs() < 1e-9);
}

// A repair builder that the runner started and that still runs counts as work, so the runner does not idle out under it: it has to
// be there to wake the session if the builder ends with nothing handed in.
#[test]
fn the_runner_does_not_idle_out_while_a_repair_builder_it_started_runs() {
    use l7r_lane::{lane_wake::agent::LOG, lane_wake::agent::MOVED, lane_wake::agent::PID};
    use l7r_lane_facts::agent::ENV;
    let w = world("check-runner-builder", true);
    let builder = std::process::Command::new("sleep")
        .arg("60")
        .env(ENV, "check-7-r1")
        .spawn()
        .unwrap();
    let owed = json!({"tier": TIER, "id": "check-7", "repair": "r1", "line": "lane: red", MOVED: true, PID: builder.id(), LOG: "out.log", crate::dispatch::builder::FIELD: "/pool/t5"});
    crate::log::append(&w.common, "2026-12-03T10:00:00Z", "owed", &owed).unwrap();
    let env = |k: &str| Some(if k == "LANE_IDLE_S" { "10" } else { "5" }.to_owned());
    let (builder, slept) = (RefCell::new(builder), Cell::new(0.0));
    let said = work_on(&w, &env, &|gone| {
        slept.set(gone);
        if gone >= 30.0 {
            let mut b = builder.borrow_mut();
            let _ = b.kill();
            let _ = b.wait();
        }
    });
    assert_eq!(said.code, 0, "{}", said.stderr);
    // It stayed until its builder ended, 30 s on, and idled out 10 s after the last step that saw it.
    assert!((slept.get() - 35.0).abs() < 1e-9, "{}", slept.get());
}

// Catches the pool left with no one to start its builders once `staging` has been quiet for an hour.
#[test]
fn the_check_runner_does_not_idle_out_while_it_dispatches() {
    use l7r_lane::{tiers::set, tiers::By, tiers::RUN_DISPATCH};
    use l7r_lane_facts::knobs::HAND_IN_BASE;
    let w = real_world("check-runner-dispatches");
    let by = By {
        why: "511 T23",
        who: "test",
        utc: "2026-12-23T12:00:00Z",
    };
    set(&w.root, HAND_IN_BASE, "staged", by).unwrap();
    set(&w.root, RUN_DISPATCH, "runner", by).unwrap();
    let env = |k: &str| match k {
        "LANE_IDLE_S" => Some("10".to_owned()),
        "LANE_POLL_S" => Some("5".to_owned()),
        _ => None,
    };
    let slept = Cell::new(0.0);
    let said = work_on(&w, &env, &|gone| {
        slept.set(gone);
        if (gone - 20.0).abs() < 1e-9 {
            // the knob turned: no builder is its to start, so it idles out
            set(&w.root, RUN_DISPATCH, "session", by).unwrap();
        }
    });
    assert!(slept.get() >= 20.0, "{}", slept.get());
    assert!(said.stdout.contains("stopped (idle)"), "{}", said.stdout);
}

// Whether `pid` still runs: it has an entry in `/proc` and is no zombie.
fn runs(pid: u32) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|s| {
        s.rsplit(')')
            .next()
            .and_then(|r| r.split_whitespace().next())
            != Some("Z")
    })
}

// A test that ends before its own stop leaves no stand-in runner behind, since the world's drop ends it.
#[test]
fn a_world_dropped_with_its_runner_alive_leaves_none_behind() {
    let w = world("check-runner-left", true);
    assert_eq!(
        start(&w.common, &fake_launcher(&w.root), "setsid", WAIT_S).code,
        0
    );
    let pid = holder(&w.common).unwrap();
    assert!(runs(pid));
    drop(w);
    let ended = crate::locks::within(WAIT_S, || !runs(pid));
    assert!(ended, "pid {pid} outlived its test");
}

// Asserts BUILDER_STEP_WEIGHED.asked_at_promotion
// The list of a builder's steps is asked last at every promotion, whatever the knob names, and once.
#[test]
fn the_builders_steps_are_asked_after_the_knob_s_checks() {
    use super::{knobs, STEPS};
    let w = world("check-steps", true);
    let (_, checks) = knobs(&w.common).unwrap();
    assert!(checks.len() > 1, "{checks:?}");
    assert_eq!(checks.last().unwrap(), STEPS);
    let switches = l7r_text::layout::Layout::from_common(&w.common)
        .switch_home()
        .join("docs/settings/switches.json");
    std::fs::create_dir_all(switches.parent().unwrap()).unwrap();
    let set = r#"{"check-tier-checks": {"state": "builder-steps rust-test"}}"#;
    std::fs::write(&switches, set).unwrap();
    assert_eq!(knobs(&w.common).unwrap().1, [STEPS, "rust-test"]);
}
