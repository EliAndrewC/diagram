// The lane's hold (feature 461 T152) on scratch repositories: the hold recorded with its reason and holder and its line of the log;
// a hand-in under it queued with one line and no runner, `make lane-start` refused, a runner coming up or between batches ended;
// `make lane` showing it first; `make lane-wait` calling nothing of it a fault; the release starting the runner where work waits.

use std::cell::Cell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, repo, scratch};
use l7r_gate_core::Reply;
use l7r_lane::lane_hold::{self, Hold};
use serde_json::json;

use super::{hold, now, release, standing, status_line};
use crate::locks::HELD;
use crate::log;
use crate::runner::{self, Run};
use l7r_gate_lane_base::hold::{queued, refusal};

// 2026-11-28T19:00:00Z in seconds since the epoch.
const AT: f64 = 1_795_892_400.0;

// A stand-in for `l7r-gate`, as the runner's tests': it takes the lock, writes its pid there and sleeps holding it.
pub(super) fn fake_exe(dir: &Path) -> PathBuf {
    let exe = dir.join("fake-l7r-gate");
    l7r_gate_core::write_executable(
        &exe,
        "#!/bin/sh\nexec 9<>\"$3/l7r-lane/lane.lock\"\nflock -w 1 9 || exit 0\necho $$ > \"$3/l7r-lane/lane.lock\"\nexec sleep 30\n",
    );
    exe
}

pub(super) fn placed(common: &Path) -> Hold {
    let h = Hold {
        utc: "2026-11-28T19:00:00Z".to_owned(),
        reason: "the hand landing of T101".to_owned(),
        who: "the tree c".to_owned(),
        wind_down: false,
    };
    lane_hold::write(common, &h).unwrap();
    h
}

