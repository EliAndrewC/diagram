// PROCESS: STATUS_SEGMENT_KEPT.kept_line_shown
// PROCESS: STATUS_SEGMENT_KEPT.refresh_beside
// PROCESS: STATUS_SEGMENT_KEPT.stale_not_shown
// PROCESS: STATUS_SEGMENT_KEPT.waits_when_empty
// PROCESS: STATUS_SEGMENT_KEPT.blank_logged
// The line kept in a file and made beside the redraw. The status line runs `scripts/statusline-segment` with a timeout of 0.5 s
// (`SEGMENT_TIMEOUT` of `usage_cap.py`) and shows no segment for a run that passes it. Making the line starts six or more
// processes in turn (`git`, `date`), and while builders compile, each start is slow enough that the whole can pass the timeout,
// so the segment would keep disappearing.
//
// So the redraw (`lane segment --cached`) reads one file and starts nothing but a refresh. It prints the line last made and,
// where that is older than [`FRESH`], starts `lane segment --refresh` as a detached process, which makes the line under a lock
// (one refresh at a time, any other ends at once) and puts it in place by a rename. The line shown is therefore usually up to one
// redraw old, about 15 s. Where no line is kept yet, or the one kept is older than [`STALE`], the redraw waits up to [`WAIT`] for
// its refresh. A line older than [`STALE`] is never shown, so a refresh that keeps failing gives no segment rather than an old
// one.
//
// The script reads the kept file itself and starts no `--cached` while the line may be shown (S1248): under builder load the start
// of this binary and of its refresh alone took 507 and 642 ms (2026-12-26). The file therefore holds a second line, the time its
// first was made in seconds since 1970, since the shell cannot ask a file's age without a process. The script's `fresh` and
// `stale` are [`FRESH`] and [`STALE`], held equal by a test; `--cached` still answers where there is no line to show.
//
// A blank redraw says why. `usage_cap.py` logs it only as empty, and the streams of the detached refresh are closed, so its cause
// would be written nowhere. Each blank redraw therefore adds one line to [`BLANK_LOG`]: the age of the kept line, and how its
// refresh ended (not started, still running, or an exit such as [`LOCKED`] or [`UNWRITTEN`]). It is not said on stderr, because
// the script holds that back.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime};

use karo_gate_core::Reply;

use crate::asks::Asks;

// The kept line's file and its refresh's lock, in the lane's directory of the git common directory.
pub(crate) const FILE: &str = "segment.txt";
pub(crate) const LOCK: &str = "segment.lock";

// A kept line younger than this is shown and no refresh started. GUESS knob: it is under the status line's 15 s redraw, so each
// regular redraw asks for one refresh and an extra one between them, as a message causes, for none.
pub(super) const FRESH: Duration = Duration::from_secs(10);

// A kept line older than this is never shown. GUESS knob: eight redraws, longer than any one refresh should take under load. The
// status line's own fallback (`SEGMENT_KEEP` of `usage_cap.py`, 60 s) has ended by then too.
pub(super) const STALE: Duration = Duration::from_secs(120);

// How long a redraw with no line to show waits for its refresh. GUESS knob: it leaves room within the 0.5 s timeout for the
// script and this binary to start.
const WAIT: Duration = Duration::from_millis(200);

// The blank redraws' log, beside the kept line.
pub(crate) const BLANK_LOG: &str = "segment-blank.log";

// The size past which the blank log is rolled to `.old` before the next line. GUESS knob: some 600 lines, which is over two hours
// of blank redraws in one tree.
pub(crate) const BLANK_LOG_BOUND: u64 = 64 * 1024;

// The refresh's exit where another refresh holds the lock, and where its line could not be put in place.
pub(crate) const LOCKED: i32 = 3;
pub(crate) const UNWRITTEN: i32 = 4;

// The kept line's path under `common`.
pub(crate) fn file(common: &Path) -> PathBuf {
    common.join(crate::log::DIR).join(FILE)
}

// `karo-gate lane segment --cached` from `cwd`: the kept line where it is no older than [`STALE`], a refresh started by `exe`
// (this binary) where it is older than [`FRESH`] or missing; nothing outside a repository. `begun` is the redraw's start.
#[must_use]
pub fn cached(cwd: &Path, exe: &Path, begun: Instant) -> Reply {
    let stdout = karo_text::layout::common_dir(cwd)
        .map(|common| shown(&file(&common), cwd, exe, begun, WAIT))
        .unwrap_or_default();
    Reply {
        stdout,
        stderr: String::new(),
        code: 0,
    }
}

