// The runner's supervisor: how it judges a child's exit, its `restart` line, its cap and the one wake past it, and a killed runner
// started again with no session and no hand-in to do it.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::{
    argv, check_work, end, holder, judge, lane_work, limits, recent, supervise, supervise_by,
    supervise_cli, Limits, Sup, Verdict, BY_DESIGN,
};
use crate::log;
use crate::runner::stand_in::{on_clock, repo};
use crate::supervised::{held, lock_path, Which, GAVE_UP, RESTART};

fn line(event: &str, fields: &Value) -> Value {
    let mut v = fields.clone();
    v["event"] = json!(event);
    v["utc"] = json!("2026-12-13T10:00:00Z");
    v
}

fn put(common: &Path, event: &str, fields: &Value) {
    std::fs::create_dir_all(common.join(log::DIR)).unwrap();
    log::append(
        common,
        &l7r_gate_core::record::repo::utc_now(),
        event,
        fields,
    )
    .unwrap();
}

fn events(common: &Path, event: &str) -> Vec<Value> {
    log::read(common)
        .to_vec()
        .into_iter()
        .filter(|l| l["event"] == event)
        .collect()
}

// Asserts DEAD_RUNNER_RESTARTS_ITSELF.designed_end_stands.
#[test]
fn a_stop_by_design_a_hold_or_another_runner_ends_the_supervisor() {
    let work = || Some("batch lane-1 open".to_owned());
    for why in BY_DESIGN {
        let own = [
            line("start", &json!({"pid": 7})),
            line("stop", &json!({"pid": 7, "why": why})),
        ];
        assert_eq!(
            judge(&own, false, None, work()),
            Verdict::End(format!("it stopped by design ({why})"))
        );
    }
    let killed = [line("start", &json!({"pid": 7}))];
    assert_eq!(
        judge(&killed, true, None, work()),
        Verdict::End("a hold stands (make lane-hold)".to_owned())
    );
    assert_eq!(
        judge(&killed, false, Some(9), work()),
        Verdict::End("another runner holds its lock (pid 9)".to_owned())
    );
}

// Asserts DEAD_RUNNER_RESTARTS_ITSELF.restarted_with_work_waiting.
#[test]
fn a_death_with_work_waiting_is_restarted_and_with_none_ends_it() {
    // Killed: its start is the last line of its own, since a batch's `stop` after it is not the runner's.
    let killed = [
        line("start", &json!({"pid": 7})),
        line("stop", &json!({"batch": "lane-1", "why": "arbiter"})),
    ];
    assert_eq!(
        judge(&killed, false, None, Some("batch lane-1 open".to_owned())),
        Verdict::Restart(
            "it was killed (no stop line), with work waiting (batch lane-1 open)".to_owned()
        )
    );
    assert_eq!(
        judge(&killed, false, None, None),
        Verdict::End("it was killed (no stop line), with no work waiting".to_owned())
    );
    // A stop on an error is no stop by design.
    let errored = [
        line("start", &json!({"pid": 7})),
        line("stop", &json!({"pid": 7, "why": "error: carry refused"})),
    ];
    assert_eq!(
        judge(&errored, false, None, Some("w".to_owned())),
        Verdict::Restart("it stopped on error: carry refused, with work waiting (w)".to_owned())
    );
    // No line at all: the runner was never seen to start.
    assert!(matches!(
        judge(&[], false, None, Some("w".to_owned())),
        Verdict::Restart(_)
    ));
}

