// PROCESS: `WAKEUP_ONLY_FOR_LIVE_LOOP`
//
// `wakeup-hooks`: a timed wakeup cannot outlive its purpose. A `ScheduleWakeup` outside a live `/loop` is refused, and a turn
// cannot end with one pending: every turn end is refused, naming `CronDelete <id>`. The transcript tells a wakeup from a reminder
// the GM asked for, and a live loop from a stopped one. There is no escape, so that the wrong thing cannot be done at all. On an
// unreadable transcript the call fails closed and the turn end open, because without the transcript a turn end cannot tell a
// wakeup from a reminder.

use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Seek, SeekFrom};
use std::os::unix::fs::MetadataExt;

use serde_json::{Map, Value};

use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event, Guard};
use karo_os::log;
use karo_os::session::Session;

// The guard.
pub const GUARD: Guard = Guard {
    name: "wakeup-hooks",
    events: &["PreToolUse", "Stop"],
    matcher: "ScheduleWakeup",
    decide,
};

const SENTINEL: &str = "<<autonomous-loop-dynamic>>";

// What the transcript says: the prompt of every `ScheduleWakeup` that ran, whether a loop is live, and the calls that can change
// either and have no result yet, by their id.
#[derive(Default)]
struct Seen {
    prompts: HashSet<String>,
    live: bool,
    waiting: Map<String, Value>,
}

// A loop's own wakeup: its prompt is the loop input prefixed with `/loop `, or the autonomous sentinel.
// PROCESS: WAKEUP_ONLY_FOR_LIVE_LOOP.fallback_in_loop_refused
fn is_loop_prompt(text: &str) -> bool {
    let t = text.trim();
    t.starts_with("/loop ") || t == "/loop" || t == SENTINEL
}

fn set(v: Option<&Value>) -> bool {
    v.is_some_and(|x| !x.is_null() && *x != Value::Bool(false))
}

// A call counts only once its result says it ran: a refused `ScheduleWakeup` set no wakeup, and its refusal sends the session to
// `CronCreate`, where the same words are a reminder. A refused stop ends no loop, and a refused skill starts none.
// PROCESS: WAKEUP_ONLY_FOR_LIVE_LOOP.reminder_never_named
fn absorb_block(b: &Value, seen: &mut Seen) {
    match (field(b, "type"), field(b, "name")) {
        ("tool_use", "ScheduleWakeup" | "Skill") => {
            seen.waiting.insert(field(b, "id").to_owned(), b.clone());
        }
        ("tool_result", _) => {
            let call = seen.waiting.remove(field(b, "tool_use_id"));
            if let Some(call) = call.filter(|_| !set(b.get("is_error"))) {
                absorb_ran(&call, seen);
            }
        }
        _ => {}
    }
}

// PROCESS: WAKEUP_ONLY_FOR_LIVE_LOOP.live_loop_read
fn absorb_ran(call: &Value, seen: &mut Seen) {
    let null = Value::Null;
    let inp = call.get("input").unwrap_or(&null);
    match field(call, "name") {
        "ScheduleWakeup" if set(inp.get("stop")) => seen.live = false,
        "ScheduleWakeup" if !field(inp, "prompt").is_empty() => {
            seen.prompts.insert(field(inp, "prompt").to_owned());
        }
        "Skill" if field(inp, "skill") == "loop" => seen.live = true,
        _ => {}
    }
}

fn says_loop(content: Option<&Value>) -> bool {
    const COMMAND: &str = "<command-name>/loop</command-name>";
    match content {
        Some(Value::String(t)) => t.contains(COMMAND),
        Some(Value::Array(blocks)) => blocks.iter().any(|b| field(b, "text").contains(COMMAND)),
        _ => false,
    }
}

fn absorb(r: &Value, seen: &mut Seen) -> io::Result<()> {
    if !r.is_object() {
        return Err(io::Error::other("a transcript line that is not an entry"));
    }
    let content = r.get("message").and_then(|m| m.get("content"));
    if field(r, "type") == "user" && says_loop(content) {
        seen.live = true;
    }
    for b in content.and_then(Value::as_array).into_iter().flatten() {
        absorb_block(b, seen);
    }
    Ok(())
}

