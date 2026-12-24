// The lane's runner on scratch repositories: its lock and its pid, its starts and stops, its idle clock, the batch it takes up from
// a killed runner, its command line, and its start from a hand-in.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::json;

use super::{
    argv, built_from, held, holder, lock_path, on_hand_in, on_hand_in_check_tier, release,
    remaining, start, stop, stop_path, work, work_cli, Resume, Run,
};
use crate::built::built_line;
use crate::locks::STOP;
use crate::log::{self, BatchState};
use crate::probe::free;
use crate::runner::stand_in::{holding, on_clock, repo};

// A stand-in for `l7r-gate`. Called as `<exe> lane --work <common>`, it takes the lock as the runner does, writes its pid there and
// sleeps holding it; where the lock is held already it exits 0, as a runner that lost the race does.
fn fake_exe(dir: &Path) -> PathBuf {
    let exe = dir.join("fake-l7r-gate");
    l7r_gate_core::write_executable(
        &exe,
        "#!/bin/sh\nexec 9<>\"$3/l7r-lane/lane.lock\"\nflock -w 1 9 || exit 0\necho $$ > \"$3/l7r-lane/lane.lock\"\nexec sleep 30\n",
    );
    exe
}

fn common_of(dir: &Path) -> PathBuf {
    dir.join(".git")
}

fn no_env(_: &str) -> Option<String> {
    None
}

// Fast knobs: the runner asks only for `LANE_IDLE_S` and `LANE_POLL_S`, so every other name is answered as `LANE_POLL_S`.
#[expect(
    clippy::unnecessary_wraps,
    reason = "the runner's env seam is an Option"
)]
fn quick(k: &str) -> Option<String> {
    Some(if k == "LANE_IDLE_S" { "0.05" } else { "0.01" }.to_owned())
}

// A resume that fails. In a test where nothing is to be resumed, `work` ending `Ok` shows that this was never called.
fn refuse_resume(_: &log::Batch, _: &[String]) -> Result<(), String> {
    Err("no tree".to_owned())
}

// A [`Run::moved`] that never finds the tree's tool moved.
fn unmoved() -> Option<String> {
    None
}

// A batch step that runs no batch.
#[expect(clippy::unnecessary_wraps, reason = "the loop's step seam is a Result")]
fn idle_step() -> Result<bool, String> {
    Ok(false)
}

// Asserts LANE_STOPPED_BY_COMMAND.stopped_by_command.
#[test]
fn a_second_start_is_a_no_op_naming_the_first_s_pid_and_stop_now_ends_it() {
    let dir = repo("lane-start");
    let common = common_of(dir.path());
    let exe = fake_exe(dir.path());
    assert_eq!(holder(&common), None);
    let first = start(&common, &exe, "setsid", 5.0);
    assert_eq!(first.code, 0);
    let pid = holder(&common).unwrap();
    assert_eq!(
        first.stdout,
        format!("lane: the runner started (pid {pid})\n")
    );
    let second = start(&common, &exe, "setsid", 5.0);
    assert_eq!(second.code, 0);
    assert_eq!(
        second.stdout,
        format!("lane: the runner already runs (pid {pid})\n")
    );
    let stopped = stop(&common, true, 5.0);
    assert_eq!(stopped.code, 0);
    assert_eq!(
        stopped.stdout,
        format!("lane: the runner (pid {pid}) stopped at once (NOW=1)\n")
    );
    assert!(!held(&common));
    // The stopper writes the runner's `stop` line, and it names no batch, or the batch open at the kill would read as stopped and
    // never be resumed.
    let lines = log::read(&common).to_vec();
    let last = lines.last().unwrap();
    assert_eq!(last["event"], "stop");
    assert_eq!(last["pid"], pid);
    assert!(last.get("batch").is_none());
    assert_eq!(stop(&common, true, 1.0).stdout, "lane: no runner\n");
}

#[test]
fn a_start_that_cannot_spawn_or_whose_runner_takes_no_lock_is_an_error() {
    let dir = repo("lane-start-fails");
    let common = common_of(dir.path());
    let exe = fake_exe(dir.path());
    let gone = start(&common, &exe, "/no/such/setsid", 1.0);
    assert_eq!(gone.code, 1);
    assert!(gone.stderr.starts_with("lane: /no/such/setsid: "));
    let idle = dir.path().join("idle-exe");
    l7r_gate_core::write_executable(&idle, "#!/bin/sh\nexit 0\n");
    let none = start(&common, &idle, "setsid", 0.0);
    assert_eq!(none.code, 1);
    assert!(none.stderr.contains("holds no lock"));
}

// Asserts LANE_STOPPED_BY_COMMAND.stopped_by_command.
#[test]
fn a_stop_after_the_batch_asks_the_runner_and_waits_for_it() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-stop-soft");
    let common = common_of(dir.path());
    let runner = holding(&lock_path(&common));
    let pid = std::process::id();
    // The stand-in never reads the request, so the stop says that it is asked and leaves it.
    let asked = stop(&common, false, 0.0);
    assert_eq!(asked.code, 0);
    assert!(asked.stdout.contains(&format!("pid {pid}")));
    assert!(asked.stdout.contains("ends after the batch in flight"));
    assert_eq!(
        std::fs::read_to_string(stop_path(&common)).unwrap(),
        pid.to_string()
    );
    // A request that cannot be written is an error naming the file.
    std::fs::remove_file(stop_path(&common)).unwrap();
    std::fs::create_dir(stop_path(&common)).unwrap();
    let unwritten = stop(&common, false, 0.0);
    assert_eq!(unwritten.code, 1);
    assert!(unwritten.stderr.contains(STOP));
    std::fs::remove_dir(stop_path(&common)).unwrap();
    // One that reads the request ends, and the stop that waited says so.
    let ended = std::thread::scope(|s| {
        s.spawn(|| {
            let asked = || stop_path(&common).exists();
            assert!(crate::locks::within(30.0, asked));
            release(runner);
        });
        stop(&common, false, 30.0)
    });
    assert_eq!(
        ended.stdout,
        format!("lane: the runner (pid {pid}) stopped after its batch in flight\n")
    );
}