pub(super) fn words(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

// A hand-in of `sha` on the pool's log with its done ref, as `make builder-done` leaves one.
pub(super) fn hand_in(root: &Path, sha: &str) {
    git(root, &["update-ref", "refs/l7r/done/461-T12", sha]);
    let done = json!({"event": "done", "handed_in": true, "detail": "461 T12", "commit": sha, "utc": "2026-11-28T19:05:00Z"});
    std::fs::write(root.join(".git/builder-pool.log"), format!("{done}\n")).unwrap();
}

#[test]
fn a_hold_is_recorded_with_its_reason_and_holder_and_a_second_one_is_refused() {
    let dir = repo("lane-hold-place");
    let common = dir.path().join(".git");
    // a hold states why, in two words or more
    for none in [None, Some("  "), Some("later")] {
        let bare = hold(&common, dir.path(), none, None, 0.0);
        assert_eq!(bare.code, 2);
        assert_eq!(
            bare.stderr,
            "lane: a hold states why - make lane-hold REASON=\"<why the lane is held, two words or more>\"\n"
        );
        assert_eq!(standing(&common), None);
    }
    let said = hold(
        &common,
        dir.path(),
        Some(" the hand landing of T101 "),
        None,
        0.0,
    );
    assert_eq!(said.code, 0);
    let name = dir
        .path()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    assert_eq!(
        said.stdout,
        format!("lane: held by the tree {name}: the hand landing of T101 - a hand-in commits and queues and starts no runner, make lane-start starts only the correctness tier's runner; make lane-release lifts it\nlane: no runner runs\n")
    );
    let h = standing(&common).unwrap();
    assert_eq!(
        (h.reason.as_str(), h.who.as_str()),
        (
            "the hand landing of T101",
            format!("the tree {name}").as_str()
        )
    );
    // its line of the lane's log, the hold's own time, and no batch field
    let lines = log::read(&common).to_vec();
    let last = lines.last().unwrap();
    assert_eq!(
        (&last["event"], &last["reason"], last["utc"].as_str()),
        (
            &json!("hold"),
            &json!("the hand landing of T101"),
            Some(h.utc.as_str())
        )
    );
    assert!(last.get("batch").is_none());
    // a second hold is refused and the first stands as it is
    let again = hold(
        &common,
        dir.path(),
        Some("another landing by hand"),
        Some("x"),
        0.0,
    );
    assert_eq!(again.code, 1);
    assert!(again
        .stderr
        .starts_with("lane: already held (0 min, by the tree "));
    assert!(again
        .stderr
        .ends_with("it stands as it is; make lane-release lifts it\n"));
    assert_eq!(standing(&common), Some(h));
}

#[test]
fn a_hold_names_the_holder_given_and_outside_a_tree_the_directory() {
    let dir = scratch("lane-hold-who");
    let common = dir.path();
    let said = hold(
        common,
        dir.path(),
        Some("a landing by hand"),
        Some(" the coordinator "),
        0.0,
    );
    assert_eq!(said.code, 0);
    assert_eq!(standing(common).unwrap().who, "the coordinator");
    lane_hold::remove(common).unwrap();
    // no holder named and no repository: the directory itself
    let said = hold(
        common,
        dir.path(),
        Some("a landing by hand"),
        Some(" "),
        0.0,
    );
    assert_eq!(said.code, 0);
    assert_eq!(
        standing(common).unwrap().who,
        format!("the tree {}", dir.path().display())
    );
}

#[test]
fn a_hold_or_a_release_that_cannot_be_written_is_an_error_naming_the_file() {
    let dir = scratch("lane-hold-unwritable");
    let common = dir.path();
    // the lane's directory a file: neither the hold nor its line can be written
    std::fs::write(common.join(log::DIR), "").unwrap();
    let said = hold(common, dir.path(), Some("a landing by hand"), None, 0.0);
    assert_eq!(said.code, 1);
    assert!(said.stderr.starts_with("lane: ") && said.stderr.ends_with('\n'));
    std::fs::remove_file(common.join(log::DIR)).unwrap();
    // a hold whose release line cannot be written: the log a directory
    placed(common);
    std::fs::create_dir_all(log::path(common)).unwrap();
    let said = release(common, false, &|| unreachable!());
    assert_eq!(said.code, 1);
    assert!(said.stderr.starts_with("lane: "));
}

// Asserts LANE_HOLD_RELEASED.runner_held.
#[test]
fn a_hold_ends_the_running_runner_and_says_whether_it_is_still_in_its_batch() {
    let dir = repo("lane-hold-runner");
    let common = dir.path().join(".git");
    let exe = fake_exe(dir.path());
    assert_eq!(runner::start(&common, &exe, "setsid", 5.0).code, 0);
    let pid = crate::locks::holder(&common).unwrap();
    // the stand-in reads no hold, as a runner inside its batch reads none: the hold says it ends after the batch
    let said = hold(&common, dir.path(), Some("a landing by hand"), None, 0.1);
    assert_eq!(said.code, 0);
    assert!(said.stdout.ends_with(&format!(
        "lane: the runner (pid {pid}) ends after its batch in flight (make lane shows it; make lane-stop NOW=1 TIER=lane ends it at once)\n"
    )));
    // make lane says both, first
    let status = status_line(&common, now());
    assert!(status.starts_with("lane: HELD (0 min, by the tree "));
    assert!(status.ends_with(
        "make lane-start starts only the correctness tier's until make lane-release; the runner is finishing its batch in flight\n"
    ));
    assert_eq!(runner::stop(&common, true, 5.0).code, 0);
    lane_hold::remove(&common).unwrap();
    // a runner that ends inside the wait - here one the test ends, as an idle runner's next tick does
    assert_eq!(runner::start(&common, &exe, "setsid", 5.0).code, 0);
    let pid = crate::locks::holder(&common).unwrap();
    // the kill waits for the hold to stand, then for the hold to have read the runner and its pid: counted from the start, 200 ms
    // could pass before `hold` reached the runner (its `tree_of` runs git first), and under the full gate's load it did - the hold
    // read no runner (check-168, 464 T77's repair; a 0 ms kill fails the same way every run)
    let said = std::thread::scope(|s| {
        s.spawn(|| {
            assert!(crate::locks::within(10.0, || standing(&common).is_some()));
            std::thread::sleep(std::time::Duration::from_millis(500));
            let _ = std::process::Command::new("kill")
                .args(["--", &format!("-{pid}")])
                .status();
        });
        hold(&common, dir.path(), Some("a landing by hand"), None, 10.0)
    });
    assert!(said.stdout.ends_with(&format!(
        "lane: the runner (pid {pid}) ended, no batch in flight\n"
    )));
}

// Asserts LANE_HOLD_RELEASED.runner_held.
#[test]
fn under_a_hold_a_hand_in_queues_with_one_line_and_a_start_is_refused() {
    let dir = repo("lane-hold-start");
    let common = dir.path().join(".git");
    let exe = fake_exe(dir.path());
    let h = placed(&common);
    let ok = || Reply {
        stdout: "handed in to the lane\n".to_owned(),
        stderr: String::new(),
        code: 0,
    };
    // the hand-in's reply stands, one line added, no runner started - where the unheld lane starts one
    let done = runner::on_hand_in(
        &words(&["--hand-in", "T12", "461"]),
        ok(),
        true,
        dir.path(),
        &exe,
    );
    assert_eq!((done.code, done.stderr.as_str()), (0, ""));
    let line = done.stdout.strip_prefix("handed in to the lane\n").unwrap();
    assert!(line.starts_with("lane: the lane is held ("));
    assert!(line.ends_with(
        ", by the tree c: the hand landing of T101): this hand-in is committed and queued, and no runner is started - make lane-release starts it\n"
    ));
    assert_eq!(line.matches('\n').count(), 1);
    assert!(!crate::locks::held(&common));
    // make lane-start: refused naming the hold and the release
    let refused = runner::start(&common, &exe, "setsid", 5.0);
    assert_eq!((refused.code, refused.stdout.as_str()), (1, ""));
    assert!(refused.stderr.starts_with("lane: the lane is held ("));
    assert!(refused.stderr.ends_with(
        "the hand landing of T101): no runner started - make lane-release lifts the hold, and starts the runner where hand-ins wait\n"
    ));
    assert!(!crate::locks::held(&common));
    assert_eq!(
        refusal(&h, AT + 754.0),
        "lane: the lane is held (12 min, by the tree c: the hand landing of T101): no runner started - make lane-release lifts the hold, and starts the runner where hand-ins wait\n"
    );
    assert_eq!(
        queued(&h, AT + 754.0),
        "lane: the lane is held (12 min, by the tree c: the hand landing of T101): this hand-in is committed and queued, and no runner is started - make lane-release starts it\n"
    );
    // released: the same hand-in starts the runner again
    lane_hold::remove(&common).unwrap();
    let done = runner::on_hand_in(
        &words(&["--hand-in", "T12", "461"]),
        ok(),
        true,
        dir.path(),
        &exe,
    );
    assert!(done.stdout.contains("lane: the runner started (pid "));
    assert_eq!(runner::stop(&common, true, 5.0).code, 0);
}

// A hold placed while the start builds: the launcher's build (which here places the hold, as a hand landing would meanwhile) is
// followed by no spawn.
// Asserts LANE_HOLD_RELEASED.runner_held.
#[test]
fn a_hold_placed_while_the_start_builds_gets_no_runner() {
    let dir = repo("lane-hold-build");
    let common = dir.path().join(".git");
    let gates = dir.path().join("gates");
    std::fs::create_dir_all(&gates).unwrap();
    let exe = gates.join("l7r-gate.sh");
    let hold_file = lane_hold::path(&common);
    l7r_gate_core::write_executable(
        &exe,
        &format!(
            "#!/bin/sh\nif [ -n \"$L7R_GATE_PRINT_FRESH\" ]; then mkdir -p '{}'; echo '{{\"utc\": \"2026-11-28T19:00:00Z\", \"reason\": \"placed meanwhile\", \"who\": \"w\"}}' > '{}'; exit 0; fi\nexec 9<>\"$3/l7r-lane/lane.lock\"\nflock -w 1 9 || exit 0\necho $$ > \"$3/l7r-lane/lane.lock\"\nexec sleep 30\n",
            hold_file.parent().unwrap().display(),
            hold_file.display()
        ),
    );
    let refused = runner::start(&common, &exe, "setsid", 3.0);
    assert_eq!(refused.code, 1);
    assert!(refused
        .stderr
        .contains("by w: placed meanwhile): no runner started"));
    // no runner came up behind the refusal
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert!(!crate::locks::held(&common));
}

#[expect(clippy::unnecessary_wraps, reason = "the loop's step seam is a Result")]
fn idle_step() -> Result<bool, String> {
    Ok(false)
}

// Asserts LANE_HOLD_RELEASED.runner_held.
#[test]
fn a_runner_reads_the_hold_between_batches_and_one_coming_up_under_it_leaves() {
    let dir = scratch("lane-hold-work");
    let common = dir.path();
    std::fs::create_dir_all(common.join(log::DIR)).unwrap();
    // the loop: the hold placed during its first sleep ends it at the next tick, far inside its idle bound
    let clock = Cell::new(1000.0);
    let now_at = || clock.get();
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        placed(common);
    };
    let hand_ins = BTreeSet::new;
    let mut resume = |_: &log::Batch, _: &[String]| Ok(());
    let mut step = idle_step;
    let mut run = Run {
        common,
        pid: 9,
        idle_s: 1000.0,
        poll_s: 10.0,
        now: &now_at,
        sleep: &sleep,
        hand_ins: &hand_ins,
        resume: &mut resume,
        step: &mut step,
        built: "",
        moved: &|| None,
    };
    assert_eq!(runner::work(&mut run).unwrap(), HELD);
    assert!((clock.get() - 1010.0).abs() < 1e-9);
    let lines = log::read(common).to_vec();
    let last = lines.last().unwrap();
    assert_eq!(
        (&last["event"], &last["why"], &last["pid"]),
        (&json!("stop"), &json!("make lane-hold"), &json!(9))
    );
    // a runner coming up under the hold: no lock taken, no line written, an open batch not resumed
    log::append(
        common,
        "t",
        "batch",
        &json!({"batch": "lane-3", "changes": ["fffffff6"]}),
    )
    .unwrap();
    let before = log::read(common).to_vec().len();
    let left = runner::work_cli(common, &|_| Some("0.01".to_owned()));
    assert_eq!(
        (left.code, left.stdout.as_str()),
        (0, "lane: the runner stopped (make lane-hold)\n")
    );
    assert_eq!(log::read(common).to_vec().len(), before);
    assert!(!crate::locks::lock_path(common).exists());
    // the resume's stand-in, which no loop above reached (a hold ends the runner before any resume): what it would have answered
    let open = log::batches(&log::read(common).to_vec());
    assert_eq!(resume(&open[0], &[]), Ok(()));
}

