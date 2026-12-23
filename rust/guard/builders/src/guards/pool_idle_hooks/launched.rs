// A LANE-WAIT THE TRANSCRIPT SAYS STILL RUNS. `/proc` alone is read a moment too late: the wait reads the lane's owed line and
// exits, and until the harness delivers its completion notice, which wakes the session, `/proc` shows no wait. A Stop judged in
// that moment would be held for nothing, at the cost of a turn over the session's whole context. So a background Bash call of
// this session that runs the clone's `make lane-wait` and has no notice yet counts as the wait running
// (`set_down_hooks::still_running`, the reading `finished-run` makes too).

use std::borrow::Cow;
use std::path::{Path, PathBuf};

use serde_json::Value;

use l7r_base::shape::shlex;
use l7r_base::transcript::grown::{self, Kept};
use l7r_guard_run_state::guards::stall_watchdog_hooks::pass;
use l7r_set_down::guards::set_down_hooks::still_running;

// A request blob repeats the history sent to the model, copies of its calls included, so it is not read; `set_down_hooks` passes
// it over too.
const BLOB: &[u8] = br#"{"type":"api-request-blob""#;

// How many of the latest launches are asked whether they still run, newest first. Each ask reads the transcript again, and a
// coordinator starts a wait only once the last has delivered (a CONVENTION).
const NEWEST: usize = 3;

// Whether the session's transcript holds a background Bash call running a `make lane-wait` of `clone` that has not yet ended.
// PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running`
pub(crate) fn launched(transcript: &Path, clone: &Path, proc: &Path) -> bool {
    running(transcript, clone, proc).is_some()
}

// The background task id of the newest such call still running, if any. The refusal of a second wait names it.
pub(crate) fn running(transcript: &Path, clone: &Path, proc: &Path) -> Option<String> {
    newest(transcript, proc, ("lane-wait", clone), &|call, cwd| {
        call["input"]["run_in_background"] == true && runs_wait(command(call), cwd, clone)
    })
}

// A Bash call block's command.
fn command(call: &Value) -> &str {
    call["input"]["command"].as_str().unwrap_or_default()
}

// Whether `argv` is a `make builder-brief`: its one target `builder-brief`, past its flags and `VAR=` words. No rule asks it: the
// tests give it to the transcript's reader as a second matcher beside the lane-wait's.
#[cfg(test)]
pub(crate) fn brief_make(argv: &[String]) -> bool {
    let Some((exe, rest)) = argv.split_first() else {
        return false;
    };
    exe.rsplit('/').next() == Some("make") && pass::make_targets(rest) == ["builder-brief"]
}

// The task id of the newest of the transcript's Bash calls that `wanted` takes (it is given the call's block and its record's
// `cwd`) and whose background task has not yet ended. It asks no call from before the session's own process began, which it reads
// from `proc`, its `/proc`.
fn newest(
    transcript: &Path,
    proc: &Path,
    (needle, clone): (&str, &Path),
    wanted: &dyn Fn(&Value, &Path) -> bool,
) -> Option<String> {
    let since = session_began(proc, std::process::id());
    newest_read(transcript, (needle, clone), wanted, since.as_deref()).0
}

// The newest wanted calls, oldest first, at most [`NEWEST`]. In the kept file each is a line,
// `<id> <time|-> <task|-> <output|->`; the task and its output file are known once the call's result is read.
#[derive(Clone, Default)]
struct Calls(Vec<Call>);

// One kept call: its id, its record's time, its background task and its output file.
type Call = (String, Option<String>, Option<String>, Option<String>);

impl Kept for Calls {
    fn save(&self, out: &mut String) {
        for (id, at, task, output) in &self.0 {
            let word = |w: &Option<String>| w.clone().unwrap_or_else(|| "-".to_owned());
            for part in [
                id.clone(),
                " ".to_owned(),
                word(at),
                " ".to_owned(),
                word(task),
                " ".to_owned(),
                word(output),
                "\n".to_owned(),
            ] {
                out.push_str(&part);
            }
        }
    }

    fn load(lines: &[&str]) -> Option<Self> {
        let word = |w: &str| (w != "-").then(|| w.to_owned());
        let calls = lines.iter().map(|l| {
            let mut w = l.split(' ');
            let (id, at, task, output) = (w.next()?, w.next()?, w.next()?, w.next()?);
            Some((id.to_owned(), word(at), word(task), word(output)))
        });
        calls.collect::<Option<Vec<_>>>().map(Self)
    }
}

// The version of what is kept: a change to what [`Calls`] keeps, or how, takes a new one, so that every older kept file reads as
// foreign.
const VERSION: &str = "launched-2";

// How long after its output file was last written a lane-wait that the transcript reads as running, with none in `/proc`, still
// counts as running, its notice on its way. A notice has been seen to come 7 s after the make exited, so a minute is ample.
// PROCESS: GUESS
pub(crate) const GONE_S: u64 = 60;