// A stand-in runner that takes the lock, writes its pid and then runs `body`.
fn runner_like(dir: &Path, name: &str, body: &str) -> PathBuf {
    let exe = dir.join(name);
    let head = "#!/bin/sh\nexec 9<>\"$3/l7r-lane/lane.lock\"\nflock -w 1 9 || exit 0\necho $$ > \"$3/l7r-lane/lane.lock\"\n";
    l7r_gate_core::write_executable(&exe, &format!("{head}{body}"));
    exe
}

// Asserts LANE_STOPPED_BY_COMMAND.stopped_by_command.
#[test]
fn a_runner_deaf_to_term_is_killed() {
    let dir = repo("lane-stop-hard");
    let common = common_of(dir.path());
    let deaf = runner_like(dir.path(), "deaf", "trap '' TERM\nexec sleep 30\n");
    assert_eq!(start(&common, &deaf, "setsid", 5.0).code, 0);
    let pid = holder(&common).unwrap();
    // A `stop` line that cannot be written is said on stderr, and the runner is ended all the same.
    std::fs::create_dir_all(log::path(&common)).unwrap();
    let killed = stop(&common, true, 0.02);
    assert!(killed.stderr.starts_with("lane: "));
    std::fs::remove_dir(log::path(&common)).unwrap();
    assert_eq!(
        killed.stdout,
        format!("lane: the runner (pid {pid}) stopped at once (NOW=1)\n")
    );
    assert!(!held(&common));
}

// A runner holds the lock before it writes its pid, and in that window the file still names the last runner, which is dead. The
// window is forced here: the test holds the lock while the file names a dead pid, then a live pid that holds no lock, then the
// test's own.
#[test]
fn a_pid_is_named_only_where_its_process_holds_the_lock_itself() {
    let dir = repo("lane-holder");
    let common = common_of(dir.path());
    let mut dead = std::process::Command::new("true").spawn().unwrap();
    dead.wait().unwrap();
    let mut lock = l7r_base::tool::flock_within(&lock_path(&common), 1.0)
        .unwrap()
        .unwrap();
    let name = |lock: &mut std::fs::File, pid: u32| {
        use std::io::{Seek as _, Write as _};
        lock.set_len(0).unwrap();
        lock.rewind().unwrap();
        lock.write_all(pid.to_string().as_bytes()).unwrap();
    };
    name(&mut lock, dead.id());
    assert_eq!(holder(&common), None);
    // A stop in the window signals nothing and says that the lock is held.
    let stopped = super::stop_within(&common, true, 0.0, 0.0);
    assert_eq!(stopped.code, 0);
    assert!(stopped.stdout.contains("names no live holder"));
    assert!(log::read(&common).to_vec().is_empty());
    let mut live = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .unwrap();
    name(&mut lock, live.id());
    assert_eq!(holder(&common), None);
    live.kill().unwrap();
    live.wait().unwrap();
    name(&mut lock, std::process::id());
    assert_eq!(holder(&common), Some(std::process::id()));
    release(lock);
    assert_eq!(holder(&common), None);
}

#[test]
fn the_runner_s_argv_is_its_own_verb_and_the_common_directory() {
    let words = argv(Path::new("/b/l7r-gate"), Path::new("/c/.git"));
    assert_eq!(words, ["/b/l7r-gate", "lane", "--work", "/c/.git"]);
    assert_eq!(
        lock_path(Path::new("/c")),
        Path::new("/c/l7r-lane/lane.lock")
    );
}

// A loop's world: a clock that each sleep moves, and the hand-ins there at each tick.
struct Fake {
    clock: Cell<f64>,
    ticks: RefCell<Vec<BTreeSet<String>>>,
}

impl Fake {
    fn new(ticks: &[&[&str]]) -> Self {
        Self {
            clock: Cell::new(1000.0),
            ticks: RefCell::new(
                ticks
                    .iter()
                    .map(|t| t.iter().map(|s| (*s).to_owned()).collect())
                    .collect(),
            ),
        }
    }

    fn hand_ins(&self) -> BTreeSet<String> {
        let mut t = self.ticks.borrow_mut();
        if t.len() > 1 {
            t.remove(0)
        } else {
            t.first().cloned().unwrap_or_default()
        }
    }
}