// Runs a supervisor on a made-up world: each child "runs" by `child(n)`, which writes its lines to the log, and exits, and each
// sleep moves the clock. It returns the supervisor's result, how many children ran and the sleeps.
fn drive(
    common: &Path,
    which: Which,
    max: usize,
    child: &dyn Fn(u32),
    lock: bool,
) -> (Result<String, String>, u32, Vec<f64>) {
    let n = Cell::new(0u32);
    let slept = RefCell::new(Vec::new());
    let clock = Cell::new(1_000.0);
    let now = || clock.get();
    let sleep = |s: f64| {
        slept.borrow_mut().push(s);
        clock.set(clock.get() + s);
    };
    let mut run_child = || {
        n.set(n.get() + 1);
        let pid = 100 + n.get();
        child(pid);
        Ok(pid)
    };
    let mut take_lock = || lock;
    let (hold, other) = (|| false, || None);
    let work = || Some("batch lane-1 open".to_owned());
    let done = supervise(&mut Sup {
        common,
        which,
        limits: Limits {
            grace_s: 30.0,
            max,
            window_s: 3600.0,
        },
        now: &now,
        sleep: &sleep,
        run_child: &mut run_child,
        take_lock: &mut take_lock,
        hold: &hold,
        other: &other,
        work: &work,
    });
    (done, n.get(), slept.into_inner())
}

// Asserts DEAD_RUNNER_RESTARTS_ITSELF.restarted_with_work_waiting.
#[test]
fn sc_007_a_killed_runner_is_started_again_after_the_grace_with_one_restart_line() {
    let dir = repo("supervise-restart");
    let common = dir.path().join(".git");
    // The first child is killed (a start and no stop); the second idles out.
    let child = |pid: u32| {
        put(
            &common,
            "start",
            &json!({"pid": pid, "why": "make lane-start"}),
        );
        if pid == 102 {
            put(&common, "stop", &json!({"pid": pid, "why": "idle"}));
        }
    };
    let (done, runs, slept) = drive(&common, Which::Lane, 3, &child, true);
    assert_eq!(done.unwrap(), "it stopped by design (idle)");
    assert_eq!(runs, 2);
    // It was started again one grace after the death, well within `restart-s` (300 s).
    assert_eq!(slept, [30.0, 30.0]);
    assert!(slept[0] + crate::locks::START_WAIT_S < 300.0);
    let restarts = events(&common, RESTART);
    assert_eq!(restarts.len(), 1);
    let r = &restarts[0];
    assert_eq!(
        (
            r["supervisor"].as_str(),
            r["died"].as_u64(),
            r["n"].as_u64()
        ),
        (Some("lane"), Some(101), Some(1))
    );
    assert_eq!(
        r["why"],
        "it was killed (no stop line), with work waiting (batch lane-1 open)"
    );
    assert!(r["utc"].is_string() && r["tier"].is_null());
}

// Asserts DEAD_RUNNER_RESTARTS_ITSELF.restarts_capped.
// Asserts DEAD_RUNNER_RESTARTS_ITSELF.unsupervised_promotion_restarted.
#[test]
fn past_restart_max_within_the_window_it_gives_up_once_and_the_wait_says_it_once() {
    let dir = repo("supervise-cap");
    let common = dir.path().join(".git");
    let child = |pid: u32| put(&common, "start", &json!({"pid": pid, "tier": "check"}));
    let (done, runs, _) = drive(&common, Which::Check, 3, &child, true);
    assert_eq!(done.unwrap(), "gave up after 3 restart(s)");
    assert_eq!(runs, 4);
    assert_eq!(events(&common, RESTART).len(), 3);
    let gave = events(&common, GAVE_UP);
    assert_eq!(gave.len(), 1);
    assert_eq!(
        (gave[0]["tier"].as_str(), gave[0]["died"].as_u64()),
        (Some("check"), Some(104))
    );
    assert_eq!(gave[0]["restarts"].as_array().map(Vec::len), Some(3));
    assert!(gave[0]["line"]
        .as_str()
        .unwrap()
        .starts_with("lane: the correctness tier's runner (pid 104) died again"));
    // What the wait reads of the line, and the `owed` line it then writes once.
    assert_eq!(gave[0]["supervisor"], "check");
    let owed = json!({"why": GAVE_UP, "gave_up": gave[0]["utc"], "runner": "check"});
    put(&common, "owed", &owed);
    // The lane runner's own restart of the tier (`revive`) leaves a runner that its supervisor gave up on.
    assert_eq!(crate::runner::check::revive::killed(&common), None);
}