// Whether the needle's launches are held to their output's last write ([`written_lately`]). A `make lane-wait`'s are, since every
// caller asks for one only where `/proc` shows none (`waits` in `lane.rs`, `waiter` in `again.rs`). Any other needle's are not:
// `/proc` was not asked first, and a live call may sit silent at work.
fn bounded(needle: &str) -> bool {
    needle == "lane-wait"
}

// Whether the background output file `output` was written within [`GONE_S`]; true where the result named no file, since there is
// nothing to judge by. A wait that died without a notice reads as running in the transcript for good, and trusting it would leave
// the session with no wake-up, a second start refused in the dead one's name.
fn written_lately(output: Option<&str>) -> bool {
    let Some(path) = output else {
        return true;
    };
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .is_some_and(|age| age.as_secs() <= GONE_S)
}

// [`newest`], and how many bytes of the transcript were read for it. The newest [`NEWEST`] calls that `wanted` takes are kept
// with the background task their results name, and then asked, newest first, whether the task still runs. A call with no
// background task ended in the foreground: it takes a place among the newest and is not running. A call stamped before `since` is
// not asked.
//
// A coordinator's transcript grows to hundreds of megabytes and this runs at every Stop, so the calls are kept by the
// transcript's growth (`transcript::grown`), only the bytes appended since the last reading are read, and only a line that names
// `needle` or a background task, outside a request blob, is parsed.
fn newest_read(
    transcript: &Path,
    (needle, clone): (&str, &Path),
    wanted: &dyn Fn(&Value, &Path) -> bool,
    since: Option<&str>,
) -> (Option<String>, u64) {
    let kept = grown::kept_at(
        transcript,
        &format!("{needle}-{}", grown::stamp(&[&clone.to_string_lossy()])),
    );
    let stamp = grown::stamp(&[VERSION, needle, &clone.to_string_lossy()]);
    let (named, task) = (
        grown::finder(needle.as_bytes()),
        grown::finder(b"backgroundTaskId"),
    );
    let step = &mut |calls: &mut Calls, raw: &[u8]| {
        if raw.starts_with(BLOB) || (named.find(raw).is_none() && task.find(raw).is_none()) {
            return;
        }
        let line =
            std::str::from_utf8(raw).map_or_else(|_| String::from_utf8_lossy(raw), Cow::Borrowed);
        let Ok(record) = serde_json::from_str::<Value>(&line) else {
            return;
        };
        for (id, task, output) in results(&record) {
            if let Some(call) = calls.0.iter_mut().find(|c| c.0 == id) {
                call.2 = Some(task);
                call.3 = output;
            }
        }
        let at = record["timestamp"].as_str().map(str::to_owned);
        calls.0.extend(
            called(&record, wanted)
                .into_iter()
                .map(|id| (id, at.clone(), None, None)),
        );
        let past = calls.0.len().saturating_sub(NEWEST);
        calls.0.drain(..past);
    };
    let asked = |calls: &Calls| {
        calls
            .0
            .iter()
            .rev()
            .filter(|(_, at, _, _)| {
                !since
                    .zip(at.as_deref())
                    .is_some_and(|(s, at)| before(at, s))
            })
            .filter(|(_, _, _, output)| !bounded(needle) || written_lately(output.as_deref()))
            .find_map(|(_, _, task, _)| {
                task.as_ref()
                    .filter(|t| still_running(transcript, t).unwrap_or(false))
                    .cloned()
            })
    };
    grown::folded(transcript, kept.as_deref(), &stamp, step, asked).unwrap_or((None, 0))
}

// Whether a record of time `at` was said before `since` (`YYYY-MM-DDTHH:MM:SS`; a trailing `Z` or fraction of either is ignored),
// as `transcript::backward::said_before` reads an assistant's record.
fn before(at: &str, since: &str) -> bool {
    at.get(..19).unwrap_or(at) < since.get(..19).unwrap_or(since)
}

// The second (UTC, `YYYY-MM-DDTHH:MM:SS`) in which the session's own `claude` process began - the nearest `claude` above the
// process `own`, read from `proc` (`/proc`) - or None where none stands above it, as in a test or a hook run by hand. A
// background task belongs to the process that launched it, whose notice reaches that process alone. So a call from before this
// process began is no running call of this session, and a make it ran that still runs is read in `/proc`.
pub(crate) fn session_began(proc: &Path, own: u32) -> Option<String> {
    // A background session's process is named for its version, not `claude`; this finds it too.
    let pid = l7r_lane::lane_wake::session_proc::session(proc, own)?;
    let boot: u64 = std::fs::read_to_string(proc.join("stat"))
        .ok()?
        .lines()
        .find_map(|l| l.strip_prefix("btime "))?
        .trim()
        .parse()
        .ok()?;
    let stat = std::fs::read_to_string(proc.join(pid.to_string()).join("stat")).ok()?;
    // The fields after the name in parentheses, the state first: the twentieth is the start, in ticks of 1/100 s since boot.
    let ticks: u64 = stat[stat.rfind(')')? + 1..]
        .split_whitespace()
        .nth(19)?
        .parse()
        .ok()?;
    let (y, mo, d, h, mi, s) = l7r_base::log::civil(boot + ticks / 100);
    Some(format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}"))
}