#[test]
fn the_runner_stops_idle_once_no_hand_in_arrives_for_the_knob_s_seconds() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-idle");
    let f = Fake::new(&[&["a"], &["a"], &["a", "b"], &["a", "b"]]);
    let (now, sleep) = (|| f.clock.get(), |s: f64| f.clock.set(f.clock.get() + s));
    let hand_ins = || f.hand_ins();
    // No batch is open, so nothing is resumed: `refuse_resume`, if called, would end the loop with its error.
    let mut resume = refuse_resume;
    let steps = Cell::new(0);
    let mut step = || {
        steps.set(steps.get() + 1);
        Ok(false)
    };
    let mut run = Run {
        common: dir.path(),
        pid: 7,
        idle_s: 30.0,
        poll_s: 10.0,
        now: &now,
        sleep: &sleep,
        hand_ins: &hand_ins,
        resume: &mut resume,
        step: &mut step,
        built: "",
        moved: &unmoved,
    };
    assert_eq!(work(&mut run).unwrap(), "idle");
    // `b` arrived at the third tick (t = 1020), so the idle clock ran from there: the stop is at 1050, not 1030.
    assert!((f.clock.get() - 1050.0).abs() < 1e-9);
    assert_eq!(steps.get(), 6);
    let lines = log::read(dir.path()).to_vec();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["event"], "start");
    assert_eq!(lines[0]["why"], "make lane-start");
    assert_eq!(lines[1]["event"], "stop");
    assert_eq!(lines[1]["why"], "idle");
    assert_eq!(lines[1]["pid"], 7);
}

#[test]
fn a_batch_run_resets_the_idle_clock_and_a_failing_step_ends_the_runner_with_its_line() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-step");
    let f = Fake::new(&[&[]]);
    let (now, sleep) = (|| f.clock.get(), |s: f64| f.clock.set(f.clock.get() + s));
    let hand_ins = || f.hand_ins();
    let mut resume = refuse_resume;
    let n = Cell::new(0);
    let mut step = || {
        n.set(n.get() + 1);
        match n.get() {
            1 => Ok(true),
            2 => Ok(false),
            _ => Err("the batch's carry raised".to_owned()),
        }
    };
    let mut run = Run {
        common: dir.path(),
        pid: 8,
        idle_s: 100.0,
        poll_s: 10.0,
        now: &now,
        sleep: &sleep,
        hand_ins: &hand_ins,
        resume: &mut resume,
        step: &mut step,
        built: "",
        moved: &unmoved,
    };
    assert_eq!(work(&mut run).unwrap_err(), "the batch's carry raised");
    let last = log::read(dir.path()).to_vec().pop().unwrap();
    assert_eq!(last["why"], "error: the batch's carry raised");
}

// Asserts LANE_STOPPED_BY_COMMAND.stopped_by_command.
#[test]
fn a_stop_request_ends_its_own_runner_and_one_left_for_another_is_dropped() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-request");
    let common = dir.path();
    std::fs::create_dir_all(common.join(log::DIR)).unwrap();
    // A request that an earlier runner never read must not end this one at its start.
    std::fs::write(stop_path(common), "1").unwrap();
    let f = Fake::new(&[&[]]);
    let now = || f.clock.get();
    let sleep = |s: f64| {
        f.clock.set(f.clock.get() + s);
        std::fs::write(stop_path(common), "9").unwrap();
    };
    let hand_ins = || f.hand_ins();
    let mut resume = refuse_resume;
    let mut step = idle_step;
    let mut run = Run {
        common,
        pid: 9,
        idle_s: 1000.0,
        poll_s: 10.0,
        now: &now,
        sleep: &sleep,
        hand_ins: &hand_ins,
        resume: &mut resume,
        step: &mut step,
        built: "",
        moved: &unmoved,
    };
    assert_eq!(work(&mut run).unwrap(), "make lane-stop");
    assert!((f.clock.get() - 1010.0).abs() < 1e-9);
    assert!(!stop_path(common).exists());
}

#[test]
fn a_killed_runner_s_open_batch_is_resumed_from_the_log_and_a_closed_one_is_not() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-recover");
    let common = dir.path();
    let put = |event: &str, fields: serde_json::Value| {
        log::append(common, "2026-11-28T03:00:00Z", event, &fields).unwrap();
    };
    put(
        "batch",
        json!({"batch": "lane-1", "changes": ["aaaaaaa1", "bbbbbbb2"]}),
    );
    put(
        "landed",
        json!({"batch": "lane-1", "landed": ["aaaaaaa1", "bbbbbbb2"], "ejected": [], "runs": 1, "minutes": 3}),
    );
    put(
        "batch",
        json!({"batch": "lane-2", "changes": ["ccccccc3", "ddddddd4", "eeeeeee5"]}),
    );
    put(
        "carry",
        json!({"batch": "lane-2", "code": 0, "conflict": []}),
    );
    put(
        "eject",
        json!({"batch": "lane-2", "change": "ddddddd4", "repair": "r1", "why": "conflict"}),
    );
    // The runner was killed here: no `landed` line, and no `stop` that names the batch.
    let batch = log::batches(&log::read(common).to_vec()).pop().unwrap();
    assert_eq!(batch.state, BatchState::Gating(1));
    let on_main: BTreeSet<String> = ["ccccccc3".to_owned()].into();
    assert_eq!(remaining(&batch, &on_main), ["eeeeeee5"]);
    let f = Fake::new(&[&[]]);
    let mut resumed = Vec::new();
    let mut resume = |b: &log::Batch, r: &[String]| {
        resumed.push((b.id.clone(), r.to_vec()));
        Ok(())
    };
    assert_eq!(work_on(common, 11, &f, &mut resume).unwrap(), "idle");
    // One poll's sleep after the resume and then idle: the resume does not count as a hand-in.
    assert!((f.clock.get() - 1001.0).abs() < 1e-9);
    // The loop hands the resume what the batch's own lines leave; what `origin/main` holds is asked by the production resume.
    assert_eq!(
        resumed,
        [(
            "lane-2".to_owned(),
            vec!["ccccccc3".to_owned(), "eeeeeee5".to_owned()]
        )]
    );
    let start_line = log::read(common)
        .to_vec()
        .into_iter()
        .rev()
        .find(|l| l["event"] == "start")
        .unwrap();
    assert_eq!(start_line["why"], "resume lane-2");
    assert!(start_line.get("batch").is_none());
    // The resumed batch is still open, since this resume runs nothing. A batch closed by a `stop` that names it is never resumed:
    // `refuse_resume`, if called, would end this run with its error.
    put(
        "stop",
        json!({"batch": "lane-2", "pid": 11, "why": "arbiter owed"}),
    );
    assert_eq!(work_on(common, 12, &f, &mut refuse_resume).unwrap(), "idle");
    assert_eq!(log::read(common).to_vec().pop().unwrap()["pid"], 12);
}