// Asserts DEAD_RUNNER_RESTARTS_ITSELF.restarts_capped.
#[test]
fn restarts_older_than_the_window_or_another_supervisor_s_are_not_counted() {
    let mut own = vec![
        line(RESTART, &json!({"supervisor": "lane"})),
        line(RESTART, &json!({"supervisor": "check"})),
        line(RESTART, &json!({})),
    ];
    own[0]["utc"] = json!("2026-12-13T09:59:00Z");
    let at = l7r_base::iso::parse("2026-12-13T10:00:00Z").unwrap();
    assert_eq!(recent(&own, Which::Lane, at, 3600.0).len(), 1);
    assert_eq!(recent(&own, Which::Lane, at, 30.0).len(), 0);
    own[0]["utc"] = json!("not a time");
    assert_eq!(recent(&own, Which::Lane, at, 3600.0).len(), 0);
}

#[test]
fn a_supervisor_that_cannot_take_its_lock_after_its_child_leaves_to_the_other() {
    let dir = repo("supervise-other");
    let common = dir.path().join(".git");
    let (done, runs, slept) = drive(&common, Which::Lane, 3, &|_| {}, false);
    assert_eq!(done.unwrap(), "another supervisor watches the runner");
    assert_eq!((runs, slept.len()), (1, 0));
}

#[test]
fn a_child_that_cannot_be_spawned_ends_the_supervisor_with_its_error() {
    let dir = repo("supervise-spawn");
    let common = dir.path().join(".git");
    let mut run_child = || Err("no launcher".to_owned());
    let mut take_lock = || true;
    let (now, sleep, hold, other, work) = (|| 0.0, |_: f64| {}, || false, || None, || None);
    let done = supervise(&mut Sup {
        common: &common,
        which: Which::Lane,
        limits: Limits {
            grace_s: 0.0,
            max: 3,
            window_s: 1.0,
        },
        now: &now,
        sleep: &sleep,
        run_child: &mut run_child,
        take_lock: &mut take_lock,
        hold: &hold,
        other: &other,
        work: &work,
    });
    assert_eq!(done.unwrap_err(), "no launcher");
    // A first spawn that failed never reaches these closures, so they are called here by hand.
    assert!(take_lock() && !hold() && other().is_none() && work().is_none());
    sleep(now());
}

// Asserts DEAD_RUNNER_RESTARTS_ITSELF.restarted_with_work_waiting.
// Asserts DEAD_RUNNER_RESTARTS_ITSELF.restarts_capped.
#[test]
fn the_limits_are_the_knobs_defaults_the_grace_never_past_restart_s() {
    let dir = repo("supervise-limits");
    let common = dir.path().join(".git");
    let none = |_: &str| None;
    assert_eq!(
        limits(&common, &none).unwrap(),
        Limits {
            grace_s: 30.0,
            max: 3,
            window_s: 3600.0
        }
    );
    let long = |k: &str| (k == "LANE_DEAD_GRACE_S").then(|| "900".to_owned());
    assert!((limits(&common, &long).unwrap().grace_s - 300.0).abs() < f64::EPSILON);
    let bad = |_: &str| Some("soon".to_owned());
    assert!(limits(&common, &bad)
        .unwrap_err()
        .contains("LANE_DEAD_GRACE_S=soon"));
}

