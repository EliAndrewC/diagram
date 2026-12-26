// The idle check: the set-down block said from the background, because at the Stop itself it would hold the session at each of
// its waits.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::Value;

use super::{judge, rows, stalls};
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event};
use l7r_os::session::Session;
use l7r_os::tool::ask;

// The clone's git common directory with the feature and time of its last `make task-start`, or None where it has none. An Err
// where git cannot name the directory or the start log cannot be read.
pub(super) fn last_start(root: &Path) -> Result<Option<(PathBuf, String, String)>, String> {
    let at = root.to_string_lossy();
    let said = ask(
        Path::new("/"),
        "git",
        &[
            "-C",
            &at,
            "rev-parse",
            "--path-format=absolute",
            "--git-common-dir",
        ],
        "",
    );
    if !said.ok() {
        return Err(said.err);
    }
    let git_dir = PathBuf::from(said.out.trim());
    let starts = rows(&git_dir.join("task-starts.jsonl"))?;
    Ok(starts.last().map(|last| {
        let (feature, since) = (field(last, "feature"), field(last, "utc"));
        (git_dir.clone(), feature.to_owned(), since.to_owned())
    }))
}

// How long the idle check waits after a Stop before it looks again, in seconds: `L7R_IDLE_CHECK_SECS`, a GUESS of 300. It and
// [`WAIT_SECS`], with 60 s for the reads, must fit in the hook entry's `timeout` in `.claude/settings.json` (2,760 s).
// PROCESS: SESSION_SET_DOWN_CHECKED.idle_check_says
pub(super) const IDLE_SECS: u64 = 300;

// The variable Claude Code sets on every hook's process to say how the session was started, and its value for a headless `claude
// -p`. An interactive session's value is `cli`, and `-p` sets its own over one inherited.
pub(super) const ENTRYPOINT: &str = "CLAUDE_CODE_ENTRYPOINT";
const HEADLESS: &str = "sdk-cli";

// A Monitor's own cap, in seconds, after which the harness ends the watch: the result of every launch seen carries `"timeoutMs":
// 1800000`.
const MONITOR_SECS: u64 = 1_800;

// How long past [`IDLE_SECS`] the idle check may go on looking, in seconds: `L7R_IDLE_WAIT_SECS`, a Monitor's cap and the silence
// bound after it. Within it a builder that goes quiet as the session's last Stop is written crosses the bound, and so does one
// whose watch runs to the Monitor's cap and ends unheard, and no later Stop need arm another check. Live work that outlasts even
// this is handed on ([`watched`]) by one short wake, whose Stop arms the next check.
// PROCESS: AGENT_STALL_REPORTED.looks_outlast_a_watch
pub(super) const WAIT_SECS: u64 = MONITOR_SECS + stalls::STALL_SECS;

// How often the idle check looks again while a builder's live work runs on, in seconds: `L7R_IDLE_RECHECK_SECS`, a GUESS of 60.
// It has to look, because the end of a background shell reaches only the builder that started it. A minute's lateness is little
// beside the 600 s bound.
// PROCESS: AGENT_STALL_REPORTED.looks_outlast_a_watch
const RECHECK_SECS: u64 = 60;

// What the idle check asks of the process table, which `finished_run_hooks` answers from `/proc`. [`idle_check`] asks nothing of
// it and keeps the Stop's list as given. The clock is asked here too, so that a test's table can step one of its own and wait
// none of the check's seconds.
pub trait Procs {
    // The time now, by which the budget of the wait is held.
    fn now(&self) -> Instant {
        Instant::now()
    }
    // Waits `time` before the next look.
    fn sleep(&self, time: Duration) {
        std::thread::sleep(time);
    }
    // Each background task of `session` that some live process writes, with the pids of those processes; None where the table
    // cannot be read. The task's `<session>/tasks/<id>.output` is then on the process's stdout or stderr, which the harness's
    // shell holds for its whole run.
    fn writers(&self, session: &str) -> Option<HashMap<String, Vec<u32>>>;
    // Each waiter on a dead producer, as `stale_waiters` of `finished_run_hooks` finds them for the Stop: its pid and the file it
    // watches.
    fn stale(&self) -> Vec<(u32, String)>;
    // The live processes whose command line holds `fragment`. It finds a Monitor's, whose stream is a pipe and holds no file: the
    // harness runs its command as `eval '<command>'`, its quotes rewritten.
    fn running(&self, fragment: &str) -> Vec<u32>;
}