// The detached runner sleeps its poll between steps, and the request it reads after one ends it. The clock is the test's, which leaves
// the request at the third sleep.
#[test]
fn the_detached_runner_sleeps_between_polls_until_its_stop_request() {
    let dir = repo("lane-work-sleeps");
    let common = common_of(dir.path());
    let env = |k: &str| Some(if k == "LANE_IDLE_S" { "60" } else { "5" }.to_owned());
    let slept = Cell::new(0.0);
    let at = |gone: f64| {
        slept.set(gone);
        if gone >= 15.0 {
            std::fs::write(stop_path(&common), std::process::id().to_string()).unwrap();
        }
    };
    let asked = on_clock(&at, |clock| {
        super::work_cli_with(&common, &env, super::exec_live, clock)
    });
    assert_eq!(asked.stdout, "lane: the runner stopped (make lane-stop)\n");
    assert!((slept.get() - 15.0).abs() < 1e-9);
    assert!(!held(&common));
}

// The loop on `f`'s clock and hand-ins with the given resume, a step that runs no batch, and an idle and a poll of one second. The
// tests share its closures, so that each closure is reached by at least one test that sleeps.
fn work_on(common: &Path, pid: u32, f: &Fake, resume: &mut Resume<'_>) -> Result<String, String> {
    let (now, sleep) = (|| f.clock.get(), |s: f64| f.clock.set(f.clock.get() + s));
    let hand_ins = || f.hand_ins();
    let mut step = idle_step;
    work(&mut Run {
        common,
        pid,
        idle_s: 1.0,
        poll_s: 1.0,
        now: &now,
        sleep: &sleep,
        hand_ins: &hand_ins,
        resume,
        step: &mut step,
        built: "",
        moved: &unmoved,
    })
}

#[test]
fn a_resume_that_fails_ends_the_runner_with_its_line() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-resume-fails");
    let common = dir.path();
    log::append(
        common,
        "t",
        "batch",
        &json!({"batch": "lane-3", "changes": ["fffffff6"]}),
    )
    .unwrap();
    let f = Fake::new(&[&[]]);
    assert_eq!(
        work_on(common, 13, &f, &mut refuse_resume).unwrap_err(),
        "no tree"
    );
    // It ended before the loop's first tick: the clock never moved.
    assert!((f.clock.get() - 1000.0).abs() < 1e-9);
    assert_eq!(
        log::read(common).to_vec().pop().unwrap()["why"],
        "error: no tree"
    );
}

#[test]
fn the_work_command_holds_the_lock_reads_its_knobs_and_a_second_runner_leaves_quietly() {
    let dir = repo("lane-work");
    let common = common_of(dir.path());
    let env = quick;
    let done = work_cli(&common, &env);
    assert_eq!(done.code, 0);
    assert_eq!(done.stdout, "lane: the runner stopped (idle)\n");
    assert!(!held(&common));
    let lines = log::read(&common).to_vec();
    assert_eq!(lines[0]["pid"], std::process::id());
    // The lock is held by another: a runner that lost the race ends at once and writes nothing.
    let lock = l7r_base::tool::flock_within(&lock_path(&common), 1.0)
        .unwrap()
        .unwrap();
    let quiet = on_clock(&|_| {}, |clock| {
        super::work_cli_with(&common, &no_env, super::exec_live, clock)
    });
    assert_eq!((quiet.code, quiet.stdout.as_str()), (0, ""));
    assert_eq!(log::read(&common).to_vec().len(), lines.len());
    drop(lock);
    // A knob that is no number is refused before anything is held.
    let bad = |k: &str| (k == "LANE_IDLE_S").then(|| "an hour".to_owned());
    let refused = work_cli(&common, &bad);
    assert_eq!(refused.code, 2);
    assert!(refused.stderr.contains("LANE_IDLE_S"));
    // No git directory, a lock that cannot be opened and a log that cannot be written are each an error exit.
    let out_of_repo = l7r_gate_core::ci::fixtures::scratch("lane-work-norepo");
    let missing = out_of_repo.path().join("missing").join(".git");
    let gone = work_cli(&missing, &env);
    assert_eq!(gone.code, 1);
    assert!(gone.stderr.contains("is no git directory"));
    assert!(!missing.exists());
    let odd = out_of_repo.path().join("odd");
    std::fs::create_dir_all(lock_path(&odd)).unwrap();
    assert_eq!(work_cli(&odd, &env).code, 1);
    let unlogged = out_of_repo.path().join("unlogged");
    std::fs::create_dir_all(log::path(&unlogged)).unwrap();
    let failed = work_cli(&unlogged, &env);
    assert_eq!(failed.code, 1);
    assert!(failed.stderr.starts_with("lane: the runner failed: lane: "));
}

