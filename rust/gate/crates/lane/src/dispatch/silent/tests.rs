//! 477 T515: a runner's builder whose transcript stands silent past its bound is ended (a `reap` move, `why` [`SILENT`]), its end
//! line saying so; a fix-up builder so ended is started again on its repair, at most [`super::RESTARTS`] times (a run-list task is
//! briefed again by 477 T522's resume, as any owing end is).

use std::path::Path;
use std::process::Command;

use l7r_shared::tempdir::TempDir;
use serde_json::json;

use super::{reap, restart_fixups, BRIEF, ENDED_SILENT, SILENT};
use crate::dispatch::builder::FIELD;
use crate::dispatch::reap::REAP;
use crate::dispatch::run::{ended, DISPATCHED};
use crate::{log, moves};

/// A stand-in builder the test started itself (fix.md, 468 T190): `sleep 300 & wait` under `sh` in a group of its own, marker
/// `mark` on it - a `claude -p` retrying an API it cannot reach; its group killed when dropped.
struct Hung(u32, Option<std::thread::JoinHandle<()>>);

impl Hung {
    fn start(mark: &str) -> Self {
        use std::os::unix::process::CommandExt as _;
        let mut child = Command::new("sh")
            .args(["-c", "sleep 300 & wait"])
            .env(l7r_shared::lane_wake::agent::ENV, mark)
            .stdin(std::process::Stdio::null())
            .process_group(0)
            .spawn()
            .unwrap();
        let pid = child.id();
        let waiter = std::thread::spawn(move || {
            let _ = child.wait();
        });
        assert!(within(|| alive(pid, mark)));
        Self(pid, Some(waiter))
    }
}

impl Drop for Hung {
    fn drop(&mut self) {
        // the test's own child's group, its pid above 1
        l7r_shared::signal::send(
            l7r_shared::signal::Target::Group(self.0),
            l7r_shared::signal::SIGKILL,
        );
        if let Some(w) = self.1.take() {
            let _ = w.join();
        }
    }
}

fn alive(pid: u32, mark: &str) -> bool {
    l7r_shared::lane_wake::agent::lives(Path::new("/proc"), u64::from(pid), mark)
}

fn within(done: impl Fn() -> bool) -> bool {
    // up to 10 s, a look every 10 ms: no branch of its own, so every line runs whether it holds at once or later
    (0..1_000).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(10));
        done()
    })
}

/// A run-list dispatch of `task` under run `u`, its output `out`, at 2026-12-14T04:00:00Z.
fn dispatch(common: &Path, task: &str, pid: u32, out: &str) {
    let mark = crate::dispatch::run::marker(task);
    let mv = json!({"move": DISPATCHED, "task": task, "run": "u", "pid": pid, "agent_log": out, FIELD: "/pool/b2", "marker": mark, "report": ""});
    log::append(common, "2026-12-14T04:00:00Z", moves::MOVE, &mv).unwrap();
}

/// RED FIRST (477 T515): on 2026-12-14 three runner builders lived 5+ hours past a DNS outage with no transcript write and the
/// runner, which read only their ends, never ended them. A live run-list builder silent past the bound is ended, its move `why`
/// [`SILENT`] keyed by its output; within the bound, or with its transcript written since, it is left.
#[test]
fn a_run_list_builder_silent_past_its_bound_is_ended() {
    let t = TempDir::new("t515-reap");
    let common = t.path().join("common");
    let home = t.path().join("home");
    std::fs::create_dir_all(&common).unwrap();
    let a = Hung::start("run-477-T513");
    dispatch(&common, "477 T513", a.0, "/a/1.log");
    let proc = Path::new("/proc");
    assert!(reap(&common, "not a time", proc, &home, 600.0).is_empty());
    assert!(reap(&common, "2026-12-14T04:09:00Z", proc, &home, 600.0).is_empty());
    let made = reap(&common, "2026-12-14T09:30:00Z", proc, &home, 600.0);
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0]["why"], SILENT);
    assert_eq!(made[0]["agent_log"], "/a/1.log");
    assert!(within(|| !alive(a.0, "run-477-T513")));
    drop(a);
}

/// A fix-up builder silent past its bound is ended too, its moves keyed by its batch.
#[test]
fn a_fix_up_builder_silent_past_its_bound_is_ended_keyed_by_its_batch() {
    let t = TempDir::new("t515-reap-fixup");
    let common = t.path().join("common");
    let home = t.path().join("home");
    std::fs::create_dir_all(&common).unwrap();
    let b = Hung::start("lane-469");
    for (utc, event, f) in [
        (
            "2026-12-14T03:00:00Z",
            "batch",
            json!({"batch": "lane-469"}),
        ),
        (
            "2026-12-14T03:30:00Z",
            "fixup",
            json!({"batch": "lane-469", "repair": "r515"}),
        ),
        (
            "2026-12-14T04:00:00Z",
            "owed",
            json!({"batch": "lane-469", "repair": "r515", "line": "x", "moved": true, "pid": b.0, "agent_log": "/a/2.log", FIELD: "/pool/b4"}),
        ),
    ] {
        log::append(&common, utc, event, &f).unwrap();
    }
    let made = reap(
        &common,
        "2026-12-14T09:30:00Z",
        Path::new("/proc"),
        &home,
        600.0,
    );
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0]["batch"], "lane-469");
    assert_eq!(made[0]["why"], SILENT);
    drop(b);
}

