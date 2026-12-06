//! THE LINE KEPT, MADE BESIDE THE REDRAW (470 T162; the GM 2026-12-06: "our job status ... will disappear temporarily, and then I
//! will only see ... the cap and the percentage ... after, like, a few seconds, they will come back"). The status line runs
//! `scripts/statusline-segment` with a 0.5 s timeout (`usage_cap.py`'s `SEGMENT_TIMEOUT`) and shows no segment for a run past it.
//! Its failures log (`~/.cache/usage-cap-segment/failures.log`, 2026-12-06 03:49Z-04:02Z) held 26 timeouts and 1 exit (a test's
//! scratch repository), no empty line: every dropout in the coordinator's tree a run past 0.5 s. Measured at load 15 that evening:
//! the segment 92 to 429 ms over 20 runs, each of its child processes (`git rev-parse`, `for-each-ref`, `rev-list`, `date`) 11 to
//! 95 ms and a bare `/bin/true` 16 to 37 ms - the wait is the machine's process starts under builder compile load, one run making
//! six or more in turn, so at load 30 (03:50Z) a run passed 0.5 s. And `make lane`'s reading of the hand-ins (`<m> waiting`, which
//! the validation queue now reads) is itself 0.6 s at load 15.
//!
//! So the redraw (`lane segment --cached`, the script's) reads ONE FILE and starts no process but a refresh: it prints the line last
//! made (`<git common dir>/l7r-lane/segment.txt`) and, where that line is older than [`FRESH`], starts `lane segment --refresh` in a
//! process group of its own, its streams closed, which makes the line under a lock (one refresh at a time, the rest end at once) and
//! puts it in place by a rename. The line shown is the one made at the redraw before: it lags the lane by up to one redraw (15 s).
//! Where no line is kept yet, or the one kept is older than [`STALE`], the redraw waits up to [`WAIT`] for its refresh; a line
//! older than [`STALE`] is never shown, so a refresh that keeps failing shows no segment rather than an old one.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime};

use l7r_gate_core::Reply;

/// The kept line's file and its refresh's lock, in the lane's directory of the git common directory.
pub(crate) const FILE: &str = "segment.txt";
pub(crate) const LOCK: &str = "segment.lock";

/// A kept line younger than this is shown with no refresh started. GUESS knob: under the status line's 15 s redraw, so each redraw
/// asks one refresh; a redraw between (a message's) asks none.
const FRESH: Duration = Duration::from_secs(10);

/// A kept line older than this is never shown. GUESS knob: eight redraws, past any one refresh under load; the status line's own
/// fallback (`usage_cap.py`'s `SEGMENT_KEEP`, 60 s) then ends its segment too.
const STALE: Duration = Duration::from_secs(120);

/// How long a redraw with no line to show waits for its refresh. GUESS knob: inside the 0.5 s timeout with the script's and this
/// binary's own starts beside it.
const WAIT: Duration = Duration::from_millis(200);

/// The kept line's path under `common`.
pub(crate) fn file(common: &Path) -> PathBuf {
    common.join(crate::log::DIR).join(FILE)
}

/// `l7r-gate lane segment --cached` from `cwd`: the kept line where it is no older than [`STALE`], a refresh started by `exe`
/// (this binary) where it is older than [`FRESH`] or missing; nothing outside a repository. `begun` is the redraw's start.
#[must_use]
pub fn cached(cwd: &Path, exe: &Path, begun: Instant) -> Reply {
    let stdout = l7r_shared::layout::common_dir(cwd)
        .map(|common| shown(&file(&common), cwd, exe, begun, WAIT))
        .unwrap_or_default();
    Reply {
        stdout,
        stderr: String::new(),
        code: 0,
    }
}

/// What the redraw prints of the line at `kept`, a refresh started where it is due and waited for up to `wait` from `begun` where
/// nothing is shown without it.
pub(super) fn shown(kept: &Path, cwd: &Path, exe: &Path, begun: Instant, wait: Duration) -> String {
    let showable = |age: Duration| age <= STALE;
    let age = age_of(kept);
    // read before the refresh starts: the line this redraw found, never one its refresh puts in place under it
    let found = read(kept);
    if age.is_some_and(|a| a < FRESH) {
        return found;
    }
    let started = start(cwd, exe);
    if age.is_some_and(showable) {
        return found;
    }
    // nothing to show yet: the refresh's line where it ends in time
    if let Some(mut child) = started {
        while begun.elapsed() < wait {
            if child.try_wait().ok().flatten().is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    if age_of(kept).is_some_and(showable) {
        read(kept)
    } else {
        String::new()
    }
}

/// The kept line's age, none where it is missing (a clock set back reads as new).
fn age_of(kept: &Path) -> Option<Duration> {
    let at = std::fs::metadata(kept).ok()?.modified().ok()?;
    Some(SystemTime::now().duration_since(at).unwrap_or_default())
}

/// The kept line's text, nothing where it cannot be read.
fn read(kept: &Path) -> String {
    std::fs::read_to_string(kept).unwrap_or_default()
}

/// `exe lane segment --refresh` from `cwd`, its streams closed and in a process group of its own, so the status line's pipes end with
/// the redraw and its timeout's kill reaches only the redraw; none where it did not start.
fn start(cwd: &Path, exe: &Path) -> Option<std::process::Child> {
    use std::os::unix::process::CommandExt as _;
    l7r_shared::spawn::spawn(
        Command::new(exe)
            .args(["lane", "segment", "--refresh"])
            .current_dir(cwd)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0),
    )
    .ok()
}

/// `l7r-gate lane segment --refresh` from `cwd`: the line made ([`super::line`]) and put in place by a rename, under the lock; nothing
/// where another refresh holds it, or outside a repository. Prints nothing.
#[must_use]
pub fn refresh(cwd: &Path) -> Reply {
    if let Ok(Some(common)) = crate::lane::common_dir(cwd) {
        made(&common, cwd);
    }
    Reply {
        stdout: String::new(),
        stderr: String::new(),
        code: 0,
    }
}

/// The line under `common` made and kept, where this refresh takes the lock at once; whether it was.
pub(super) fn made(common: &Path, cwd: &Path) -> bool {
    let lock = common.join(crate::log::DIR).join(LOCK);
    let Ok(Some(_held)) = l7r_shared::tool::flock_within(&lock, 0.0) else {
        return false;
    };
    let kept = file(common);
    let draft = kept.with_extension(format!("{}", std::process::id()));
    let line = format!("{}\n", super::line(common, cwd));
    std::fs::write(&draft, line).is_ok() && std::fs::rename(&draft, &kept).is_ok()
}