#[test]
fn which_names_its_runner_its_locks_and_its_words() {
    let (c, l) = (Path::new("/c/.git"), Path::new("/t/l7r-gate.sh"));
    assert_eq!(Which::parse("lane"), Some(Which::Lane));
    assert_eq!(Which::parse("check"), Some(Which::Check));
    assert_eq!(Which::parse("tier"), None);
    assert_eq!(Which::Lane.said(), "the lane's runner");
    assert_eq!(Which::Check.said(), "the correctness tier's runner");
    assert_eq!(Which::Lane.runner_lock(c), c.join("l7r-lane/lane.lock"));
    assert_eq!(Which::Check.runner_lock(c), c.join("l7r-lane/check.lock"));
    assert_eq!(
        lock_path(c, Which::Check),
        c.join("l7r-lane/supervise-check.lock")
    );
    assert_eq!(
        Which::Lane.words(l, c),
        ["/t/l7r-gate.sh", "lane", "--work", "/c/.git"]
    );
    assert_eq!(
        Which::Check.words(l, c),
        [
            "/t/l7r-gate.sh",
            "lane",
            "--work",
            "--tier",
            "check",
            "/c/.git"
        ]
    );
    assert_eq!(
        argv(Path::new("/b/l7r-gate"), Which::Lane, l, c),
        [
            "/b/l7r-gate",
            "lane",
            "--supervise",
            "lane",
            "/t/l7r-gate.sh",
            "/c/.git"
        ]
    );
    assert_eq!(
        super::supervised_by(Some(Path::new("/b/l7r-gate")), Which::Check, &[], l, c),
        [
            "/b/l7r-gate",
            "lane",
            "--supervise",
            "check",
            "/t/l7r-gate.sh",
            "/c/.git"
        ]
    );
    let bare = vec!["x".to_owned()];
    assert_eq!(super::supervised_by(None, Which::Lane, &bare, l, c), bare);
}

// Asserts DEAD_RUNNER_RESTARTS_ITSELF.restarted_with_work_waiting.
// Asserts DEAD_RUNNER_RESTARTS_ITSELF.refused_batch_is_no_work.
#[test]
fn the_lane_s_work_is_an_open_batch_and_the_tier_s_none_without_its_branches() {
    // Real git: `lane_work` counts `develop`'s commits by a `rev-list` that the described repository does not answer.
    let dir = l7r_gate_core::ci::fixtures::repo("supervise-work");
    let common = dir.path().join(".git");
    assert_eq!(lane_work(&common), None);
    assert_eq!(check_work(&common), None);
    put(
        &common,
        "batch",
        &json!({"batch": "lane-1", "changes": ["abc"]}),
    );
    assert_eq!(lane_work(&common), Some("batch lane-1 open".to_owned()));
    // Stopped at its bar on red attempts, the open batch is the session's, and no work for a restarted runner.
    put(
        &common,
        "owed",
        &json!({"batch": "lane-1", "stopped": true, "bar": {"asked": "m"}}),
    );
    assert_eq!(lane_work(&common), None);
}

// A stand-in runner for the supervisor's real child. It takes the lane's lock and writes its pid and a `start` line. The first time
// it then sleeps, to be killed; the second time it writes an `idle` stop and exits.
fn fake_runner(dir: &Path) -> PathBuf {
    let exe = dir.join("fake-runner.sh");
    l7r_gate_core::write_executable(
        &exe,
        "#!/bin/sh\n\
         d=\"$3/l7r-lane\"; mkdir -p \"$d\"\n\
         again=; [ -e \"$0.ran\" ] && again=1; touch \"$0.ran\"\n\
         exec 9<>\"$d/lane.lock\"; flock -w 1 9 || exit 0\n\
         echo $$ > \"$d/lane.lock\"\n\
         echo \"{\\\"utc\\\":\\\"2026-12-13T10:00:00Z\\\",\\\"event\\\":\\\"start\\\",\\\"pid\\\":$$}\" >> \"$d/lane.jsonl\"\n\
         if [ -n \"$again\" ]; then\n\
           echo \"{\\\"utc\\\":\\\"2026-12-13T10:00:01Z\\\",\\\"event\\\":\\\"stop\\\",\\\"pid\\\":$$,\\\"why\\\":\\\"idle\\\"}\" >> \"$d/lane.jsonl\"; exit 0\n\
         fi\n\
         exec sleep 60\n",
    );
    exe
}