#[cfg(test)]
thread_local! {
    // The transcript reads a test's decisions made.
    // PROCESS: NONE - a test-only counter, no process decision lies behind it.
    static READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    // The transcript bytes those reads took.
    // PROCESS: NONE - a test-only counter, no process decision lies behind it.
    static BYTES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// A transcript is read from where the last read of it ended. It only grows, so what its ended lines said (the wakeup prompts, and
// whether a loop is live) is kept in the guard log's `wakeup-seen/` directory with the byte offset they end at, keyed by the
// transcript's path, and the next read takes only the lines past it. A file of another inode, or shorter than the offset, is read
// from its start; a last line with no newline yet is read for this answer and not kept; where the record cannot be written, only
// the next read takes longer. A long session's transcript runs to hundreds of megabytes, and read whole it would hold every Stop
// with a cron pending for seconds.
// PROCESS: WAKEUP_ONLY_FOR_LIVE_LOOP.turn_end_reads_gain
fn read(path: &str) -> io::Result<Seen> {
    #[cfg(test)]
    READS.with(|r| r.set(r.get() + 1));
    let mut file = File::open(path)?;
    let meta = file.metadata()?;
    let ino = meta.ino();
    let keep = kept_path(path);
    let (mut seen, mut offset) = load(&keep, path, ino)
        .filter(|(_, at)| *at <= meta.len())
        .unwrap_or_default();
    file.seek(SeekFrom::Start(offset))?;
    let mut reader = BufReader::new(file);
    let mut buf = Vec::new();
    let mut open_line = None;
    loop {
        buf.clear();
        let n = reader.read_until(b'\n', &mut buf)?;
        if n == 0 {
            break;
        }
        #[cfg(test)]
        BYTES.with(|b| b.set(b.get() + n));
        let text = std::str::from_utf8(&buf).map_err(io::Error::other)?;
        let Some(line) = text.strip_suffix('\n') else {
            open_line = Some(text.to_owned());
            break;
        };
        absorb_line(line.strip_suffix('\r').unwrap_or(line), &mut seen)?;
        offset += n as u64;
    }
    save(&keep, path, ino, offset, &seen);
    if let Some(line) = open_line {
        absorb_line(&line, &mut seen)?;
    }
    Ok(seen)
}

// One transcript line taken into `seen`: only a line that can name a wakeup or a loop, or the result of a waiting call, is parsed.
fn absorb_line(line: &str, seen: &mut Seen) -> io::Result<()> {
    let names = ["/loop", "ScheduleWakeup", "\"loop\""];
    if !names.iter().any(|n| line.contains(n)) && !seen.waiting.keys().any(|id| line.contains(id)) {
        return Ok(());
    }
    match serde_json::from_str::<Value>(line) {
        Ok(r) => absorb(&r, seen),
        Err(_) => Ok(()),
    }
}

// Where what a transcript's ended lines said is kept: the guard log's `wakeup-seen/`, a file named by the path's FNV-1a hash.
fn kept_path(path: &str) -> std::path::PathBuf {
    let hash = path.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    log::dir()
        .join("wakeup-seen")
        .join(format!("{hash:016x}.json"))
}

// What was kept of the transcript at `path` (its inode `ino`): what its ended lines said and the offset they end at, or None where
// none was kept for this file. A record with no `waiting` was kept when a refused call's prompt counted, so it is not taken.
fn load(keep: &std::path::Path, path: &str, ino: u64) -> Option<(Seen, u64)> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(keep).ok()?).ok()?;
    if field(&v, "path") != path || v.get("ino").and_then(Value::as_u64) != Some(ino) {
        return None;
    }
    let seen = Seen {
        prompts: v
            .get("prompts")?
            .as_array()?
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
        live: v.get("live")?.as_bool()?,
        waiting: v.get("waiting")?.as_object()?.clone(),
    };
    Some((seen, v.get("offset")?.as_u64()?))
}

// Keep what the transcript's lines to `offset` said, put in one step so no reader meets half of it.
fn save(keep: &std::path::Path, path: &str, ino: u64, offset: u64, seen: &Seen) {
    let mut prompts: Vec<&String> = seen.prompts.iter().collect();
    prompts.sort();
    let text = serde_json::json!({"path": path, "ino": ino, "offset": offset, "live": seen.live, "prompts": prompts, "waiting": seen.waiting});
    let Some(dir) = keep.parent() else { return };
    let _ = std::fs::create_dir_all(dir);
    let _ = karo_os::file_swap::put(keep, text.to_string().as_bytes());
}

const OWN_PROMPT: &str = "BLOCKED: a live /loop paces itself with its OWN prompt - \"/loop <the loop input>\" - and this wakeup carries\nsomething else, which makes it a fallback timer riding on the loop (feature 263). Re-arm with the loop prompt.";
// PROCESS: WAKEUP_ONLY_FOR_LIVE_LOOP.no_escape
const OUTSIDE: &str = "BLOCKED: ScheduleWakeup outside /loop (feature 263).