// The process table left unread.
pub(super) struct Blind;

impl Procs for Blind {
    fn writers(&self, _: &str) -> Option<HashMap<String, Vec<u32>>> {
        None
    }
    fn stale(&self) -> Vec<(u32, String)> {
        Vec::new()
    }
    fn running(&self, _: &str) -> Vec<u32> {
        Vec::new()
    }
}

// The longest run of a command's text with no quote or backslash, the part the harness's `eval '...'` keeps as written; None where
// it is shorter than [`FRAGMENT`] characters, too short to tell one command from another.
fn fragment(command: &str) -> Option<&str> {
    command
        .split(['\'', '"', '\\'])
        .map(str::trim)
        .max_by_key(|f| f.len())
        .filter(|f| f.len() >= FRAGMENT)
}

// How long a fragment of a command must be to name its process. A CONVENTION: a shorter one, such as `sleep 60`, would name many.
const FRAGMENT: usize = 12;

// The idle check, `l7r-guard --idle-check`: gives the words to say, or None. Claude Code runs it at the Stop with `asyncRewake`,
// in the background, waking the session only on exit 2 with the check's stderr as a reminder. That is how it can stay silent: a
// cron always submits a prompt, and a `Notification` hook cannot speak to the session.
//
// It is silent at once for the stop of a sub-agent, of a session the lane's runner started and of a headless `claude -p`. Else it
// waits [`IDLE_SECS`] and is silent where the session's transcript gained a turn since, for that turn's Stop arms the next check.
//
// Where the Stop gave its `background_tasks`, it then does three things:
//
// - It reads the list again ([`reread`]). A shell that no process writes any more has ended, and one that waits on a dead
//   producer is named.
// - It names a stalled builder (`stalls`), once while its notice is unchanged and through any hold. While one may still cross the
//   bound it looks again, until [`WAIT_SECS`].
// - It says no more where the list still names something running, since the end of that wakes the session and the next Stop arms
//   a check of its own.
//
// Otherwise it says the set-down block, once while its text is unchanged, unless a set-down or a ruling holds the work.
//
// This form leaves the process table unread; [`idle_check_with`] reads it, and [`idle_check_after`] asks another reading first.
#[must_use]
pub fn idle_check(input: &Value) -> Option<String> {
    idle_check_with(input, &Blind)
}

// [`idle_check`], the process table read through `procs`.
// PROCESS: SESSION_SET_DOWN_CHECKED.idle_check_says
// PROCESS: SESSION_SET_DOWN_CHECKED.active_silent
// PROCESS: SESSION_SET_DOWN_CHECKED.coordinator_only
#[must_use]
pub fn idle_check_with(input: &Value, procs: &dyn Procs) -> Option<String> {
    idle_check_after(input, procs, &|_| None)
}

// [`idle_check_with`], where `first` reads the Stop's input before the wait and its words, where it has any, are the answer: a reading
// too slow for the Stop itself. It runs once the transcript's length is taken, so a turn that begins while it reads silences the
// idle check as one begun in the wait does, and its seconds are part of the wait.
// PROCESS: SESSION_SET_DOWN_CHECKED.idle_check_says
// PROCESS: SESSION_SET_DOWN_CHECKED.active_silent
// PROCESS: SESSION_SET_DOWN_CHECKED.coordinator_only
#[must_use]
pub fn idle_check_after(
    input: &Value,
    procs: &dyn Procs,
    first: &dyn Fn(&Value) -> Option<String>,
) -> Option<String> {
    // a subagent, or a session the lane's runner started, is no coordinator, so its Stop wakes nobody
    if !field(input, "agent_id").is_empty() || l7r_lane_facts::agent::headless_here() {
        return None;
    }
    // a headless `claude -p` ends with its turn, so nothing is left to wake, and its process would stay up for the whole wait
    if l7r_text::env::opt(ENTRYPOINT).as_deref() == Some(HEADLESS) {
        return None;
    }
    let listed: Option<Vec<Value>> = input
        .get("background_tasks")
        .and_then(Value::as_array)
        .cloned();
    let transcript = Path::new(field(input, "transcript_path"));
    let start = std::fs::metadata(transcript).map_or(0, |m| m.len());
    let mut event = Event {
        name: "Stop".to_owned(),
        input: input.clone(),
    };
    let session = Session::from_input(input);
    if let (Some(listed), Some(root)) = (
        &listed,
        super::root_of(&event, &session, l7r_text::env::opt("SET_DOWN_ROOT")),
    ) {
        keep_list(&root, field(input, "session_id"), listed);
    }
    let began = Instant::now();
    if let Some(said) = first(input) {
        return Some(said);
    }
    let secs = secs_of("L7R_IDLE_CHECK_SECS", IDLE_SECS).saturating_sub(began.elapsed().as_secs());
    if secs > 0 {
        procs.sleep(Duration::from_secs(secs));
    }
    if turned_since(transcript, start) {
        return None;
    }
    if let Some(listed) = listed {
        let now = match watched(&event, &session, (transcript, start), &listed, procs) {
            Watched::Turned => return None,
            Watched::Said(text) => return Some(text),
            Watched::Quiet(now) => now,
        };
        if !now.is_empty() {
            return None;
        }
        event.input["background_tasks"] = Value::Array(now);
    }
    // a Stop's answer is its refusal or none (`judge`)
    match judge(&event, &session, l7r_text::env::opt("SET_DOWN_ROOT")).pop() {
        Some(Answer::Refuse(text)) => Some(text),
        _ => None,
    }
}