#[test]
fn a_staged_hand_in_starts_the_correctness_tier_s_runner_and_nothing_else_does() {
    // Only a verb that succeeded at the `staged` base asks for the tier's start.
    let dir = repo("lane-hand-in-check");
    let exe = fake_exe(dir.path());
    let hand_in = ["--hand-in".to_owned(), "T01".to_owned()];
    let done = || l7r_gate_core::Reply {
        stdout: "handed in\n".to_owned(),
        stderr: String::new(),
        code: 0,
    };
    let ask = |land: &[String], d, staged| on_hand_in_check_tier(land, d, staged, dir.path(), &exe);
    assert_eq!(ask(&hand_in, done(), false), done());
    assert_eq!(ask(&["T01".to_owned()], done(), true), done());
    let refused = || l7r_gate_core::Reply { code: 2, ..done() };
    assert_eq!(ask(&hand_in, refused(), true), refused());
    // This world has no tiers' branches, so the start says so and starts nothing.
    let said = ask(&hand_in, done(), true);
    assert_eq!(said.code, 0, "{said:?}");
    let none = said
        .stdout
        .starts_with("handed in\nlane: the correctness tier has no staging and develop branches");
    assert!(none, "{said:?}");
    assert!(crate::check_lock::holder(&common_of(dir.path())).is_none());
    // A filing onto `staging` starts the tier as a hand-in does, or its commit would wait there unpromoted.
    let filed = ask(&["--file-staged".to_owned()], done(), true);
    let tier = "handed in\nlane: the correctness tier has no staging";
    assert!(filed.stdout.starts_with(tier), "{filed:?}");
    // So does the page-session queue's filing of the pages tree.
    let pages = ask(&["--file-pages".to_owned()], done(), true);
    assert!(pages.stdout.starts_with(tier), "{pages:?}");
    // And so does `make tick`'s filing.
    let ticked = ask(&["--tick".to_owned()], done(), true);
    assert!(ticked.stdout.starts_with(tier), "{ticked:?}");
    let nowhere = l7r_gate_core::ci::fixtures::scratch("lane-hand-in-check-norepo");
    let lost = on_hand_in_check_tier(&hand_in, done(), true, nowhere.path(), &exe);
    assert_eq!(lost, done());
}

#[test]
fn a_hand_in_starts_the_runner_only_from_phase_two_s_base_and_only_when_it_succeeded() {
    let dir = repo("lane-hand-in");
    let common = common_of(dir.path());
    let exe = fake_exe(dir.path());
    let hand_in = ["--hand-in".to_owned(), "T01".to_owned()];
    let ok = || l7r_gate_core::Reply {
        stdout: "handed in to the lane (make lane for its place)\n".to_owned(),
        stderr: String::new(),
        code: 0,
    };
    // Any other `land` verb, such as a landing or a carry, starts nothing, whatever the base.
    let landing = ["T01".to_owned()];
    assert_eq!(on_hand_in(&landing, ok(), true, dir.path(), &exe), ok());
    // At the `clone` base the coordinator lands by hand, so no runner is started.
    let phase =
        |knob| l7r_lane::lane_wake::serves_hand_ins(&l7r_base::builder_pool::hand_in_base(knob));
    assert_eq!(
        on_hand_in(&hand_in, ok(), phase(Some("clone")), dir.path(), &exe),
        ok()
    );
    assert!(!held(&common));
    let refused = || l7r_gate_core::Reply { code: 2, ..ok() };
    assert_eq!(
        on_hand_in(&hand_in, refused(), true, dir.path(), &exe),
        refused()
    );
    assert!(!held(&common));
    // With the knob unset the lane serves hand-ins, so the hand-in starts the runner.
    let started = on_hand_in(&hand_in, ok(), phase(None), dir.path(), &exe);
    assert_eq!(started.code, 0);
    let pid = holder(&common).unwrap();
    assert!(started
        .stdout
        .ends_with(&format!("lane: the runner started (pid {pid})\n")));
    // `staged` starts the runner as `origin` does.
    let again = on_hand_in(&hand_in, ok(), phase(Some("staged")), dir.path(), &exe);
    assert!(again
        .stdout
        .ends_with(&format!("lane: the runner already runs (pid {pid})\n")));
    // A fix-up handed in whose merge into `staging` its builder still owes (exit 4) belongs to its batch already.
    let code = l7r_gate_task_tree::builder_tree::stopped_merge::OWED;
    let owed = l7r_gate_core::Reply { code, ..ok() };
    let owed = on_hand_in(&hand_in, owed, true, dir.path(), &exe);
    assert_eq!(owed.code, 4);
    assert!(owed.stdout.contains("lane: the runner already runs"));
    assert_eq!(stop(&common, true, 5.0).code, 0);
    // Outside a repository the hand-in's reply stands, with the lane's error after it.
    let nowhere = l7r_gate_core::ci::fixtures::scratch("lane-hand-in-norepo");
    let lost = on_hand_in(&hand_in, ok(), true, nowhere.path(), &exe);
    assert_eq!(lost.code, 0);
    assert!(lost.stderr.contains("is in no git repository"));
}

