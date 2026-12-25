// `agent-stall-hooks`: a background subagent that has stopped without a word is reported at the next prompt, never assumed to be
// running. The harness tells a session when an agent completes and says nothing when one hangs, so without this a session can wait
// on a hung reader for hours.
//
// A stall's shape: the agent's transcript ends on a record that waits for the model's reply ([`kind_of`]) and the file has not changed
// for `AGENT_STALE_S`. A finished agent ends on an `assistant` record, or, where a workflow asked it for a structured answer, on that
// answer's own `user` record. The harness gives no other sign of life.
//
// An agent the session launched writes in its `subagents` directory; one a workflow launched, in `subagents/workflows/<run>/`. Both
// are read ([`transcripts`]).
//
// The guard answers at a prompt; [`cli`] holds the modes run by hand. `scripts/hooks/agent-stall-hooks.sh` forwards to them,
// because the messages here print a command that a session runs.

use std::collections::HashSet;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde_json::Value;

use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event, Guard, Reply};
use l7r_os::log;
use l7r_os::session::Session;

pub const GUARD: Guard = Guard {
    name: "agent-stall-hooks",
    events: &["UserPromptSubmit"],
    matcher: "*",
    decide,
};

// How long a transcript must stand still, how old one may be and still count, how long the watch sleeps between looks, and how many
// looks it takes (`AGENT_WATCH_TICKS`, for a test; unset, the watch never ends).
// PROCESS: AGENT_STALL_REPORTED.stall_shape
pub(crate) struct Limits {
    pub stale: u64,
    pub recent: u64,
    pub tick: f64,
    pub ticks: Option<u64>,
}

impl Limits {
    pub(crate) fn from_env(env: &dyn Fn(&str) -> Option<String>) -> Self {
        let num = |k: &str, d: u64| env(k).and_then(|v| v.parse().ok()).unwrap_or(d);
        Self {
            stale: num("AGENT_STALE_S", 300),
            recent: num("AGENT_RECENT_S", 172_800),
            tick: env("AGENT_TICK_S")
                .and_then(|v| v.parse().ok())
                .unwrap_or(30.0),
            ticks: env("AGENT_WATCH_TICKS").and_then(|v| v.parse().ok()),
        }
    }

    // The limits from the environment, read through `l7r_text::env`, where a test sets its own.
    fn read() -> Self {
        Self::from_env(&l7r_text::env::opt)
    }
}

// The first read back from a transcript's end: about two of the median last line, which is 2.1 KB.
// PROCESS: GUESS - a knob: a short last record in one read, a long one in a few doubling reads.
const FIRST_STEP: u64 = 4_096;
// The largest read back from a transcript's end.
// PROCESS: GUESS - a knob: a long last record in few reads, little memory a read.
const MAX_STEP: u64 = 65_536;

// A transcript's last JSON record, read back from its end until that line is whole; `None` when unreadable.
pub(crate) fn last_record(path: &Path) -> Option<Value> {
    serde_json::from_slice(&last_line(path)?.0).ok()
}

// A file's last non-empty line and the bytes read from its end to find it: a first step of [`FIRST_STEP`], each later one twice the
// last, up to [`MAX_STEP`]. The steps start small because a prompt may read hundreds of transcripts, and most end on a short line.
// PROCESS: AGENT_STALL_REPORTED.moved_alone_read
fn last_line(path: &Path) -> Option<(Vec<u8>, u64)> {
    let mut f = File::open(path).ok()?;
    let mut pos = f.seek(SeekFrom::End(0)).ok()?;
    let mut buf: Vec<u8> = Vec::new();
    let trimmed = |b: &[u8]| b.len() - b.iter().rev().take_while(|c| **c == b'\n').count();
    let mut next = FIRST_STEP;
    while pos > 0 {
        let step = next.min(pos);
        next = (next * 2).min(MAX_STEP);
        pos -= step;
        f.seek(SeekFrom::Start(pos)).ok()?;
        let mut chunk = vec![0; usize::try_from(step).ok()?];
        f.read_exact(&mut chunk).ok()?;
        chunk.extend_from_slice(&buf);
        buf = chunk;
        if buf[..trimmed(&buf)].contains(&b'\n') {
            break;
        }
    }
    let read = buf.len() as u64;
    let body = &buf[..trimmed(&buf)];
    let line = body.rsplit(|c| *c == b'\n').next()?;
    Some((line.to_vec(), read))
}