ScheduleWakeup is the /loop pacing tool. Outside a loop it is a fallback timer, and a fallback outlives
its purpose: on 2026-09-26 one stayed pending after the work it guarded had landed, and the GM's tab
showed the hourglass instead of waiting-for-you. You do not need one:
  - background work (a shell, an agent, a workflow) wakes this session by itself when it finishes;
  - a stalled agent is reported by agent-stall-hooks.sh;
  - a reminder the GM asked for (\"remind me at 3pm\") is CronCreate's job, not this tool's.
There is no escape: a case that seems to need one is a process question for the round arbiter first
(make arbiter-ask SUBJECT=<id> WHY=\"<the case>\"), not a token.";
const UNREADABLE: &str = "BLOCKED: ScheduleWakeup, and this guard could not establish that the session is running a live /loop\n(its transcript was unreadable, or the check itself failed - REFUSE unreadable). Outside a loop, background work wakes\nthe session by itself; a reminder the GM asked for is CronCreate's job. (feature 263)";

fn refuse(rule: &str, text: &str, event: &Event, session: &Session) -> Vec<Answer> {
    log::fire(
        "wakeup",
        "blocked",
        "ScheduleWakeup",
        rule,
        &event.input,
        session,
    );
    vec![Answer::Refuse(text.to_owned())]
}

fn pretool(event: &Event, session: &Session) -> Vec<Answer> {
    if event.tool() != "ScheduleWakeup" && !event.tool().is_empty() {
        return Vec::new();
    }
    let null = Value::Null;
    let input = event.input.get("tool_input").unwrap_or(&null);
    let ending = set(input.get("stop"));
    let Ok(seen) = read(field(&event.input, "transcript_path")) else {
        // PROCESS: WAKEUP_ONLY_FOR_LIVE_LOOP.unreadable_split
        return if ending {
            Vec::new()
        } else {
            refuse("unreadable", UNREADABLE, event, session)
        };
    };
    if event.tool().is_empty() {
        return Vec::new();
    }
    // PROCESS: WAKEUP_ONLY_FOR_LIVE_LOOP.ending_passes
    if ending || (seen.live && is_loop_prompt(field(input, "prompt"))) {
        return Vec::new();
    }
    if seen.live {
        // PROCESS: WAKEUP_ONLY_FOR_LIVE_LOOP.fallback_in_loop_refused
        refuse("not-the-loop-prompt", OWN_PROMPT, event, session)
    } else {
        // PROCESS: WAKEUP_ONLY_FOR_LIVE_LOOP.outside_loop_refused
        refuse("outside-loop", OUTSIDE, event, session)
    }
}

// One line of the block for a pending cron, or None when it is no stale wakeup.
// PROCESS: WAKEUP_ONLY_FOR_LIVE_LOOP.reminder_never_named
fn stale_line(cron: &Value, seen: &Seen) -> Option<String> {
    let (id, prompt) = (field(cron, "id"), field(cron, "prompt"));
    if id.is_empty() || !seen.prompts.contains(prompt) || (seen.live && is_loop_prompt(prompt)) {
        return None;
    }
    let short: String = prompt.chars().take(80).collect();
    let shown = short.replace('\n', " ").replace('|', "/");
    Some(format!(
        "    CronDelete {id}      ({}: {shown})",
        field(cron, "schedule")
    ))
}

fn stop(event: &Event, session: &Session) -> Vec<Answer> {
    // only a pending cron can be a stale wakeup, so with none the transcript, which may be large, is not read
    let crons = event.input.get("session_crons").and_then(Value::as_array);
    // PROCESS: WAKEUP_ONLY_FOR_LIVE_LOOP.turn_end_reads_gain
    if crons.is_none_or(Vec::is_empty) {
        return Vec::new();
    }
    // PROCESS: WAKEUP_ONLY_FOR_LIVE_LOOP.unreadable_split
    let Ok(seen) = read(field(&event.input, "transcript_path")) else {
        return Vec::new();
    };
    let lines: Vec<String> = crons
        .into_iter()
        .flatten()
        .filter_map(|c| stale_line(c, &seen))
        .collect();
    if lines.is_empty() {
        return Vec::new();
    }
    // PROCESS: WAKEUP_ONLY_FOR_LIVE_LOOP.stale_blocks_turn_end
    log::fire(
        "wakeup",
        "blocked",
        "stop",
        "stale-wakeup",
        &event.input,
        session,
    );
    vec![Answer::Refuse(format!(
        "A WAKEUP WOULD OUTLIVE THIS TURN (feature 263): a ScheduleWakeup is still pending outside /loop.\nIt keeps the GM's tab on the hourglass and brings this session back for nothing. Cancel it:\n{}\nBackground work wakes this session by itself when it finishes; nothing needs a timer.",
        lines.join("\n")
    ))]
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    if event.name == "Stop" {
        stop(event, session)
    } else {
        pretool(event, session)
    }
}

#[cfg(test)]
mod tests;