// Where the list of the session's last Stop is kept for [`status`]: `<git common dir>/idle-listed/<session>.json`.
fn kept_list(root: &Path, session: &str) -> PathBuf {
    l7r_text::layout::common_git_dir(root)
        .join("idle-listed")
        .join(format!("{session}.json"))
}

// Keeps the Stop's list for [`status`], with its time. A session with no id keeps none. A write that fails is passed over, since
// the probe then only reads an older list, or none.
fn keep_list(root: &Path, session: &str, listed: &[Value]) {
    if session.is_empty() {
        return;
    }
    let file = kept_list(root, session);
    let _ = file.parent().map(std::fs::create_dir_all);
    let kept = serde_json::json!({"at": super::now() / 1_000_000, "background_tasks": listed});
    let _ = l7r_os::file_swap::put(&file, kept.to_string().as_bytes());
}

// The status probe, `make builder-status`: the state of each builder comes from here and never from its last message. It says
// which builders of open tasks are working and which are stalled, names any other builder whose transcript moved within the
// bound, and names each waiter on a dead producer. It reads as the idle check does, from the list of the session's last Stop
// (kept by [`idle_check_with`]), read again now ([`reread`]). Nothing is marked as said. `input` names the transcript, the
// session and the clone.
// PROCESS: AGENT_STALL_REPORTED.status_on_ask
#[must_use]
pub fn status(input: &Value, procs: &dyn Procs) -> String {
    let event = Event {
        name: "Stop".to_owned(),
        input: input.clone(),
    };
    let session = Session::from_input(input);
    let Some(root) = super::root_of(&event, &session, l7r_text::env::opt("SET_DOWN_ROOT")) else {
        return "builder-status: no clone to read the open tasks from".to_owned();
    };
    let sid = field(input, "session_id");
    let Some(kept) = std::fs::read_to_string(kept_list(&root, sid))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
    else {
        return format!("builder-status: session {sid} has no Stop list kept yet (the idle check keeps one at each Stop)");
    };
    let listed = kept["background_tasks"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let (now_listed, waiters) = reread(&listed, sid, procs);
    let live: HashSet<String> = now_listed
        .iter()
        .map(|r| field(r, "id").to_owned())
        .collect();
    let bound = secs_of("L7R_STALL_SECS", stalls::STALL_SECS);
    let found = stalls::stalled(
        Path::new(field(input, "transcript_path")),
        &root,
        &live,
        Duration::from_secs(bound),
    );
    let mut lines = vec![format!(
        "builder-status: the Stop list of {} UTC, re-read now; stalled = silent over {bound} s, nothing live.",
        l7r_base::once::hhmm(kept["at"].as_i64().unwrap_or(0))
    )];
    lines.extend(found.working);
    lines.extend(found.stalls.iter().map(stalls::Stall::line));
    lines.extend(waiters.iter().map(Waiter::line));
    // every other builder whose own transcript moved within the bound is live too, whatever its task reads as. Left unnamed, one
    // whose task is already ticked, as a repair's is, would look gone, and a second builder could be sent into its tree
    let named = |id: &str| {
        let head = format!("- {id} ");
        lines.iter().any(|l| l.starts_with(&head))
    };
    let others: Vec<String> = l7r_lane_facts::builder_brief::live::live(
        &super::subagents(Path::new(field(input, "transcript_path"))),
        Duration::from_secs(bound),
        std::time::SystemTime::now(),
    )
    .iter()
    .filter(|l| !named(&l.id))
    .map(|l| format!("{} (no open task read as in progress).", l.line()))
    .collect();
    lines.extend(others);
    if lines.len() == 1 {
        lines.push("No builder of an open task reads as running.".to_owned());
    }
    lines.join("\n")
}

// The seconds of a knob: `name` from the environment, else `default`.
fn secs_of(name: &str, default: u64) -> u64 {
    l7r_text::env::opt(name)
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(default)
}

// A listed shell that waits on a dead producer: a page session's runner that dies never writes `ALL DONE`, so the wait for that
// line spins for good.
// PROCESS: `WAIT_BOUNDED_BY_PRODUCER.dead_waiter_reported`
struct Waiter {
    id: String,
    pid: u32,
    file: String,
}

impl Waiter {
    fn line(&self) -> String {
        format!(
            "- task {} (pid {}) waits on {}, which nothing writes any more: read what it holds, then TaskStop {}.",
            self.id, self.pid, self.file, self.id
        )
    }
}

// The Stop's list as it stands now, since the Stop read it before the wait. A `shell` or `monitor` entry has ended where no live
// process writes it and none runs by its command line. One whose process waits on a dead producer is no live work but a
// [`Waiter`].
//
// Every other entry is kept as the Stop listed it, which errs toward silence: a sub-agent (its turn's end is a notice to the
// session, which silences the check), a shell whose command is too short to tell, and any entry where the table cannot be read.
// PROCESS: SESSION_SET_DOWN_CHECKED.active_silent
fn reread(listed: &[Value], session: &str, procs: &dyn Procs) -> (Vec<Value>, Vec<Waiter>) {
    let Some(held) = procs.writers(session) else {
        return (listed.to_vec(), Vec::new());
    };
    let stale = procs.stale();
    let mut waiters = Vec::new();
    let mut kept = Vec::new();
    for entry in listed {
        let id = field(entry, "id");
        if !matches!(field(entry, "type"), "shell" | "monitor") {
            kept.push(entry.clone());
            continue;
        }
        // a Monitor is listed as a `shell` too, but its stream is a pipe, so it is read by its command line. A command too short
        // to tell keeps the entry
        let pids = match held.get(id) {
            Some(pids) => pids.clone(),
            None => match fragment(field(entry, "command")) {
                None => {
                    kept.push(entry.clone());
                    continue;
                }
                Some(text) => procs.running(text),
            },
        };
        if pids.is_empty() {
            continue; // ended
        }
        match stale.iter().find(|(p, _)| pids.contains(p)) {
            Some((pid, file)) => waiters.push(Waiter {
                id: id.to_owned(),
                pid: *pid,
                file: file.clone(),
            }),
            None => kept.push(entry.clone()),
        }
    }
    (kept, waiters)
}

// What [`watched`] ended on.
enum Watched {
    // The session took a turn while it waited.
    Turned,
    // The notice to say.
    Said(String),
    // Nothing to name: the list as it stands now.
    Quiet(Vec<Value>),
}

// Names the stalled builders and the waiters on a dead producer. Each is said once while its line is unchanged, under a key of
// its own in the session's said-once record (`once`), so that one that stalled long ago is not said again beside a new one.
//
// The list is read again ([`reread`]) at each look. While a builder still within the bound (`L7R_STALL_SECS`, else
// [`stalls::STALL_SECS`]) may cross it, or a builder's live work may end, it looks again, at the crossing or after each
// [`RECHECK_SECS`], until [`WAIT_SECS`] have passed: when the builder is the last thing running, no later Stop arms another
// check. A turn of the session's own silences it.
// PROCESS: AGENT_STALL_REPORTED.stalled_builder_named
// PROCESS: AGENT_STALL_REPORTED.looks_outlast_a_watch
fn watched(
    event: &Event,
    session: &Session,
    (transcript, start): (&Path, u64),
    listed: &[Value],
    procs: &dyn Procs,
) -> Watched {
    let who = field(&event.input, "session_id");
    let Some(root) = super::root_of(event, session, l7r_text::env::opt("SET_DOWN_ROOT")) else {
        return Watched::Quiet(reread(listed, who, procs).0);
    };
    let bound = secs_of("L7R_STALL_SECS", stalls::STALL_SECS);
    let bound_for = Duration::from_secs(bound);
    let recheck = Duration::from_secs(secs_of("L7R_IDLE_RECHECK_SECS", RECHECK_SECS));
    let deadline = procs.now() + Duration::from_secs(secs_of("L7R_IDLE_WAIT_SECS", WAIT_SECS));
    let said = l7r_base::once::file(&l7r_text::layout::common_git_dir(&root), &event.input);
    loop {
        let (now_listed, waiters) = reread(listed, who, procs);
        let live: HashSet<String> = now_listed
            .iter()
            .map(|r| field(r, "id").to_owned())
            .collect();
        let found = stalls::stalled(transcript, &root, &live, bound_for);
        let now = super::now() / 1_000_000;
        let fresh = |pairs: Vec<(String, String)>| -> Vec<String> {
            pairs
                .into_iter()
                .filter(|(key, line)| {
                    l7r_base::once::repeat(said.as_deref(), key, line, now).is_none()
                })
                .map(|(_, line)| line)
                .collect()
        };
        let waiting = fresh(
            waiters
                .iter()
                .map(|w| (format!("waiter {}", w.id), w.line()))
                .collect(),
        );
        let stalled = fresh(
            found
                .stalls
                .iter()
                .map(|s| (format!("stalled {}", s.id), s.line()))
                .collect(),
        );
        if let Some(text) = notice(&waiting, &stalled, bound) {
            l7r_os::log::fire(
                "set-down",
                "reminded",
                "idle: stalled agent",
                "stalled-agent",
                &event.input,
                session,
            );
            return Watched::Said(text);
        }
        let next = [
            found.soonest.map(|left| left + Duration::from_secs(1)),
            found.watched.then_some(recheck),
        ]
        .into_iter()
        .flatten()
        .min();
        let Some(next) = next.filter(|n| procs.now() + *n <= deadline) else {
            // Live work that outlasts the wait is handed on. The check can wake the session only by its own exit, within the
            // hook's `timeout`, so a builder still at work at the deadline would be named only at a later Stop, and with none,
            // never. This one short wake makes a Stop, which arms the next check. It is said every time, since each is a check of
            // its own and no repeat
            if found.watched {
                l7r_os::log::fire(
                    "set-down",
                    "reminded",
                    "idle: handed on",
                    "idle-handed-on",
                    &event.input,
                    session,
                );
                return Watched::Said(handed_on(&found.working));
            }
            return Watched::Quiet(now_listed);
        };
        procs.sleep(next);
        if turned_since(transcript, start) {
            return Watched::Turned;
        }
    }
}

// The notice that hands work on: the builders still at work when the idle check's wait ran out, each by its status line.
fn handed_on(working: &[String]) -> String {
    let names: Vec<&str> = working
        .iter()
        .map(|l| {
            l.split_once(": working")
                .map_or(l.as_str(), |(name, _)| name)
        })
        .collect();
    format!(
        "IDLE CHECK: {} builder(s) still working past its wait. End the turn; the next Stop re-arms the check.\n{}",
        working.len(),
        names.join("\n")
    )
}

// The notice: the section of its waiters, then that of its stalled builders. None where both are empty.
fn notice(waiting: &[String], stalled: &[String], bound: u64) -> Option<String> {
    let mut parts = Vec::new();
    if !waiting.is_empty() {
        parts.push(format!(
            "A WAITER IS SPINNING ON A DEAD PRODUCER - {} will never finish:\n{}",
            waiting.len(),
            waiting.join("\n")
        ));
    }
    if !stalled.is_empty() {
        parts.push(format!(
            "STALLED: {} builder(s) read as running have no live work (transcripts silent >{bound} s), so no notice will wake them:\n{}",
            stalled.len(),
            stalled.join("\n")
        ));
    }
    (!parts.is_empty()).then(|| parts.join("\n"))
}

// Whether the transcript gained a prompt, a notice or a reply past byte `start`: a record whose own `type` is `user` or
// `assistant`. The harness writes `system` records of a turn's end after its Stop hooks, and those are none.
// PROCESS: SESSION_SET_DOWN_CHECKED.active_silent
pub(super) fn turned_since(transcript: &Path, start: u64) -> bool {
    use std::io::{Read as _, Seek as _, SeekFrom};
    let Ok(mut file) = File::open(transcript) else {
        return false;
    };
    let mut tail = String::new();
    if file.seek(SeekFrom::Start(start)).is_err() || file.read_to_string(&mut tail).is_err() {
        return false;
    }
    tail.lines().any(|line| {
        serde_json::from_str::<Value>(line)
            .is_ok_and(|r| matches!(field(&r, "type"), "user" | "assistant"))
    })
}
