//! A LANE-WAIT THE TRANSCRIPT SAYS STILL RUNS (470 T33): `/proc` alone is read a moment too late. On 2026-12-02 the coordinator's
//! `make -C <clone> -s lane-wait` (bdiqxf6em, pid 2370469) read lane-84's 05:38:19Z owed line and exited; the Stop's block was
//! recorded 05:38:24.865Z, the task's completion notice 05:38:26.5Z - so pool-idle, reading `/proc` after the make had gone, said "no
//! make lane-wait of this clone runs" while the harness's notice that wakes the session was already on its way, a wasted wake of the
//! whole context. A background Bash call of this session that runs the clone's `make lane-wait` and has no notice yet (its
//! `backgroundTaskId` read by `set_down_hooks::still_running`, the reading `finished-run` makes) counts as the wait running.
// GUARD_EDIT_OK: feature 470 T33 - fixing a guard that fires on correct work: a lane-wait whose notice is on its way read as none

use std::borrow::Cow;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::guards::set_down_hooks::still_running;
use crate::guards::stall_watchdog_hooks::pass;
use crate::shared::shape::shlex;
use crate::shared::transcript::grown::{self, Kept}; // GUARD_EDIT_OK: 477 T373 - the newest calls kept by the transcript's growth

/// A request blob re-emits the history sent to the model, a call's copy among it: not read (as `set_down_hooks` reads none).
const BLOB: &[u8] = br#"{"type":"api-request-blob""#;

/// How many of the latest launches are asked whether they still run, newest first: each ask reads the transcript again, and a
/// coordinator starts a wait only once the last has delivered (a CONVENTION).
const NEWEST: usize = 3;

/// Whether the session's transcript holds a background Bash call running a `make lane-wait` of `clone` that has not yet ended.
/// PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running` - The coordinating session never ends a turn with work owed and nothing set to wake it
pub(crate) fn launched(transcript: &Path, clone: &Path, proc: &Path) -> bool {
    running(transcript, clone, proc).is_some()
}

// GUARD_EDIT_OK: feature 468 T216 - the running wait's task id, which a second start's refusal names
/// The background task id of the newest such call still running, if any.
pub(crate) fn running(transcript: &Path, clone: &Path, proc: &Path) -> Option<String> {
    newest(transcript, proc, ("lane-wait", clone), &|call, cwd| {
        call["input"]["run_in_background"] == true && runs_wait(command(call), cwd, clone)
    })
}

// GUARD_EDIT_OK: feature 477 T253 - a background make builder-brief of the clone with no notice yet is the pick's handout
/// The background task id of the newest Bash call of the session's transcript running a `make builder-brief` of `clone` that has
/// not yet ended (477 T253): any call with a background result, a foreground one the harness moved there too.
pub(crate) fn briefing(transcript: &Path, clone: &Path, proc: &Path) -> Option<String> {
    newest(transcript, proc, ("builder-brief", clone), &|call, cwd| {
        runs_make(command(call), cwd, clone, brief_make)
    })
}

/// A Bash call block's command.
fn command(call: &Value) -> &str {
    call["input"]["command"].as_str().unwrap_or_default()
}

/// Whether `argv` is a `make builder-brief`: its one target `builder-brief`, past its flags and `VAR=` words (477 T253).
pub(crate) fn brief_make(argv: &[String]) -> bool {
    let Some((exe, rest)) = argv.split_first() else {
        return false;
    };
    exe.rsplit('/').next() == Some("make") && pass::make_targets(rest) == ["builder-brief"]
}

// GUARD_EDIT_OK: feature 477 T253 - the transcript's reading shared by the lane-wait and the brief, each naming the call it wants
/// The task id of the newest of the transcript's Bash calls that `wanted` takes (the call's block, its record's `cwd`) and whose
/// background task has not yet ended - only lines naming `needle` or a background task parsed.
// GUARD_EDIT_OK: 477 T300 - read back no further than the session's own process began (`proc` its `/proc`)
fn newest(
    transcript: &Path,
    proc: &Path,
    (needle, clone): (&str, &Path),
    wanted: &dyn Fn(&Value, &Path) -> bool,
) -> Option<String> {
    let since = session_began(proc, std::process::id());
    newest_read(transcript, (needle, clone), wanted, since.as_deref()).0
}