#[test]
fn the_work_command_sees_a_real_hand_in_and_resumes_an_open_batch_of_the_log() {
    use l7r_gate_core::ci::fixtures::{commit, git};
    let dir = repo("lane-work-real");
    let root = dir.path();
    let common = common_of(root);
    git(root, &["checkout", "-q", "-b", "side"]);
    commit(root, "w.txt", "w");
    let sha = git(root, &["rev-parse", "HEAD"]);
    git(root, &["checkout", "-q", "main"]);
    git(root, &["update-ref", "refs/l7r/done/461-T01", &sha]);
    let done = json!({"utc": "2026-11-28T01:00:00Z", "event": "done", "detail": "461 T01", "commit": sha, "handed_in": true});
    std::fs::write(common.join(l7r_base::names::POOL_LOG), format!("{done}\n")).unwrap();
    log::append(
        &common,
        "t",
        "batch",
        &json!({"batch": "lane-1", "changes": [sha]}),
    )
    .unwrap();
    let env = quick;
    // The resume runs the batch: with no lane's tree in the pool it fails, the runner stops on it and the batch stays open.
    let worked = work_cli(&common, &env);
    assert_eq!(worked.code, 1);
    assert!(worked.stderr.contains("no lane's tree is in the pool"));
    let lines = log::read(&common).to_vec();
    let start_line = lines.iter().find(|l| l["event"] == "start").unwrap();
    assert_eq!(start_line["why"], "resume lane-1");
    let why = lines.last().unwrap()["why"].as_str().unwrap();
    assert!(why.starts_with("error: lane: batch lane-1: builder-tree lane: "));
    assert!(log::batches(&lines).pop().unwrap().open());
}

// At the `staged` base the supervisor is given the coordinator's launcher, whatever the lane's tree holds, and the caller's binary
// where that tree has none: never the lane's, which stands still while validation is off.
#[test]
fn at_the_staged_base_the_supervisor_s_launcher_is_the_coordinator_s_never_the_lane_tree_s() {
    let dir = repo("lane-exe-staged");
    let common = common_of(dir.path());
    let land = dir.path().join("repo-land");
    let held_by_lane = l7r_base::builder_pool::Tree {
        tree: land.clone(),
        feature: String::new(),
        tasks: vec![l7r_base::builder_pool::LANE.to_owned()],
        since: String::new(),
    };
    l7r_base::builder_pool::write(&common, &[held_by_lane]).unwrap();
    let put = |tree: &Path| l7r_gate_core::ci::fixtures::put(tree, "scripts/gates/l7r-gate.sh", "");
    put(&land);
    let home = common.parent().unwrap();
    let by = l7r_lane::tiers::By {
        why: "t",
        who: "t",
        utc: "2026-12-24T00:00:00Z",
    };
    l7r_lane::tiers::set(home, l7r_lane_facts::knobs::HAND_IN_BASE, "staged", by).unwrap();
    let mine = Path::new("/pool/tree/l7r-gate");
    assert_eq!(super::runner_exe(&common, mine), mine);
    put(home);
    let exe = super::runner_exe(&common, mine);
    assert_eq!(exe, home.join("scripts/gates/l7r-gate.sh"));
    let words = super::supervise::argv(mine, crate::supervised::Which::Check, &exe, &common);
    assert_eq!(Path::new(&words[4]), exe);
}

#[test]
fn the_runner_runs_the_lane_tree_s_own_wrapper_and_inherits_none_of_the_hand_in_s_call() {
    let dir = repo("lane-exe");
    let common = common_of(dir.path());
    let mine = Path::new("/pool/tree/l7r-gate");
    // No lane's tree in the pool: the caller's binary.
    assert_eq!(super::runner_exe(&common, mine), mine);
    let land = dir.path().join("repo-land");
    let held_by_lane = l7r_base::builder_pool::Tree {
        tree: land.clone(),
        feature: String::new(),
        tasks: vec![l7r_base::builder_pool::LANE.to_owned()],
        since: String::new(),
    };
    l7r_base::builder_pool::write(&common, &[held_by_lane]).unwrap();
    // A lane's tree without the script: still the caller's.
    assert_eq!(super::runner_exe(&common, mine), mine);
    let script = land.join("scripts/gates/l7r-gate.sh");
    std::fs::create_dir_all(script.parent().unwrap()).unwrap();
    l7r_gate_core::write_executable(&script, "#!/bin/sh\n");
    assert_eq!(super::runner_exe(&common, mine), script);
    let words = argv(&script, &common);
    let c = super::spawn_command("setsid", &words);
    assert_eq!(c.get_current_dir(), Some(common.as_path()));
    let removed: Vec<String> = c
        .get_envs()
        .filter(|(_, v)| v.is_none())
        .map(|(k, _)| k.to_string_lossy().into_owned())
        .collect();
    for k in ["MSG", "GUARD", "T", "F", "L7R_GATE_TREE", "MAKEFLAGS"] {
        assert!(removed.iter().any(|r| r == k), "{k}");
    }
    // Its own replacement takes the same off, but for the lock and the tools' build, which it hands down.
    let again = super::exec_command(&["l7r-gate.sh".to_owned()], 9);
    for k in crate::ask::STRIPPED {
        let set = again.get_envs().find(|(n, _)| *n == k).map(|(_, v)| v);
        assert_eq!(set.map(|v| v.is_none()), Some(k != super::LOCK_FD), "{k}");
    }
    // Nor does it keep the caller's builder settings, at the start or where the runner replaces itself.
    let replaced = super::exec_command(&["l7r-gate.sh".to_owned(), "lane".to_owned()], 9);
    let settings = ["L7R_BUILD_TOKENS"];
    for k in settings {
        let dropped = |c: &std::process::Command| c.get_envs().any(|(n, v)| n == k && v.is_none());
        assert!(dropped(&c) && dropped(&replaced), "{k}");
    }
    // The spawn asks the launcher for the tools' build.
    let tools = c.get_envs().find(|(k, _)| *k == super::TOOLS);
    assert_eq!(tools.and_then(|(_, v)| v), Some(std::ffi::OsStr::new("1")));
}