// Asserts DEAD_RUNNER_RESTARTS_ITSELF.restarted_with_work_waiting.
#[test]
fn sc_007_a_real_runner_killed_with_no_session_and_no_hand_in_is_started_again() {
    let dir = repo("supervise-real");
    let common = dir.path().join(".git");
    let exe = fake_runner(dir.path());
    put(
        &common,
        "batch",
        &json!({"batch": "lane-1", "changes": ["abc"]}),
    );
    let env = |k: &str| (k == "LANE_DEAD_GRACE_S").then(|| "0.2".to_owned());
    let (c, e) = (common.clone(), exe.clone());
    let sup = std::thread::spawn(move || supervise_cli(Which::Lane, &e, &c, &env));
    let first =
        wait_for(|| crate::locks::holder(&common)).expect("the first runner holds its lock");
    assert!(held(&common, Which::Lane));
    assert_eq!(holder(&common, Which::Lane), Some(std::process::id()));
    let killed = Instant::now();
    crate::dispatch::builder::signal(
        &[crate::dispatch::builder::Target::Group(first)],
        crate::dispatch::builder::SIGKILL,
    );
    let done = sup.join().unwrap();
    assert_eq!(
        (done.code, done.stdout.as_str()),
        (
            0,
            "lane: the lane's runner's supervisor ended (it stopped by design (idle))\n"
        )
    );
    // It was restarted within `restart-s`, and its one `restart` line names the pid that was killed.
    assert!(killed.elapsed() < Duration::from_secs(300));
    let restarts = events(&common, RESTART);
    assert_eq!(restarts.len(), 1);
    assert_eq!(restarts[0]["died"].as_u64(), Some(u64::from(first)));
    assert_eq!(events(&common, "start").len(), 2);
    assert!(!held(&common, Which::Lane));
}

// Asks `f` every 20 ms until it answers, for at most 10 s: its last answer. It waits through `poll::until` so that every line here
// runs whatever the timing.
fn wait_for(f: impl Fn() -> Option<u32>) -> Option<u32> {
    let mut got = None;
    let _ = l7r_base::poll::until(Duration::from_secs(10), Duration::from_millis(20), || {
        got = f();
        got.is_some()
    });
    got
}

#[test]
fn the_cli_refuses_a_knob_that_is_no_number_and_says_a_spawn_that_failed() {
    let dir = repo("supervise-cli");
    let common = dir.path().join(".git");
    let bad = |_: &str| Some("x".to_owned());
    assert_eq!(
        supervise_cli(Which::Lane, Path::new("/none"), &common, &bad).code,
        2
    );
    let none = |_: &str| None;
    let r = supervise_cli(
        Which::Lane,
        &dir.path().join("no-such-launcher"),
        &common,
        &none,
    );
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("no-such-launcher"), "{}", r.stderr);
}

#[test]
fn now_s_end_terms_the_supervisor_holding_its_lock_and_none_is_a_no_op() {
    let dir = repo("supervise-end");
    let common = dir.path().join(".git");
    end(&common, Which::Lane);
    let lock = lock_path(&common, Which::Check);
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    let mut sup = std::process::Command::new("sh")
        .arg("-c")
        .arg(format!(
            "exec 9<>{l}; flock 9; echo $$ > {l}; exec sleep 60",
            l = lock.display()
        ))
        .spawn()
        .unwrap();
    assert!(wait_for(|| holder(&common, Which::Check)).is_some());
    end(&common, Which::Check);
    let status = sup.wait().unwrap();
    assert!(!status.success());
}