// The kind of a record that waits for the model's reply, and of a `user` record that no reply is owed to.
const WAITING: &str = "user";
const ENDED: &str = "ended";

// The kind of a transcript's last record.
fn last_type(path: &Path) -> Option<String> {
    kind_of(&last_record(path)?).map(str::to_owned)
}

// A record's `type`, but for two. An `api-request`, which the harness writes as it asks the model for a turn, is [`WAITING`] as the
// `user` record before it is. A `user` record that ends its agent's work is [`ENDED`]: the harness marks the result of a tool that
// ends the turn (`toolEndsTurn`, a workflow agent's structured answer), and writes `[Request interrupted by user...]` as the last
// word of an agent that was stopped.
// PROCESS: AGENT_STALL_REPORTED.stall_shape
fn kind_of(record: &Value) -> Option<&str> {
    let kind = record["type"].as_str().filter(|t| !t.is_empty())?;
    let ends = record["toolEndsTurn"] == true
        || record["message"]["content"][0]["text"]
            .as_str()
            .is_some_and(|t| t.starts_with("[Request interrupted by user"));
    Some(match kind {
        "api-request" => WAITING,
        "user" if ends => ENDED,
        other => other,
    })
}

// One agent's transcript: its id, the workflow run that launched it (none for the session's own), and its directory entry.
struct Transcript {
    id: String,
    run: Option<String>,
    entry: std::fs::DirEntry,
}

// The transcripts in `dir` itself, each launched by `run`. Only transcripts are kept, each to be stat'd through its directory entry
// so that its path is not walked again: a long session has thousands.
fn listed(dir: &Path, run: Option<&str>) -> Vec<Transcript> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let id = name.strip_prefix("agent-")?.strip_suffix(".jsonl")?;
            Some(Transcript {
                id: id.to_owned(),
                run: run.map(str::to_owned),
                entry,
            })
        })
        .collect()
}

// Every agent's transcript under the session's `subagents` directory `dir`, by id: its own agents' and each workflow run's.
// PROCESS: AGENT_STALL_REPORTED.stall_reported
fn transcripts(dir: &Path) -> Vec<Transcript> {
    let mut all = listed(dir, None);
    for run in std::fs::read_dir(dir.join("workflows"))
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
    {
        let name = run.file_name().to_string_lossy().into_owned();
        all.extend(listed(&run.path(), Some(&name)));
    }
    all.sort_by(|a, b| a.id.cmp(&b.id));
    all
}

// What [`scan`] says of a transcript: its agent's id, the workflow run that launched it, its age, and its last record's kind.
struct Seen {
    id: String,
    run: Option<String>,
    age: u64,
    kind: String,
}

// Which of a session's settled transcripts ([`settled`]) one scan looks at.
#[derive(Clone, Copy)]
enum Look {
    // Every one: a scan run by hand, and the watch.
    All,
    // One share of [`SHARES`], this turn's: a prompt, which the user waits for.
    Share(u64),
}

// How many prompts pass between two looks at a settled transcript. A long session has over a thousand, and asking each one's time
// at every prompt read hundreds of blocks from a disk that is often busy.
// PROCESS: GUESS - a knob: a woken agent that hangs is still named within a few prompts.
const SHARES: u64 = 8;

// How long a transcript that waits for nothing must stand still to be settled. An agent whose last record is its own call may only
// be running a long command.
// PROCESS: GUESS - a knob: the two hours at which the harness stops a shell's background run.
const SETTLED_SECS: u64 = 7_200;

// The kind kept for a transcript older than the scan's `recent`, which is not read.
const OLD: &str = "old";

// Whether a transcript kept as `v` is settled at `now`: too old to count, or ended on a record that waits for nothing and unmoved
// for [`SETTLED_SECS`]. Only an agent that is sent a new message moves it again. One that could not be read (`-`) is not settled.
fn settled(v: &Value, now: SystemTime) -> bool {
    let still = stamp(now, 0)
        .0
        .saturating_sub(v[0].as_u64().unwrap_or(u64::MAX));
    still >= SETTLED_SECS * 1_000_000_000 && v[2].as_str().is_some_and(|k| k != WAITING && k != "-")
}

impl Look {
    // Whether this scan leaves the settled transcript `id` alone.
    fn passes(self, id: &str) -> bool {
        match self {
            Look::All => false,
            Look::Share(turn) => id.bytes().map(u64::from).sum::<u64>() % SHARES != turn % SHARES,
        }
    }
}