#[test]
fn make_lane_shows_a_standing_hold_on_its_first_line_with_its_age_and_reason() {
    let dir = repo("lane-hold-status");
    let common = dir.path().join(".git");
    assert_eq!(status_line(&common, AT), "");
    let ask = |verb: &str, env: &dyn Fn(&str) -> Option<String>| {
        crate::lane::cli(
            &words(&[verb]),
            dir.path(),
            Path::new("/no/such/l7r-gate"),
            env,
        )
    };
    let none = |_: &str| None;
    assert!(ask("status", &none)
        .stdout
        .starts_with("lane: 0 hand-in(s) on the lane"));
    // the command line: the reason and the holder from the environment
    let env = |k: &str| match k {
        "REASON" => Some("the hand landing of T101".to_owned()),
        "WHO" => Some("the coordinator".to_owned()),
        _ => None,
    };
    // the stand-in answers nothing else: since 461 T130 the verbs read the hand-in base from the clone's record, not from it
    assert!(env("HAND_IN_BASE").is_none());
    assert_eq!(ask("hold", &none).code, 2);
    assert_eq!(ask("hold", &env).code, 0);
    let h = standing(&common).unwrap();
    assert_eq!(
        status_line(&common, l7r_base::iso::parse(&h.utc).unwrap() + 754.0),
        "lane: HELD (12 min, by the coordinator: the hand landing of T101) - no lane runner starts and make lane-start starts only the correctness tier's until make lane-release\n"
    );
    let status = ask("status", &none).stdout;
    let mut lines = status.lines();
    assert!(lines
        .next()
        .unwrap()
        .starts_with("lane: HELD (0 min, by the coordinator: the hand landing of T101)"));
    assert!(lines
        .next()
        .unwrap()
        .starts_with("lane: 0 hand-in(s) on the lane"));
    // make lane-start through the command line starts the correctness tier's runner alone (461 T184; here it has no branches) and
    // not the lane's; the release lifts the hold and, nothing waiting, starts no runner
    let alone = ask("start", &none);
    assert_eq!((alone.code, alone.stderr.as_str()), (0, ""));
    assert!(alone.stdout.starts_with("lane: the lane is held ("));
    assert!(alone.stdout.contains("the lane's runner is not started"));
    assert!(!crate::locks::held(&common));
    let freed = ask("release", &none);
    assert_eq!(freed.code, 0);
    assert_eq!(
        freed.stdout,
        "lane: released (held 0 min, by the coordinator: the hand landing of T101)\nlane: no runner started: nothing waits for one\n"
    );
    assert_eq!(standing(&common), None);
    assert_eq!(ask("release", &none).stdout, "lane: no hold stands\n");
    let lines = log::read(&common).to_vec();
    let last = lines.last().unwrap();
    assert_eq!(
        (&last["event"], &last["reason"], last["held_since"].as_str()),
        (
            &json!("release"),
            &json!("the hand landing of T101"),
            Some(h.utc.as_str())
        )
    );
    assert!(last.get("batch").is_none());
    // a hand-in queued under a hold (its commit one `origin/main` does not hold): the release starts the runner, and its exit
    // and words are that start's - here a program that is not there, after the start's wait
    git(
        dir.path(),
        &["commit", "-q", "--allow-empty", "-m", "461 T12: one"],
    );
    let sha = git(dir.path(), &["rev-parse", "HEAD"]).trim().to_owned();
    hand_in(dir.path(), &sha);
    assert_eq!(ask("hold", &env).code, 0);
    let started = ask("release", &env);
    assert_eq!(started.code, 1);
    assert!(started.stdout.starts_with("lane: released (held 0 min"));
    assert!(started.stderr.contains("/no/such/l7r-gate lane --work"));
    assert_eq!(standing(&common), None);
}

