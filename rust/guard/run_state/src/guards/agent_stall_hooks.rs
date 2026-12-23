// `agent-stall-hooks` (feature 143; ported from the shell of the same name, feature 449 T015): A BACKGROUND SUBAGENT THAT HAS SILENTLY
// STALLED IS REPORTED, NEVER ASSUMED RUNNING. A `source-reader` hit a bad TLS certificate and the harness sent no completion
// notification; the session assumed it was still running for ten hours, until the GM asked (2026-08-28). A stall's shape: a subagent
// transcript whose LAST record is a `user` record (a `tool_result` waiting for the next turn) and whose mtime has not moved for
// `AGENT_STALE_S`; a finished agent ends on an `assistant` record. The harness gives no other liveness signal.
//
// Plan T015's decisions: (a) every mode ported, `prompt` the guard and the rest [`cli`]; (b) `scripts/hooks/agent-stall-hooks.sh`
// stays as a forwarder, because a session runs the `ack` these messages print by hand; (c) `AGENT_WATCH_TICKS` ends a watch in a test.

use std::collections::HashSet;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde_json::Value;

use l7r_base::log;
use l7r_base::session::Session;
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event, Guard, Reply};

// The guard.
pub const GUARD: Guard = Guard {
    name: "agent-stall-hooks",
    events: &["UserPromptSubmit"],
    matcher: "*",
    decide,
};

// How long a transcript must stand still, how old one may be and still count, and the watch's pace.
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

    // The limits from the environment, through `l7r_base::env` (a test's own, feature 451 T32).
    fn read() -> Self {
        Self::from_env(&l7r_base::env::opt)
    }
}

// The first read back from a transcript's end: two of the median last line (2.1 KB, 477 T303's count).
// PROCESS: GUESS - a knob: a short last record in one read, a long one in a few doubling reads.
const FIRST_STEP: u64 = 4_096;
// The largest read back from a transcript's end, the fixed step before 477 T303.
// PROCESS: GUESS - a knob: a long last record in few reads, little memory a read.
const MAX_STEP: u64 = 65_536;

// A transcript's last JSON record, read back from its end until that line is whole; `None` when unreadable.
pub(crate) fn last_record(path: &Path) -> Option<Value> {
    serde_json::from_slice(&last_line(path)?.0).ok()
}

// A file's last non-empty line and the bytes read from its end to find it: a first step of [`FIRST_STEP`], each later one twice
// the last, up to [`MAX_STEP`] (477 T303: the 470 transcripts a prompt read on the coordinator, 2026-12-09, ended on lines of 2.1
// KB at the median and 26.6 KB at most, and a fixed 64 KiB step read 30 MB a prompt).
// GUARD_EDIT_OK: 477 T303 - the same last record read in fewer bytes, no decision changed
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

// The `type` of a transcript's last record.
fn last_type(path: &Path) -> Option<String> {
    let doc = last_record(path)?;
    doc.get("type")
        .and_then(Value::as_str)
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
}

// One transcript no older than `recent`: its id, its age, and the `type` of its last record, read only when `age >= stale` and
// the file has moved since it was last read ([`kept`]).
// PROCESS: AGENT_STALL_REPORTED.stall_shape
fn scan(dir: &Path, stale: u64, recent: u64) -> Vec<(String, u64, String)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    // only the transcripts, each stat'd through its directory entry - an fstatat on the listing's own descriptor, not the path walked
    // again (477 T303: 6,203 transcripts of 12,407 entries in the coordinator's session, 2026-12-09)
    let mut files: Vec<(String, std::fs::DirEntry)> = entries
        .filter_map(Result::ok)
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let id = name
                .strip_prefix("agent-")?
                .strip_suffix(".jsonl")?
                .to_owned();
            Some((id, e))
        })
        .collect();
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let now = SystemTime::now();
    let old = known(dir);
    let mut new = Known::new();
    let mut out = Vec::new();
    for (id, entry) in files {
        let meta = entry.metadata().ok();
        let at = meta.as_ref().and_then(|m| m.modified().ok());
        let age = at
            .and_then(|at| now.duration_since(at).ok())
            .map_or(0, |d| d.as_secs());
        if age > recent {
            continue;
        }
        let kind = if age >= stale {
            let moved = at.zip(meta.as_ref()).map(|(t, m)| stamp(t, m.len()));
            kept(&old, &mut new, &id, moved, &entry.path())
        } else {
            "-".to_owned()
        };
        out.push((id.clone(), age, kind));
    }
    if new != old {
        let tmp = known_path(dir).with_extension(format!("{}", std::process::id()));
        let _ = std::fs::write(&tmp, Value::Object(new).to_string())
            .and_then(|()| std::fs::rename(&tmp, known_path(dir)));
    }
    out
}

// Each stale transcript's last `type` as it was read, by id: `[modified (ns since the epoch), size, type]`. WHY (501 T20): every
// prompt read the last record of every stale transcript of two days again (263 on the coordinator, 2026-12-21), though a stale
// transcript does not move; slow rows of 1.0-5.3 s at a load of 30-119 on 22 cores.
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

// A stale transcript's last `type`: `old`'s where its time and size are the same, else read from the file; kept in `new` either way.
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
fn report(dir: &Path, l: &Limits, mut seen: Option<&mut HashSet<String>>) -> Vec<String> {
    let mut out = Vec::new();
    for (id, age, kind) in scan(dir, l.stale, l.recent) {
        if dir.join("../stall-ack").join(&id).exists() {
            continue;
        }
        if age < l.stale {
            if let Some(s) = seen.as_deref_mut() {
                s.remove(&id);
            }
            continue;
        }
        if kind != "user" || seen.as_deref_mut().is_some_and(|s| !s.insert(id.clone())) {
            continue;
        }
        // the exact command, the directory this scans already in it: acking with the tasks directory the task-notification names
        // created a marker nothing reads, and the stall came back at every prompt (feature 166, measured 2026-08-30)
        out.push(format!(
            "STALLED {id}: transcript unchanged for {age}s, last record a tool_result with no reply - stop it (TaskStop) and relaunch its \
batch, or read the rest yourself in a NEW background agent; never in a foreground WebFetch batch; then run exactly: \
scripts/hooks/agent-stall-hooks.sh ack {} {id}",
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
    let lines = report(&dir, l, None).join("\n");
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
    vec![Answer::Print(format!(
        "agent-stall: {lines}\nagent-stall: a stalled reader is not \"still running\" - act on it now (scripts/hooks/agent-stall-hooks.sh)."
    ))]
}

// PROCESS: AGENT_STALL_REPORTED.watched_midturn
fn watch(dir: &Path, l: &Limits) {
    let mut seen = HashSet::new();
    let mut done = 0;
    while l.ticks.is_none_or(|t| done < t) {
        for line in report(dir, l, Some(&mut seen)) {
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
        ("check", false) => say(block(report(dir, &l, None)), 0),
        // PROCESS: AGENT_STALL_REPORTED.pending_listed
        ("pending", false) => {
            let waiting = scan(dir, 0, u64::MAX).into_iter().filter(|(_, _, kind)| kind == "user").map(|(id, _, _)| id).collect();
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