// This prompt's turn, one more than the last prompt's, kept beside `stall-ack`; 0 where none can be read.
fn next_turn(dir: &Path) -> u64 {
    let at = dir.join("../stall-turn");
    let turn = std::fs::read_to_string(&at)
        .ok()
        .and_then(|t| t.trim().parse::<u64>().ok())
        .map_or(0, |t| t.wrapping_add(1));
    let _ = std::fs::write(&at, turn.to_string());
    turn
}

// Each transcript no older than `recent`, with the kind of its last record ([`kind_of`]). The kind is `-` where the transcript
// is younger than `stale`, and so not read, or where none can be read. A stale transcript is read only when it has moved since it
// was last read ([`kept`]). A settled one that `look` passes over is left out, its time not asked.
// PROCESS: AGENT_STALL_REPORTED.stall_shape
// PROCESS: AGENT_STALL_REPORTED.settled_in_turn
fn scan(dir: &Path, stale: u64, recent: u64, look: Look) -> Vec<Seen> {
    let now = SystemTime::now();
    let old = known(dir);
    let mut new = Known::new();
    let mut out = Vec::new();
    for Transcript { id, run, entry } in transcripts(dir) {
        if let Some(v) = old.get(&id).filter(|v| settled(v, now) && look.passes(&id)) {
            new.insert(id, v.clone());
            continue;
        }
        let meta = entry.metadata().ok();
        let at = meta.as_ref().and_then(|m| m.modified().ok());
        let age = at
            .and_then(|at| now.duration_since(at).ok())
            .map_or(0, |d| d.as_secs());
        if age > recent {
            new.insert(id, serde_json::json!([0, 0, OLD]));
            continue;
        }
        let kind = if age >= stale {
            let moved = at.zip(meta.as_ref()).map(|(t, m)| stamp(t, m.len()));
            kept(&old, &mut new, &id, moved, &entry.path())
        } else {
            "-".to_owned()
        };
        out.push(Seen { id, run, age, kind });
    }
    if new != old {
        let tmp = known_path(dir).with_extension(format!("{}", std::process::id()));
        let _ = std::fs::write(&tmp, Value::Object(new).to_string())
            .and_then(|()| std::fs::rename(&tmp, known_path(dir)));
    }
    out
}

// Each stale transcript's last kind as it was read, by id: `[modified (ns since the epoch), size, kind]`. A stale transcript does
// not move, so this spares each prompt reading the last record of every one again, hundreds in a long session. One past the scan's
// `recent` is `[0, 0, "old"]`, which no file's time and size match, so that it is read once it moves.
type Known = serde_json::Map<String, Value>;

// Where [`Known`] is kept: the session's directory, beside `stall-ack`.
fn known_path(dir: &Path) -> PathBuf {
    dir.join("../stall-types.json")
}

fn known(dir: &Path) -> Known {
    std::fs::read_to_string(known_path(dir))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

// A file's modified time in nanoseconds since the epoch and its size: what says it moved.
fn stamp(at: SystemTime, len: u64) -> (u64, u64) {
    let ns = at
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_nanos()).unwrap_or(u64::MAX));
    (ns, len)
}

// A stale transcript's last kind: `old`'s where its time and size are the same, else read from the file; kept in `new` either way.
// PROCESS: AGENT_STALL_REPORTED.moved_alone_read
fn kept(old: &Known, new: &mut Known, id: &str, at: Option<(u64, u64)>, f: &Path) -> String {
    let same = |(t, n): (u64, u64)| {
        let v = old.get(id)?.as_array()?;
        let was = (v.first()?.as_u64()?, v.get(1)?.as_u64()?);
        (was == (t, n)).then(|| v.get(2)?.as_str().map(str::to_owned))?
    };
    let kind = at
        .and_then(same)
        .unwrap_or_else(|| last_type(f).unwrap_or_else(|| "-".to_owned()));
    if let Some((t, n)) = at {
        new.insert(id.to_owned(), serde_json::json!([t, n, kind]));
    }
    kind
}