// A restarted runner resumes the open batch that its killed predecessor left. The second child is the real loop (`runner::work`),
// whose resume records what it was handed, and the waiting work is read by the real `lane_work`.
// Asserts DEAD_RUNNER_RESTARTS_ITSELF.restarted_with_work_waiting.
#[test]
fn a_restarted_lane_runner_s_recovery_resumes_the_open_batch_its_killed_one_left() {
    let dir = repo("supervise-recover");
    let common = dir.path().join(".git");
    put(
        &common,
        "batch",
        &json!({"batch": "lane-1", "changes": ["abc", "def"]}),
    );
    let resumed = RefCell::new(Vec::new());
    let n = Cell::new(0u32);
    let clock = Cell::new(1_000.0);
    let (now, sleep) = (|| clock.get(), |s: f64| clock.set(clock.get() + s));
    let mut run_child = || {
        n.set(n.get() + 1);
        let pid = 100 + n.get();
        if n.get() == 1 {
            // Killed in the middle of a batch: its start is the last line of its own.
            put(&common, "start", &json!({"pid": pid}));
            return Ok(pid);
        }
        let hand_ins = std::collections::BTreeSet::new;
        let mut resume = |b: &log::Batch, r: &[String]| {
            resumed.borrow_mut().push((b.id.clone(), r.to_vec()));
            Ok(())
        };
        let mut step = || Ok(false);
        let unmoved = || None;
        crate::runner::work(&mut crate::runner::Run {
            common: &common,
            pid,
            idle_s: 1.0,
            poll_s: 1.0,
            now: &now,
            sleep: &sleep,
            hand_ins: &hand_ins,
            resume: &mut resume,
            step: &mut step,
            built: "",
            moved: &unmoved,
        })
        .map(|_| pid)
    };
    let mut take_lock = || true;
    let (hold, other) = (|| false, || None);
    let work = || lane_work(&common);
    let done = supervise(&mut Sup {
        common: &common,
        which: Which::Lane,
        limits: Limits {
            grace_s: 30.0,
            max: 3,
            window_s: 3600.0,
        },
        now: &now,
        sleep: &sleep,
        run_child: &mut run_child,
        take_lock: &mut take_lock,
        hold: &hold,
        other: &other,
        work: &work,
    });
    assert_eq!(done.unwrap(), "it stopped by design (idle)");
    assert_eq!(n.get(), 2);
    let restarts = events(&common, RESTART);
    assert_eq!(restarts.len(), 1);
    assert_eq!(
        restarts[0]["why"],
        "it was killed (no stop line), with work waiting (batch lane-1 open)"
    );
    assert_eq!(
        resumed.into_inner(),
        [(
            "lane-1".to_owned(),
            vec!["abc".to_owned(), "def".to_owned()]
        )]
    );
    let start = events(&common, "start").pop().unwrap();
    assert_eq!(start["why"], "resume lane-1");
}