// The record's content blocks.
fn blocks(record: &Value) -> impl Iterator<Item = &Value> {
    record
        .pointer("/message/content")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

// The ids of a record's Bash calls that `wanted` takes; it is given each call and the record's `cwd`, where the call starts.
fn called(record: &Value, wanted: &dyn Fn(&Value, &Path) -> bool) -> Vec<String> {
    let cwd = Path::new(record["cwd"].as_str().unwrap_or_default());
    blocks(record)
        .filter(|b| b["type"] == "tool_use" && b["name"] == "Bash")
        .filter(|b| wanted(b, cwd))
        .filter_map(|b| b["id"].as_str().map(str::to_owned))
        .collect()
}

// The background task that a record's result names, under the id of each call its result blocks answer, with the file its output
// is written to (`backgroundOutputPath`). No file is given where the result names none or one with a space, which the kept line
// of [`Calls`] cannot hold.
fn results(record: &Value) -> Vec<(String, String, Option<String>)> {
    let Some(task) = record
        .pointer("/toolUseResult/backgroundTaskId")
        .and_then(Value::as_str)
    else {
        return Vec::new();
    };
    let output = record
        .pointer("/toolUseResult/backgroundOutputPath")
        .and_then(Value::as_str)
        .filter(|p| !p.contains(char::is_whitespace));
    blocks(record)
        .filter(|b| b["type"] == "tool_result")
        .filter_map(|b| b["tool_use_id"].as_str())
        .map(|id| (id.to_owned(), task.to_owned(), output.map(str::to_owned)))
        .collect()
}

// Whether `command`, run in `cwd`, runs a `make lane-wait` whose directory lies in `clone`. Its words are split at `|`, `||`,
// `&&`, `;` and `&`, a redirection and a leading `VAR=` word are dropped, a `cd <dir>` before it moves where it runs, and its
// `-C <dir>` (or `--directory <dir>`) is taken from there.
pub(crate) fn runs_wait(command: &str, cwd: &Path, clone: &Path) -> bool {
    runs_make(command, cwd, clone, pass::lane_wait_make)
}

// [`runs_wait`] for a `make watchdog`: its one target is `watchdog`, never `watchdog-stop` or `watchdog-report`
// (`pass::watchdog_make`).
pub(crate) fn runs_watchdog(command: &str, cwd: &Path, clone: &Path) -> bool {
    runs_make(command, cwd, clone, pass::watchdog_make)
}

// `command` with each unquoted run of `;`, `|` and `&` set apart by spaces, so that [`shlex`] gives it as a word of its own. Bash
// ends a command at a `;` written against a word, as in `x.md; S=/s; make builder-brief`, where shlex alone reads one command
// headed by its first word. The `&` of a redirection (`2>&1`, `&>`) stays with it.
fn spaced(command: &str) -> String {
    let (mut out, mut quote, mut escaped) = (String::with_capacity(command.len() + 8), None, false);
    let mut chars = command.chars().peekable();
    while let Some(c) = chars.next() {
        let redirect = c == '&' && (out.ends_with(['<', '>']) || chars.peek() == Some(&'>'));
        match (quote, c) {
            _ if escaped => escaped = false,
            (Some('\''), '\'') | (Some('"'), '"') => quote = None,
            (None, '\'' | '"') => quote = Some(c),
            (Some('"') | None, '\\') => escaped = true,
            (None, ';' | '|' | '&') if !redirect => {
                out.push(' ');
                out.push(c);
                while let Some(&n @ (';' | '|' | '&')) = chars.peek() {
                    out.push(n);
                    chars.next();
                }
                out.push(' ');
                continue;
            }
            _ => {}
        }
        out.push(c);
    }
    out
}

// [`runs_wait`] for the make that `is` takes (`pass::lane_wait_make`, [`brief_make`]).
fn runs_make(command: &str, cwd: &Path, clone: &Path, is: fn(&[String]) -> bool) -> bool {
    let Some(words) = shlex(&spaced(command)) else {
        return false;
    };
    let mut at: PathBuf = cwd.to_path_buf();
    let mut found = false;
    for piece in words.split(|w| ["|", "||", "&&", ";", "&"].contains(&w.as_str())) {
        // A redirection is dropped, and its target too where that stands as the next word (`> /dev/null`).
        let mut bare = Vec::new();
        let mut target = false;
        for w in piece {
            let redirect = w.contains(['>', '<']);
            if !redirect && !target {
                bare.push(w.clone());
            }
            target = redirect && w.ends_with(['>', '<']);
        }
        let argv: Vec<String> = bare
            .into_iter()
            .skip_while(|w| w.contains('=') && !w.starts_with('-'))
            .collect();
        match argv.as_slice() {
            [cd, dir] if cd == "cd" => at = at.join(dir),
            _ if is(&argv) => {
                let dir = argv
                    .windows(2)
                    .filter(|p| p[0] == "-C" || p[0] == "--directory")
                    .fold(at.clone(), |d, p| d.join(&p[1]));
                found = found || dir.starts_with(clone);
            }
            _ => {}
        }
    }
    found
}

#[cfg(test)]
mod tests;
