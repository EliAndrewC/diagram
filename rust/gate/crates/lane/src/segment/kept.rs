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
//!
//! A BLANK REDRAW SAYS WHY (470 T169, the tier review of lane-225's finding f294): `usage_cap.py`'s failures log reads a blank one
//! only as `exit 0, empty`, and the detached refresh's streams are closed, so its cause was written nowhere. Each blank redraw
//! appends one line to [`BLANK_LOG`] beside the kept line: the kept line's age (or none kept) and its refresh's end - not started,
//! still running at the wait's end (slow or hung), or ended with no line kept, by its exit: [`LOCKED`] (another refresh holds the
//! lock, as a hung one does), [`UNWRITTEN`], a panic's 101, a signal. Kept to [`BLANK_LOG_BOUND`] bytes, the older half once
//! rolled to `.old`. Logged here, not on stderr: the script holds its stderr back (470 T163), and `usage_cap.py` needs no edit.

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

/// The blank redraws' log, beside the kept line.
pub(crate) const BLANK_LOG: &str = "segment-blank.log";

/// The blank log's size past which it is rolled to `.old` before the next line. GUESS knob: some 600 lines, a blank redraw every
/// 15 s for over two hours in one tree.
pub(crate) const BLANK_LOG_BOUND: u64 = 64 * 1024;

/// The refresh's exit where another refresh holds the lock, and where its line could not be put in place.
pub(crate) const LOCKED: i32 = 3;
pub(crate) const UNWRITTEN: i32 = 4;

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
    let mut started = start(cwd, exe);
    if age.is_some_and(showable) {
        return found;
    }
    // nothing to show yet: the refresh's line where it ends in time
    let mut ended = None;
    if let Ok(child) = &mut started {
        while begun.elapsed() < wait && ended.is_none() {
            ended = child.try_wait().ok().flatten();
            if ended.is_none() {
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    }
    if age_of(kept).is_some_and(showable) {
        return read(kept);
    }
    let refresh = match (&started, ended) {
        (Err(err), _) => format!("its refresh did not start: {err}"),
        (Ok(_), None) => format!(
            "its refresh still running after {} ms",
            begun.elapsed().as_millis()
        ),
        (Ok(_), Some(status)) => format!("its refresh ended with no line kept: {}", ending(status)),
    };
    let line = match age {
        None => "no line kept".to_owned(),
        Some(a) => format!(
            "the line kept is {} s old (past {} s)",
            a.as_secs(),
            STALE.as_secs()
        ),
    };
    log_blank(kept, &format!("{line}; {refresh}"));
    String::new()
}

/// What a refresh's `status` says of why it kept no line.
fn ending(status: std::process::ExitStatus) -> String {
    use std::os::unix::process::ExitStatusExt as _;
    match (status.code(), status.signal()) {
        (Some(LOCKED), _) => format!("another refresh holds the lock (exit {LOCKED})"),
        (Some(UNWRITTEN), _) => format!("the line could not be written (exit {UNWRITTEN})"),
        (Some(code), _) => format!("exit {code}"),
        (None, signal) => format!("killed by signal {}", signal.unwrap_or_default()),
    }
}

/// The blank log beside the kept line at `kept`.
pub(crate) fn blank_log(kept: &Path) -> PathBuf {
    kept.with_file_name(BLANK_LOG)
}

/// `cause` appended to the blank log with its UTC time, the log rolled to `.old` first past [`BLANK_LOG_BOUND`]; never fails the
/// redraw.
fn log_blank(kept: &Path, cause: &str) {
    use std::io::Write as _;
    let log = blank_log(kept);
    if std::fs::metadata(&log).is_ok_and(|m| m.len() > BLANK_LOG_BOUND) {
        let _ = std::fs::rename(&log, log.with_extension("log.old"));
    }
    let at = l7r_gate_core::record::repo::utc_now();
    let _ = std::fs::create_dir_all(log.parent().unwrap_or(Path::new(".")))
        .and_then(|()| {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&log)
        })
        .and_then(|mut f| writeln!(f, "{at} {cause}"));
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
/// the redraw and its timeout's kill reaches only the redraw; the error where it did not start.
fn start(cwd: &Path, exe: &Path) -> std::io::Result<std::process::Child> {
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
}

/// `l7r-gate lane segment --refresh` from `cwd`: the line made ([`super::line`]) and put in place by a rename, under the lock; nothing
/// outside a repository. Prints nothing; exits [`LOCKED`] where another refresh holds the lock and [`UNWRITTEN`] where the line could
/// not be put in place, so a blank redraw that waited for it can say why (470 T169).
#[must_use]
pub fn refresh(cwd: &Path) -> Reply {
    let code = match crate::lane::common_dir(cwd) {
        Ok(Some(common)) => match made(&common, cwd) {
            Made::Kept => 0,
            Made::Locked => LOCKED,
            Made::Unwritten => UNWRITTEN,
        },
        _ => 0,
    };
    Reply {
        stdout: String::new(),
        stderr: String::new(),
        code,
    }
}

/// How a refresh ended.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Made {
    /// The line made and put in place.
    Kept,
    /// Another refresh holds the lock: none made.
    Locked,
    /// The line made but not put in place.
    Unwritten,
}

/// The line under `common` made and kept, where this refresh takes the lock at once.
pub(super) fn made(common: &Path, cwd: &Path) -> Made {
    let lock = common.join(crate::log::DIR).join(LOCK);
    let Ok(Some(_held)) = l7r_shared::tool::flock_within(&lock, 0.0) else {
        return Made::Locked;
    };
    let kept = file(common);
    let draft = kept.with_extension(format!("{}", std::process::id()));
    let line = format!("{}\n", super::line(common, cwd));
    if std::fs::write(&draft, line).is_ok() && std::fs::rename(&draft, &kept).is_ok() {
        Made::Kept
    } else {
        let _ = std::fs::remove_file(&draft);
        Made::Unwritten
    }
}