#[test]
fn make_lane_shows_each_supervisor_and_its_last_restart_or_gave_up_line() {
    let dir = repo("supervise-status");
    let common = dir.path().join(".git");
    assert_eq!(super::status_line(&common), "");
    put(
        &common,
        RESTART,
        &json!({"supervisor": "lane", "died": 7, "why": "it was killed", "n": 1, "outcome": "restarted"}),
    );
    // Each line's time is written by the log, so it is read back for the lines to compare whole.
    let at = |event: &str| {
        events(&common, event)[0]["utc"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let restart_at = at(RESTART);
    assert_eq!(
        super::status_line(&common),
        format!("lane: the lane's runner: no supervisor; last restarted at {restart_at} (pid 7 died: it was killed)\n")
    );
    put(
        &common,
        GAVE_UP,
        &json!({"supervisor": "check", "tier": "check", "died": 9, "why": "it stopped on error: x"}),
    );
    let gave_at = at(GAVE_UP);
    let lock = lock_path(&common, Which::Lane);
    let mut sup = std::process::Command::new("sh")
        .arg("-c")
        .arg(format!(
            "exec 9<>{l}; flock 9; echo $$ > {l}; exec sleep 60",
            l = lock.display()
        ))
        .spawn()
        .unwrap();
    let pid = wait_for(|| holder(&common, Which::Lane)).unwrap();
    let both = super::status_line(&common);
    let _ = sup.kill();
    let _ = sup.wait();
    assert_eq!(
        both,
        format!(
            "lane: the lane's runner: its supervisor pid {pid}; last restarted at {restart_at} (pid 7 died: it was killed)\n\
             lane: the correctness tier's runner: no supervisor; it GAVE UP at {gave_at} (pid 9 died: it stopped on error: x) - make lane-start starts it\n"
        )
    );
}

// A restart that cannot be spawned does not end the supervisor. The death is judged again after the grace and tried again, each
// time with a `restart` line that names the spawn's error and counts toward the cap, and past the cap comes the one `gave-up` line.
// Asserts DEAD_RUNNER_RESTARTS_ITSELF.restarts_capped.
#[test]
fn a_restart_that_cannot_be_spawned_is_tried_again_and_counted_toward_the_cap() {
    let dir = repo("supervise-respawn");
    let common = dir.path().join(".git");
    let n = Cell::new(0u32);
    let mut run_child = || {
        n.set(n.get() + 1);
        if n.get() == 1 {
            put(&common, "start", &json!({"pid": 101}));
            return Ok(101);
        }
        Err("lane: l7r-gate: Resource temporarily unavailable".to_owned())
    };
    let mut take_lock = || true;
    let clock = Cell::new(1_000.0);
    let (now, sleep) = (|| clock.get(), |s: f64| clock.set(clock.get() + s));
    let (hold, other) = (|| false, || None);
    let work = || Some("batch lane-1 open".to_owned());
    let done = supervise(&mut Sup {
        common: &common,
        which: Which::Lane,
        limits: Limits {
            grace_s: 30.0,
            max: 2,
            window_s: 3600.0,
        },
        now: &now,
        sleep: &sleep,
        run_child: &mut run_child,
        take_lock: &mut take_lock,
        hold: &hold,
        other: &other,
        work: &work,
    });
    assert_eq!(done.unwrap(), "gave up after 2 restart(s)");
    assert_eq!(n.get(), 3);
    let restarts = events(&common, RESTART);
    assert_eq!(restarts.len(), 2);
    let spawn = "it was killed (no stop line), with work waiting (batch lane-1 open); its restart could not be spawned (lane: l7r-gate: Resource temporarily unavailable)";
    assert_eq!(restarts[1]["why"], spawn);
    assert_eq!(restarts[1]["died"].as_u64(), Some(101));
    let gave = events(&common, GAVE_UP);
    assert_eq!(gave.len(), 1);
    assert_eq!(gave[0]["why"], spawn);
}

// A hand-in waiting or `develop` ahead of `origin/main` is work for the lane's runner too, and a change on `staging` not promoted
// to `develop` is work for the tier's.
// Asserts DEAD_RUNNER_RESTARTS_ITSELF.restarted_with_work_waiting.
#[test]
fn the_lane_s_work_is_a_waiting_hand_in_or_develop_ahead_and_the_tier_s_staging_ahead() {
    use l7r_gate_core::ci::fixtures::git;
    // Real git: `lane_work` counts `develop`'s commits by a `rev-list` that the described repository does not answer.
    let dir = l7r_gate_core::ci::fixtures::repo("supervise-work-ahead");
    let common = dir.path().join(".git");
    git(
        dir.path(),
        &["commit", "-q", "--allow-empty", "-m", "the base"],
    );
    let base = git(dir.path(), &["rev-parse", "HEAD"]);
    git(
        dir.path(),
        &["update-ref", "refs/remotes/origin/main", &base],
    );
    git(dir.path(), &["update-ref", "refs/heads/develop", &base]);
    git(dir.path(), &["update-ref", "refs/heads/staging", &base]);
    // `develop` is at `origin/main` and `staging` at `develop`: nothing waits.
    assert_eq!(lane_work(&common), None);
    assert_eq!(check_work(&common), None);
    git(
        dir.path(),
        &["commit", "-q", "--allow-empty", "-m", "486 T12: one"],
    );
    let one = git(dir.path(), &["rev-parse", "HEAD"]);
    git(dir.path(), &["update-ref", "refs/heads/develop", &one]);
    git(dir.path(), &["update-ref", "refs/heads/staging", &one]);
    assert_eq!(
        lane_work(&common),
        Some("develop 1 commit(s) ahead of origin/main".to_owned())
    );
    git(
        dir.path(),
        &["commit", "-q", "--allow-empty", "-m", "486 T12: two"],
    );
    let two = git(dir.path(), &["rev-parse", "HEAD"]);
    git(dir.path(), &["update-ref", "refs/heads/staging", &two]);
    assert_eq!(
        check_work(&common),
        Some("1 change(s) on staging not promoted".to_owned())
    );
    // A hand-in waits on the lane, told by its done ref and its line in the pool's log.
    git(dir.path(), &["update-ref", "refs/l7r/done/486-T12", &two]);
    let done = json!({"event": "done", "handed_in": true, "detail": "486 T12", "commit": two, "utc": "2026-12-14T04:00:00Z"});
    std::fs::write(common.join("builder-pool.log"), format!("{done}\n")).unwrap();
    assert_eq!(lane_work(&common), Some("1 hand-in(s) waiting".to_owned()));
}

// Catches a pool that stands empty from its dispatcher's death to the next hand-in.
// Asserts DEAD_RUNNER_RESTARTS_ITSELF.restarted_with_work_waiting.
#[test]
fn a_dead_dispatcher_is_restarted_with_nothing_on_staging() {
    use l7r_lane::{tiers::set, tiers::By, tiers::RUN_DISPATCH};
    use l7r_lane_facts::knobs::HAND_IN_BASE;
    let dir = repo("supervise-dispatcher");
    let common = dir.path().join(".git");
    let by = By {
        why: "511 T23",
        who: "test",
        utc: "2026-12-23T12:00:00Z",
    };
    set(dir.path(), RUN_DISPATCH, "runner", by).unwrap();
    assert_eq!(check_work(&common), None);
    set(dir.path(), HAND_IN_BASE, "staged", by).unwrap();
    let killed = [line("start", &json!({"pid": 7}))];
    let said =
        "it was killed (no stop line), with work waiting (the pool's builders are its to start)";
    assert_eq!(
        judge(&killed, false, None, check_work(&common)),
        Verdict::Restart(said.to_owned())
    );
}

// A supervisor whose lock another holds as it starts runs its child all the same. And the tier's supervisor ends when its child is
// gone with no work on `staging`.
// Asserts DEAD_RUNNER_RESTARTS_ITSELF.restarted_with_work_waiting.
#[test]
fn a_lock_held_as_it_starts_and_a_tier_supervisor_with_no_work_ends() {
    let dir = repo("supervise-cli-held");
    let common = dir.path().join(".git");
    let lock = lock_path(&common, Which::Lane);
    let held = l7r_base::tool::flock_within(&lock, 1.0).unwrap().unwrap();
    let none = |_: &str| None;
    let gone = dir.path().join("no-such-launcher");
    let r = on_clock(&|_| {}, |clock| {
        supervise_by(Which::Lane, &gone, &common, &none, clock)
    });
    assert_eq!(r.code, 1);
    // Let go by `flock -u` and not by the drop alone: a child that another test's thread forked may still hold a copy of the
    // descriptor.
    assert!(l7r_base::tool::flock(&held, "-u"));
    drop(held);
    let exe = dir.path().join("gone.sh");
    l7r_gate_core::write_executable(&exe, "#!/bin/sh\nexit 0\n");
    let r = on_clock(&|_| {}, |clock| {
        supervise_by(Which::Check, &exe, &common, &none, clock)
    });
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.contains("with no work waiting"), "{}", r.stdout);
}