// Asserts LANE_HOLD_RELEASED.release_starts_runner.
#[test]
fn a_release_starts_the_runner_where_a_hand_in_or_an_open_batch_waits_from_phase_2_s_base() {
    let dir = repo("lane-hold-release");
    let root = dir.path();
    let common = root.join(".git");
    // a commit `origin/main` does not hold: one it holds has landed and waits for nothing
    git(
        root,
        &["commit", "-q", "--allow-empty", "-m", "461 T12: one"],
    );
    let sha = git(root, &["rev-parse", "HEAD"]).trim().to_owned();
    let calls = Cell::new(0);
    let start = || {
        calls.set(calls.get() + 1);
        Reply {
            stdout: "lane: the runner started (pid 7)\n".to_owned(),
            stderr: "said\n".to_owned(),
            code: 3,
        }
    };
    // a hand-in queued under the hold: phase 1's base starts nothing, phase 2's starts the runner, its reply and exit the release's
    hand_in(root, &sha);
    placed(&common);
    let quiet = release(&common, false, &start);
    assert_eq!((quiet.code, calls.get()), (0, 0));
    assert!(quiet
        .stdout
        .ends_with("lane: no runner started: nothing waits for one\n"));
    placed(&common);
    let served = release(&common, true, &start);
    assert_eq!(
        (served.code, served.stderr.as_str(), calls.get()),
        (3, "said\n", 1)
    );
    assert!(served.stdout.starts_with("lane: released (held "));
    assert!(served
        .stdout
        .ends_with("lane: the runner started (pid 7)\n"));
    // an open batch with no hand-in waiting: started too
    git(root, &["update-ref", "-d", "refs/l7r/done/461-T12"]);
    std::fs::remove_file(common.join("builder-pool.log")).unwrap();
    log::append(
        &common,
        "t",
        "batch",
        &json!({"batch": "lane-3", "changes": ["fffffff6"]}),
    )
    .unwrap();
    placed(&common);
    assert_eq!(release(&common, true, &start).code, 3);
    assert_eq!(calls.get(), 2);
}

mod hand;
mod wind;