// A word of the caller's `make` that no list names is off the runner's start and its own replacement. This test runs itself again
// under one, `PROCEDURE`, as a filing that starts a runner does; the child, which holds it, asserts.
#[test]
fn a_word_of_the_caller_s_make_reaches_no_runner() {
    if std::env::var_os("PROCEDURE").is_none() {
        let name = "runner::tests::a_word_of_the_caller_s_make_reaches_no_runner";
        let (passed, said) = l7r_base::testkit::passes_in_time(name, "PROCEDURE", 60);
        assert!(passed && said.contains("1 passed"), "{said}");
        return;
    }
    let words = ["l7r-gate.sh".to_owned(), "/".to_owned()];
    for c in [
        super::spawn_command("setsid", &words),
        super::spawn_unbuilt("setsid", &words, true),
        super::exec_command(&words, 9),
    ] {
        let off = c.get_envs().any(|(k, v)| k == "PROCEDURE" && v.is_none());
        assert!(off, "{c:?}");
    }
}

// A child that another thread forks holds a copy of every descriptor until its own `exec`, and this test binary spawns `git`,
// `make` and `sh` all the while. Such a copy must not keep the lock past its owner: a probe that found no runner, and a runner that
// ended, each let the lock go themselves. Closing the file alone would leave the lock held by such a copy.
#[test]
fn a_probe_and_an_ended_runner_leave_no_lock_behind_a_copy_of_their_descriptor() {
    let dir = repo("lane-lock-copies");
    let common = common_of(dir.path());
    std::fs::create_dir_all(lock_path(&common).parent().unwrap()).unwrap();
    std::fs::write(lock_path(&common), "").unwrap();
    let probe = std::fs::File::open(lock_path(&common)).unwrap();
    let copy = probe.try_clone().unwrap();
    assert!(free(&probe));
    drop(probe);
    assert!(!held(&common));
    drop(copy);
    let lock = l7r_base::tool::flock_within(&lock_path(&common), 1.0)
        .unwrap()
        .unwrap();
    let copy = lock.try_clone().unwrap();
    assert!(held(&common));
    release(lock);
    assert!(!held(&common));
    drop(copy);
}

// The loop asks after the resume and after each step whether either found the tree's tool moved, and ends with that why as its
// `stop` line. Its `start` line carries the commit it was built from.
#[test]
fn a_runner_whose_tree_s_tool_moved_ends_with_that_stop_line_after_a_step_or_a_resume() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-moved");
    let common = dir.path();
    let f = Fake::new(&[&[]]);
    let (now, sleep) = (|| f.clock.get(), |s: f64| f.clock.set(f.clock.get() + s));
    let hand_ins = || f.hand_ins();
    let found = Cell::new(false);
    let moved = || found.get().then(|| "the tool moved".to_owned());
    let mut resume = |_: &log::Batch, _: &[String]| {
        found.set(true);
        Ok(())
    };
    let steps = Cell::new(0);
    let mut step = || {
        steps.set(steps.get() + 1);
        found.set(steps.get() == 2);
        Ok(false)
    };
    let mut run = Run {
        common,
        pid: 21,
        idle_s: 100.0,
        poll_s: 10.0,
        now: &now,
        sleep: &sleep,
        hand_ins: &hand_ins,
        resume: &mut resume,
        step: &mut step,
        built: "abc123",
        moved: &moved,
    };
    // No batch is open: nothing is resumed, the first step finds nothing and the second finds the tool moved.
    assert_eq!(work(&mut run).unwrap(), "the tool moved");
    assert_eq!(steps.get(), 2);
    let lines = log::read(common).to_vec();
    assert_eq!(lines[0]["built"], "abc123");
    assert_eq!(
        lines[1],
        json!({"utc": lines[1]["utc"], "event": "stop", "pid": 21, "why": "the tool moved"})
    );
    // An open batch whose resume finds it: the loop ends before any step, the batch left open for the next runner.
    log::append(
        common,
        "t",
        "batch",
        &json!({"batch": "lane-1", "changes": ["a"]}),
    )
    .unwrap();
    found.set(false);
    assert_eq!(work(&mut run).unwrap(), "the tool moved");
    assert_eq!(steps.get(), 2);
    let lines = log::read(common).to_vec();
    assert_eq!(lines.last().unwrap()["why"], "the tool moved");
    assert!(log::batches(&lines).pop().unwrap().open());
    // A stop request naming this runner, left while the resume built: the loop ends on the stop and not on the move, and takes the
    // request, which a runner started in its place would have dropped.
    std::fs::write(stop_path(common), "21").unwrap();
    found.set(false);
    assert_eq!(work(&mut run).unwrap(), "make lane-stop");
    assert!(!stop_path(common).exists());
    assert_eq!(
        log::read(common).to_vec().pop().unwrap()["why"],
        "make lane-stop"
    );
}