/// The newest wanted calls kept (477 T373), oldest first, at most [`NEWEST`]: each call's id, its record's time and its background
/// task and its output file once its result is read - a line a call, `<id> <time|-> <task|-> <output|->` (477 T543: the output).
#[derive(Clone, Default)]
struct Calls(Vec<Call>);

/// One kept call: its id, its record's time, its background task and its output file.
type Call = (String, Option<String>, Option<String>, Option<String>);

impl Kept for Calls {
    fn save(&self, out: &mut String) {
        for (id, at, task, output) in &self.0 {
            let word = |w: &Option<String>| w.clone().unwrap_or_else(|| "-".to_owned());
            // GUARD_EDIT_OK: lane-398 fix-up r454 - clippy format_push_string, the same line pushed in parts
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

/// The kept reading's version: a change to what [`Calls`] keeps, or how, reads every kept file as foreign.
const VERSION: &str = "launched-2";

/// GUESS knob (477 T543): how long after its output file's last write a lane-wait the transcript reads as running, with none in
/// `/proc`, still counts as running - its notice on its way. 470 T33's notice came 7 s after the make exited; a minute is ample.
/// PROCESS: GUESS
pub(crate) const GONE_S: u64 = 60;

/// Whether the needle's launches are held to their output's last write ([`written_lately`]): a `make lane-wait`'s, which every
/// caller asks only where `/proc` shows none (`lane.rs`'s `waits`, `again.rs`'s `waiter`); never a brief's, which `/proc` does not
/// read first and which may sit silent at work.
fn bounded(needle: &str) -> bool {
    needle == "lane-wait"
}

// GUARD_EDIT_OK: 477 T543 - fixing a guard that trusted a dead wait: a lane-wait's output stale or gone is no running wait
/// Whether the background output file `output` was written within [`GONE_S`]; true where the result named none (a harness that
/// gives no path, read as before). WHY (477 T543): on 2026-12-15 the pool-idle hook named background task bgd1vetek as the
/// session's running lane-wait, its process gone and its output last written 2026-12-14T10:25Z, so no wait was started (a second
/// start refused naming it) and the session's wake-up was down unnoticed.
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

// GUARD_EDIT_OK: 477 T300 - fixing a slow guard: the transcript read from its end, the newest launches asked as before
// GUARD_EDIT_OK: 477 T373 - a slow guard: the newest calls kept by the transcript's growth, the same ones asked
/// [`newest`] and the bytes of the transcript folded for it: the newest [`NEWEST`] calls `wanted` takes (of `clone`'s, by
/// `needle`), each with its result's background task, kept by the transcript's growth (`transcript::grown`, 477 T373), then asked
/// newest first whether its task still runs - a call with no background task (it ended in the foreground) asked and not running
/// (477 T346), a call stamped before `since` (the session's own process start, 477 T300) not asked. Only a line naming `needle` or a
/// background task, outside a request blob, is parsed.
/// WHY: the coordinator's 770 MB transcript was read whole from its start at every Stop (1.6-7.2 s of a 3.1-15 s pool-idle Stop,
/// 14.3G of its 16.3G instructions, 2026-12-09); read from its end (477 T300) it was still read back to the newest launches every
/// Stop (347M of a 1.93G-instruction Stop, callgrind 2026-12-10). The launches are taken newest by their call, where the whole
/// reading took them by their result: the two differ only where two background results came back in the other order from their
/// calls.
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

/// Whether a record of time `at` was said before `since` (`YYYY-MM-DDTHH:MM:SS`, a trailing `Z` or fraction past either ignored),
/// as `transcript::backward::said_before` reads an assistant's record.
fn before(at: &str, since: &str) -> bool {
    at.get(..19).unwrap_or(at) < since.get(..19).unwrap_or(since)
}

// GUARD_EDIT_OK: 477 T300 - the reading's floor: the session's own process start
/// The second (UTC, `YYYY-MM-DDTHH:MM:SS`) the session's own `claude` process began - the nearest `claude` above the process `own`,
/// read from `proc` (`/proc`) - or None where none stands above it (a suite's, or a hook run by hand). WHY (477 T300): a background
/// task belongs to the process that launched it, whose notice reaches it alone; one launched before this process began is no
/// running call of this session, and a make it ran that still runs is read in `/proc`. So [`newest_read`] reads back no further:
/// the coordinator's newest background briefs, fewer than [`NEWEST`], had it read its 770 MB transcript to the start every Stop
/// (6-12 s, 2026-12-09 17:30Z, load 41-55).
pub(crate) fn session_began(proc: &Path, own: u32) -> Option<String> {
    use crate::guards::clone_sync_hooks::solo;
    let pid = solo::session(&solo::chain(own, proc), own)?;
    let boot: u64 = std::fs::read_to_string(proc.join("stat"))
        .ok()?
        .lines()
        .find_map(|l| l.strip_prefix("btime "))?
        .trim()
        .parse()
        .ok()?;
    let stat = std::fs::read_to_string(proc.join(pid.to_string()).join("stat")).ok()?;
    // the fields after the name in parentheses, the state first: the start, in ticks of 1/100 s since boot, is the twentieth
    let ticks: u64 = stat[stat.rfind(')')? + 1..]
        .split_whitespace()
        .nth(19)?
        .parse()
        .ok()?;
    let (y, mo, d, h, mi, s) = crate::shared::log::civil(boot + ticks / 100);
    Some(format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}"))
}

// GUARD_EDIT_OK: 477 T323 - the reading's floor (`before`) moved to transcript::backward::said_before, the owed dispatch's too
/// The record's content blocks.
fn blocks(record: &Value) -> impl Iterator<Item = &Value> {
    record
        .pointer("/message/content")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

/// The ids of a record's Bash calls that `wanted` takes, the record's `cwd` their start.
fn called(record: &Value, wanted: &dyn Fn(&Value, &Path) -> bool) -> Vec<String> {
    let cwd = Path::new(record["cwd"].as_str().unwrap_or_default());
    blocks(record)
        .filter(|b| b["type"] == "tool_use" && b["name"] == "Bash")
        .filter(|b| wanted(b, cwd))
        .filter_map(|b| b["id"].as_str().map(str::to_owned))
        .collect()
}

/// The background task a record's result gives, by the id of each call its result blocks answer (a call is read after its result),
/// with the file its output is written to (`backgroundOutputPath`, 477 T543) - none where the result names none, or one with a
/// space, which [`Calls`]' kept line cannot hold.
// GUARD_EDIT_OK: 477 T300 - the results read before their calls (from the end): each kept by the id of the call it answers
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

/// Whether `command`, run in `cwd`, runs a `make lane-wait` whose directory lies in `clone`: its words split at `|`, `||`, `&&`, `;`
/// and `&`, a redirection and a leading `VAR=` word dropped, a `cd <dir>` before it moving where it runs, its `-C <dir>` (or
/// `--directory <dir>`) taken from there.
// GUARD_EDIT_OK: feature 468 T216 - the matcher shared with a second start's refusal (`again`)
pub(crate) fn runs_wait(command: &str, cwd: &Path, clone: &Path) -> bool {
    runs_make(command, cwd, clone, pass::lane_wait_make)
}

// GUARD_EDIT_OK: feature 477 T253 - the matcher's make asked of `is`: a lane-wait's, or a brief's
// GUARD_EDIT_OK: 477 T346 - fixing a guard that misses correct work: a `;` against a word ends its command, as bash reads it
/// `command` with each unquoted run of `;`, `|` and `&` set apart by spaces, so [`shlex`] gives it as a word of its own (477 T346):
/// `x.md; S=/s; make builder-brief` is three commands, where shlex alone read one headed by its first word. A redirect's `&`
/// (`2>&1`, `&>`) is the redirect's.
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

/// [`runs_wait`] for the make `is` takes (`pass::lane_wait_make`, [`brief_make`]).
fn runs_make(command: &str, cwd: &Path, clone: &Path, is: fn(&[String]) -> bool) -> bool {
    let Some(words) = shlex(&spaced(command)) else {
        return false;
    };
    let mut at: PathBuf = cwd.to_path_buf();
    let mut found = false;
    for piece in words.split(|w| ["|", "||", "&&", ";", "&"].contains(&w.as_str())) {
        // a redirection dropped, and its target where it stands as the next word (`> /dev/null`)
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