// What the redraw prints of the line at `kept`, a refresh started where it is due and waited for up to `wait` from `begun` where
// nothing is shown without it.
pub(super) fn shown(kept: &Path, cwd: &Path, exe: &Path, begun: Instant, wait: Duration) -> String {
    let showable = |age: Duration| age <= STALE;
    let age = age_of(kept);
    // read before the refresh starts, so that this is the line the redraw found and not one put in place under it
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

// What a refresh's `status` says of why it kept no line.
fn ending(status: std::process::ExitStatus) -> String {
    use std::os::unix::process::ExitStatusExt as _;
    match (status.code(), status.signal()) {
        (Some(LOCKED), _) => format!("another refresh holds the lock (exit {LOCKED})"),
        (Some(UNWRITTEN), _) => format!("the line could not be written (exit {UNWRITTEN})"),
        (Some(code), _) => format!("exit {code}"),
        (None, signal) => format!("killed by signal {}", signal.unwrap_or_default()),
    }
}

// The blank log beside the kept line at `kept`.
pub(crate) fn blank_log(kept: &Path) -> PathBuf {
    kept.with_file_name(BLANK_LOG)
}

// `cause` added to the blank log with its UTC time, the log first rolled to `.old` where it is past [`BLANK_LOG_BOUND`]. An error
// here is ignored: a log that cannot be written must not fail the redraw.
fn log_blank(kept: &Path, cause: &str) {
    use std::io::Write as _;
    let log = blank_log(kept);
    if std::fs::metadata(&log).is_ok_and(|m| m.len() > BLANK_LOG_BOUND) {
        let _ = std::fs::rename(&log, log.with_extension("log.old"));
    }
    let at = karo_gate_core::record::repo::utc_now();
    let _ = std::fs::create_dir_all(log.parent().unwrap_or(Path::new(".")))
        .and_then(|()| {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&log)
        })
        .and_then(|mut f| writeln!(f, "{at} {cause}"));
}

// The kept line's age, none where it is missing (a clock set back reads as new).
fn age_of(kept: &Path) -> Option<Duration> {
    let at = std::fs::metadata(kept).ok()?.modified().ok()?;
    Some(SystemTime::now().duration_since(at).unwrap_or_default())
}

// The kept line's text without the time under it, nothing where it cannot be read.
fn read(kept: &Path) -> String {
    let text = std::fs::read_to_string(kept).unwrap_or_default();
    text.split_inclusive('\n')
        .next()
        .unwrap_or_default()
        .to_owned()
}

// `exe lane segment --refresh` from `cwd`, its streams closed and in a process group of its own, so the status line's pipes end with
// the redraw and its timeout's kill reaches only the redraw; the error where it did not start.
fn start(cwd: &Path, exe: &Path) -> std::io::Result<std::process::Child> {
    use std::os::unix::process::CommandExt as _;
    karo_os::spawn::spawn(
        Command::new(exe)
            .args(["lane", "segment", "--refresh"])
            .current_dir(cwd)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0),
    )
}

// `karo-gate lane segment --refresh` from `cwd`: the line made ([`super::line`]) and put in place by a rename, under the lock;
// nothing outside a repository. It prints nothing. Its exit is [`LOCKED`] where another refresh holds the lock and [`UNWRITTEN`]
// where the line could not be put in place, so that a blank redraw that waited for it can say why.
#[must_use]
pub(crate) fn refresh(cwd: &Path, asks: &dyn Asks) -> Reply {
    // the logs are parsed on several threads, and each one's own arena would keep what its part freed
    karo_os::arena::cap();
    let code = match asks.clone_dir() {
        Ok(Some(common)) => match made(&common, cwd, asks) {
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

// How a refresh ended.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Made {
    // The line made and put in place.
    Kept,
    // Another refresh holds the lock: none made.
    Locked,
    // The line made but not put in place.
    Unwritten,
}

// The line under `common` made and kept, where this refresh takes the lock at once.
pub(super) fn made(common: &Path, cwd: &Path, asks: &dyn Asks) -> Made {
    let lock = common.join(crate::log::DIR).join(LOCK);
    let Ok(Some(_held)) = karo_os::tool::flock_within(&lock, 0.0) else {
        return Made::Locked;
    };
    let kept = file(common);
    let draft = kept.with_extension(format!("{}", std::process::id()));
    let line = super::line(common, cwd, asks);
    let at = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let line = format!("{line}\n{at}\n");
    if std::fs::write(&draft, line).is_ok() && std::fs::rename(&draft, &kept).is_ok() {
        Made::Kept
    } else {
        let _ = std::fs::remove_file(&draft);
        Made::Unwritten
    }
}