/// The end of a run-list builder the runner ended for its silence says so, never the 477 T509 words; it owes the session (no
/// report), so 477 T522's resume is what briefs it again.
#[test]
fn a_silent_end_says_the_runner_ended_it_for_its_silence() {
    let t = TempDir::new("t515-ended");
    let common = t.path().join("common");
    std::fs::create_dir_all(&common).unwrap();
    // a pid no process holds with this marker: ended
    dispatch(&common, "477 T513", 1_999_999_999, "/a/1.log");
    let reap =
        json!({"move": REAP, "why": SILENT, "agent_log": "/a/1.log", "signal": "TERM", "pid": 1});
    log::append(&common, "2026-12-14T09:30:00Z", moves::MOVE, &reap).unwrap();
    let ends = ended(
        &common,
        &|_| None,
        "2026-12-14T09:31:00Z",
        Path::new("/proc"),
    );
    assert_eq!(ends.len(), 2, "{ends:?}");
    let line = ends[0]["line"].as_str().unwrap();
    assert!(line.contains(ENDED_SILENT), "{line}");
    assert!(!line.contains("outlived its report"), "{line}");
    assert_eq!(ends[1]["owes"], true);
}

/// A stranded fix-up builder ended for its silence is started again on its repair's line, the line saying why; one ended
/// otherwise, or with no brief recorded, is left to the wake.
#[test]
fn a_silent_fix_up_builder_s_repair_is_briefed_again() {
    let t = TempDir::new("t515-restart");
    let common = t.path().join("common");
    std::fs::create_dir_all(&common).unwrap();
    let env = crate::lane::tests::no_env;
    let proc = Path::new("/proc");
    for (utc, event, f) in [
        (
            "2026-12-14T03:00:00Z",
            "batch",
            json!({"batch": "lane-469"}),
        ),
        (
            "2026-12-14T03:30:00Z",
            "fixup",
            json!({"batch": "lane-469", "repair": "r515", "ref": "refs/l7r/batch/lane-469"}),
        ),
        (
            "2026-12-14T04:00:00Z",
            "owed",
            json!({"batch": "lane-469", "repair": "r515", "line": "batch lane-469 red", "moved": true, "pid": 1_999_999_999u32, "agent_log": "/a/2.log", FIELD: "/pool/b4"}),
        ),
    ] {
        log::append(&common, utc, event, &f).unwrap();
    }
    // ended, but not for its silence: left
    assert!(restart_fixups(&common, &env, proc).is_empty());
    log::append(&common, "2026-12-14T09:30:00Z", moves::MOVE, &json!({"move": REAP, "why": SILENT, "agent_log": "/a/2.log", "signal": "TERM", "batch": "lane-469", "pid": 1})).unwrap();
    // no brief recorded: left
    assert!(restart_fixups(&common, &env, proc).is_empty());
    log::append(&common, "2026-12-14T04:00:00Z", moves::MOVE, &json!({"move": crate::dispatch::DISPATCH, "batch": "lane-469", "repair": "r515", BRIEF: "make builder-brief REPAIR=r515", "agent_log": "/a/2.log"})).unwrap();
    let made = restart_fixups(&common, &env, proc);
    assert_eq!(made.len(), 1, "{made:?}");
    let line = made[0]["line"].as_str().unwrap();
    let why = "wrote no transcript past its bound and the runner ended it";
    let ok = line.contains(why) && line.ends_with("batch lane-469 red");
    assert!(ok, "{line}");
    assert!(made[0]["pid"].is_null(), "{}", made[0]);
}

/// The bound's growth (477 T515's plan review): a hand-in under the builder adds [`super::HANDING_IN_S`] - bounded, never "never
/// ended" - another `make` [`l7r_shared::lane_wake::silent::MAKING_S`], nothing none; read from stand-ins the test started.
#[test]
fn a_hand_in_or_a_make_under_a_silent_builder_grows_its_bound_by_a_bounded_knob() {
    let proc = Path::new("/proc");
    let start = |script: &str| {
        Command::new("bash")
            .args(["-c", script])
            .stdin(std::process::Stdio::null())
            .spawn()
            .unwrap()
    };
    let mut hand = start("exec -a builder-done sleep 300");
    let mut make = start("exec -a /usr/bin/make sleep 300");
    let read = |pid: u32, word: &str| {
        let cmd = std::fs::read(proc.join(pid.to_string()).join("cmdline")).unwrap_or_default();
        String::from_utf8_lossy(&cmd).starts_with(word)
    };
    assert!(within(
        || read(hand.id(), "builder-done") && read(make.id(), "/usr/bin/make")
    ));
    let got = (
        super::extra(proc, &[hand.id()]),
        super::extra(proc, &[make.id()]),
        super::extra(proc, &[]),
    );
    let _ = (hand.kill(), make.kill(), hand.wait(), make.wait());
    let want = (
        super::HANDING_IN_S,
        l7r_shared::lane_wake::silent::MAKING_S,
        0.0,
    );
    assert_eq!(got, want);
}