// The line for each stalled transcript; with `seen`, each stall once until its transcript moves again.
// PROCESS: AGENT_STALL_REPORTED.stall_shape
// PROCESS: AGENT_STALL_REPORTED.ack_ends_it
fn report(
    dir: &Path,
    l: &Limits,
    look: Look,
    mut seen: Option<&mut HashSet<String>>,
) -> Vec<String> {
    let mut out = Vec::new();
    for Seen { id, run, age, kind } in scan(dir, l.stale, l.recent, look) {
        if dir.join("../stall-ack").join(&id).exists() {
            continue;
        }
        if age < l.stale {
            if let Some(s) = seen.as_deref_mut() {
                s.remove(&id);
            }
            continue;
        }
        if kind != WAITING || seen.as_deref_mut().is_some_and(|s| !s.insert(id.clone())) {
            continue;
        }
        // the exact command, with the directory scanned already in it: a mark made under another directory, such as the tasks
        // directory a task notification names, is one nothing reads, and the stall comes back at every prompt
        let act = run.map_or_else(
            || "stop it (TaskStop) and relaunch its batch".to_owned(),
            |run| {
                format!(
                    "stop its workflow (TaskStop) and resume it (Workflow, resumeFromRunId {run})"
                )
            },
        );
        out.push(format!(
            "STALLED {id}: transcript unchanged for {age}s, last record a tool_result with no reply. It is not still running: {act}, or read the rest yourself \
in a NEW background agent; never in a foreground WebFetch batch; then run exactly: scripts/hooks/agent-stall-hooks.sh ack {} {id}",
            dir.display()
        ));
    }
    out
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    judge(event, session, &Limits::read())
}

// PROCESS: AGENT_STALL_REPORTED.stall_reported
pub(crate) fn judge(event: &Event, session: &Session, l: &Limits) -> Vec<Answer> {
    let transcript = field(&event.input, "transcript_path");
    if transcript.is_empty() {
        return Vec::new();
    }
    let dir = PathBuf::from(format!(
        "{}/subagents",
        transcript.strip_suffix(".jsonl").unwrap_or(transcript)
    ));
    let lines = report(&dir, l, Look::Share(next_turn(&dir)), None).join("\n");
    if lines.is_empty() {
        return Vec::new();
    }
    log::fire(
        "agent-stall",
        "reminded",
        &lines,
        "stalled-agent",
        &event.input,
        session,
    );
    vec![Answer::Print(format!("agent-stall: {lines}"))]
}

// PROCESS: AGENT_STALL_REPORTED.watched_midturn
fn watch(dir: &Path, l: &Limits) {
    let mut seen = HashSet::new();
    let mut done = 0;
    while l.ticks.is_none_or(|t| done < t) {
        for line in report(dir, l, Look::All, Some(&mut seen)) {
            println!("{line}");
        }
        std::thread::sleep(Duration::from_secs_f64(l.tick));
        done += 1;
    }
}

// `--agent-stall check <dir>`, `watch <dir>`, `pending <dir>` (one id per line for every agent still awaiting a reply) and
// `ack <dir> <id>` (the session has handled this stall: never report it again).
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let say = |stdout: String, code: i32| Reply {
        stdout,
        stderr: String::new(),
        code,
    };
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    let dir = Path::new(arg(1));
    let l = Limits::read();
    let block = |lines: Vec<String>| lines.into_iter().map(|x| x + "\n").collect::<String>();
    match (arg(0), arg(1).is_empty()) {
        ("check", false) => say(block(report(dir, &l, Look::All, None)), 0),
        // PROCESS: AGENT_STALL_REPORTED.pending_listed
        ("pending", false) => {
            let waiting = scan(dir, 0, u64::MAX, Look::All).into_iter().filter(|s| s.kind == WAITING).map(|s| s.id).collect();
            say(block(waiting), 0)
        }
        // PROCESS: AGENT_STALL_REPORTED.ack_ends_it
        ("ack", false) if !arg(2).is_empty() => {
            let marks = dir.join("../stall-ack");
            let made = std::fs::create_dir_all(&marks).and_then(|()| File::create(marks.join(arg(2))).map(|_| ()));
            say(String::new(), i32::from(made.is_err()))
        }
        ("watch", false) => {
            watch(dir, &l);
            say(String::new(), 0)
        }
        _ => Reply {
            stdout: String::new(),
            stderr: "usage: l7r-guard --agent-stall check <dir> | watch <dir> | pending <dir> | ack <dir> <id>\n".to_owned(),
            code: 2,
        },
    }
}

#[cfg(test)]
mod tests;
