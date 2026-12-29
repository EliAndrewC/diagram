// THE SWEEPS BESIDE A RUNNER'S LOOP: the threads that read the builders' ends and start the next ones while the runner's own step runs, so
// a gate's minutes hold no free tree idle. What each sweep does is `run.rs`'s and its neighbors'.

use std::path::Path;

use serde_json::json;

use super::{ends_until, handouts_until, tells, WHY};
use crate::dispatch::builder::tier;
use crate::supervised::Which;
use crate::{log, moves};

// `work` (the loop of the runner `which`) run with the threads of [`with_beside_as`] beside it, all stopped and joined before `work`'s
// end is returned and acted on: the runner's `exec` onto a moved tool would drop a brief half made. The briefs under way ([`super::several`]) are waited
// for and no other begun: one sweep filled four trees over 9 minutes while promotion waited (2026-12-24T02:37Z).
pub fn with_beside<T>(common: &Path, which: Which, poll_s: f64, work: impl FnOnce() -> T) -> T {
    with_beside_as(
        common,
        which,
        &|k: &str| karo_text::env::opt(k),
        poll_s,
        work,
    )
}

// The runner's environment as its sweeps' threads read it.
pub type Env<'a> = &'a (dyn Fn(&str) -> Option<String> + Sync);

// The sweeps' stop, set as `work` ends or unwinds. A panic in `work` that left it unset kept the scope waiting on its threads for good,
// the runner alive with its lock held and no other started in its place.
struct Stops<'a>(&'a std::sync::atomic::AtomicBool, Vec<std::thread::Thread>);

impl Drop for Stops<'_> {
    fn drop(&mut self) {
        self.0.store(true, std::sync::atomic::Ordering::Relaxed);
        // each sweep's wait between its runs is ended, not sat out
        self.1.iter().for_each(std::thread::Thread::unpark);
    }
}

// GUESS knob: the least seconds between two of a sweep's runs, whatever the runner's poll: a poll of 0 would run it without a pause.
// PROCESS: GUESS
const POLL_MIN_S: f64 = 0.1;

// GUESS knob: the seconds between two runs of the tells ([`tells`]), whatever the runner's poll: one takes some 20 s of processor time.
// PROCESS: GUESS
const TELL_S: f64 = 60.0;

// [`with_beside`] with its environment `env` given (a test's knobs and stand-in programs). The ends have a thread of their own
// because a sweep's briefs take a minute or more, and an end read on the same thread would wait for them all.
//
// The ends and the handouts are made by the one runner that starts the pool's builders, promotion's. The lane's runner makes what
// follows its batch's fix-up builder (`moves::fixups`) and the coordinating session's restart onto an update.
pub fn with_beside_as<T>(
    common: &Path,
    which: Which,
    env: Env<'_>,
    poll_s: f64,
    work: impl FnOnce() -> T,
) -> T {
    // the runner's memory arenas are capped before its sweeps' threads are started (`karo_base`'s `arena.rs`)
    karo_os::arena::cap();
    let stop = std::sync::atomic::AtomicBool::new(false);
    let starts = || which == Which::Check;
    let poll_s = poll_s.max(POLL_MIN_S);
    let stopping = || stop.load(std::sync::atomic::Ordering::Relaxed);
    std::thread::scope(|s| {
        let mut sweeps = Vec::new();
        let ends = s.spawn(|| {
            beside((common, "ends"), poll_s, &stop, &|now| {
                let proc = &crate::dispatch::proc();
                if starts() {
                    let _ = ends_until((common, env), now, proc, &stopping);
                }
                if which == Which::Lane {
                    let _ = moves::fixups(common, env, now, proc);
                }
            });
        });
        sweeps.push(ends.thread().clone());
        let handouts = s.spawn(|| {
            beside((common, "handouts"), poll_s, &stop, &|now| {
                if starts() {
                    let _ = handouts_until(common, env, now, &stopping);
                }
            });
        });
        sweeps.push(handouts.thread().clone());
        let telling = s.spawn(|| {
            beside((common, "tells"), poll_s.max(TELL_S), &stop, &|now| {
                if starts() {
                    let _ = tells(common, env, now, &stopping);
                }
            });
        });
        sweeps.push(telling.thread().clone());
        let disk = s.spawn(|| {
            beside(
                (common, "disk-sweep"),
                crate::dispatch::disk::CHECK_S,
                &stop,
                &|_| {
                    crate::dispatch::disk::sweep(common, env);
                    crate::dispatch::git_cleanup::sweep(common);
                },
            );
        });
        sweeps.push(disk.thread().clone());
        // promotion's repairs have a thread of their own: its step leaves their builders' starts to it, and behind the handouts one would
        // wait for every brief of a sweep, up to 9 minutes for four trees
        let _beside = (which == Which::Check).then(|| {
            let repairs = s.spawn(|| {
                beside((common, "repairs"), poll_s, &stop, &|_| {
                    let _ = tier::unheld(common, env);
                });
            });
            sweeps.push(repairs.thread().clone());
            tier::Beside::of(common)
        });
        // the coordinating session's restart onto an update is looked for beside the step as the ends are
        if which == Which::Lane {
            let respawn = s.spawn(|| {
                beside(
                    (common, "respawn"),
                    crate::dispatch::respawn::CHECK_S,
                    &stop,
                    &|_| {
                        let _ = crate::dispatch::respawn::sweep(common, env);
                    },
                );
            });
            sweeps.push(respawn.thread().clone());
        }
        let _stops = Stops(&stop, sweeps);
        work()
    })
}

// A sweep beside the runner's step: `sweep`, called `name`, given the time every `poll_s` until `stop` is set, which is read
// between sweeps and where the thread is unparked ([`Stops`]). It runs on a thread of the runner's own, so a gate's minutes in the step hold no free tree idle and
// leave no end unread.
//
// A sweep that panics is said on the lane's log of `common`, a wake, and the next one runs: the thread would else end alone, the
// runner going on with no builder started and nothing said. The same words are said once, not at every poll.
pub(super) fn beside(
    (common, name): (&Path, &str),
    poll_s: f64,
    stop: &std::sync::atomic::AtomicBool,
    sweep: &dyn Fn(&str),
) {
    use std::sync::atomic::Ordering;
    let poll = std::time::Duration::from_secs_f64(poll_s);
    let mut told = String::new();
    while !stop.load(Ordering::Relaxed) {
        let now = karo_gate_core::record::repo::utc_now();
        let swept = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| sweep(&now)));
        if let Err(p) = swept {
            let words = p.downcast_ref::<String>().cloned();
            let words = words.or_else(|| p.downcast_ref::<&str>().map(|w| (*w).to_owned()));
            let line = format!(
                "lane: the runner's {name} sweep panicked - {}; it is tried again every {poll_s:.0} s, and until it passes the work it does is not done",
                words.unwrap_or_default()
            );
            if line != told {
                let _ = log::append(common, &now, "owed", &json!({"why": WHY, "line": line}));
                told = line;
            }
        }
        // the sweep's parsed logs are freed; this gives their pages back (`karo_base`'s `arena.rs`)
        karo_os::arena::trim();
        let until = std::time::Instant::now() + poll;
        while !stop.load(Ordering::Relaxed) {
            let left = until.saturating_duration_since(std::time::Instant::now());
            if left.is_zero() {
                break;
            }
            std::thread::park_timeout(left);
        }
    }
}