#[test]
fn make_lane_s_line_names_the_running_runner_s_build_beside_origin_main_s_where_they_differ() {
    let dir = repo("lane-built-line");
    let common = common_of(dir.path());
    let started = |pid: u32, built: Option<&str>| {
        let mut l = json!({"event": "start", "pid": pid, "why": "make lane-start"});
        if let Some(b) = built {
            l["built"] = json!(b);
        }
        l
    };
    let me = std::process::id();
    let lane = [
        started(me, Some("aaaaaaaaaaaa1111")),
        started(1, Some("cccccccccccc3333")),
    ];
    // No runner: nothing is said.
    assert_eq!(
        built_line(&common, &lane, "origin/main", Some("bbbbbbbbbbbb2222")),
        ""
    );
    std::fs::create_dir_all(lock_path(&common).parent().unwrap()).unwrap();
    let lock = l7r_base::tool::flock_within(&lock_path(&common), 1.0)
        .unwrap()
        .unwrap();
    std::fs::write(lock_path(&common), me.to_string()).unwrap();
    assert_eq!(
        built_line(&common, &lane, "origin/main", Some("bbbbbbbbbbbb2222")),
        format!("lane: the runner (pid {me}) is the build of aaaaaaaaaa; origin/main is at bbbbbbbbbb - where the tool it serves moved with it, the runner starts again on that build before its next batch\n")
    );
    // The ref the tools follow is `develop` under the staged tiers and `origin/main` otherwise.
    assert_eq!(
        crate::built::tools_ref(&common),
        ("origin/main", "origin/main")
    );
    let clone = common.parent().unwrap();
    std::fs::create_dir_all(clone.join("docs/settings")).unwrap();
    std::fs::write(
        clone.join("docs/settings/switches.json"),
        r#"{"hand-in-base": {"state": "staged", "why": "t", "who": "t", "utc": "t"}}"#,
    )
    .unwrap();
    assert_eq!(
        crate::built::tools_ref(&common),
        ("develop", "refs/heads/develop")
    );
    // The line then names `develop`.
    assert!(
        built_line(&common, &lane, "develop", Some("bbbbbbbbbbbb2222"))
            .contains("; develop is at bbbbbbbbbb - ")
    );
    // Nothing is said where `origin/main` is at the runner's build (or at a short name of it), where it is unknown, or where the
    // start line names no build.
    assert_eq!(
        built_line(&common, &lane, "origin/main", Some("aaaaaaaaaaaa1111")),
        ""
    );
    assert_eq!(
        built_line(&common, &lane, "origin/main", Some("aaaaaaaaaaaa")),
        ""
    );
    assert_eq!(built_line(&common, &lane, "origin/main", None), "");
    let bare = [started(me, None)];
    assert_eq!(
        built_line(&common, &bare, "origin/main", Some("bbbbbbbbbbbb2222")),
        ""
    );
    release(lock);
}

#[test]
fn a_build_s_id_names_its_commit_or_none() {
    assert_eq!(built_from(r#"{"commit": "abc", "dirty": {}}"#), "abc");
    assert_eq!(built_from(r#"{"dirty": {}}"#), "");
    assert_eq!(built_from(""), "");
}

// A stop asked after the runner's last look for a request, just before it replaces itself, names the pid that the new image keeps.
// The new image's loop must keep that request at its start, not drop it as another runner's, and end on it before any step.
#[test]
fn a_stop_request_naming_the_runner_at_its_start_is_kept_and_ends_it_before_any_step() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-request-at-start");
    let common = dir.path();
    std::fs::create_dir_all(common.join(log::DIR)).unwrap();
    std::fs::write(stop_path(common), "31").unwrap();
    let f = Fake::new(&[&[]]);
    assert_eq!(
        work_on(common, 31, &f, &mut refuse_resume).unwrap(),
        "make lane-stop"
    );
    // No poll was slept: the request was read at the loop's first turn.
    assert!((f.clock.get() - 1000.0).abs() < 1e-9);
    assert!(!stop_path(common).exists());
}

// The start runs `builder-tree lane` from the coordinator's tree, never from the main checkout that holds the git common directory.
#[test]
fn the_start_brings_the_lane_s_tree_from_the_coordinator_s_tree() {
    let dir = l7r_gate_core::ci::fixtures::scratch("runner-layout");
    let common = common_of(dir.path());
    std::fs::create_dir_all(&common).unwrap();
    let coordinator = l7r_gate_core::ci::layout_world::coordinator_of(dir.path());
    assert_eq!(super::home(&common), coordinator);
    assert_ne!(super::home(&common), dir.path());
}

// A runner pid of 0, 1 or past `i32` sends nothing: kill(2) would read them as this process's own group, every process, or a wrong
// target. The target is only computed here and nothing is sent.
#[test]
fn a_group_kill_never_targets_init_or_every_process() {
    for pid in [0_u32, 1, u32::MAX] {
        let sent = l7r_base::signal::arg(super::group_target(pid));
        assert_eq!(sent, None, "{pid}");
    }
    assert_eq!(
        l7r_base::signal::arg(super::group_target(4242)),
        Some(-4242)
    );
}

mod critical;
