// `set-down-hooks`: a feature is worked until it is set down, so that no session stops with its tasks half done. Where the
// feature of the clone's last `make task-start` has an open box, nothing that the session or the lane's runner started is still
// running and no `make set-down` came since, the session is told to go on or to set it down. A turn that ends on a question is no
// way out.
//
// The block is said by the background idle check (`idle.rs`) and not at the Stop, which would hold the session at each of its
// waits. It is not said for a feature or a task that a ruling holds. A read error says nothing to the session and is recorded,
// because a check that spoke on every error would wake the session after each of its turns.
//
// The readings - the waits, the holds, the active test and the policy's class pick - are the queue's
// (`karo_queue::builder_queue::readings`), and this crate stands above the queue, so that an edit here rebuilds none of the
// queue's dependents.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Value};

use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event, Guard};
use karo_os::listed::start_in_hook;
use karo_os::log::{self, Entry};
use karo_os::session::Session;
use karo_os::tool::ask;
use karo_project::listed::{read, TASKS};
use karo_queue::builder_queue::memo::Scope;
use karo_queue::builder_queue::parked;
use karo_queue::builder_queue::readings::{
    active, holds, instant, landings, now, open_boxes, policy_pick, rows, waits_on, Lands,
};

// The guard.
pub const GUARD: Guard = Guard {
    name: "set-down-hooks",
    // SessionStart alone, because a compaction forgets a block that was said once (`once::forget`). The block itself is the idle
    // check's.
    events: &["SessionStart"],
    matcher: "*",
    decide,
};

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// A launch is read from the tool's own record and never from its text: a notice's words reach the transcript quoted, and a quote
// read as a launch would keep the guard silent. A workflow's launch has a shape of its own. A SendMessage resume is a launch too,
// by the `resumedAgentId` of its result, which stands unescaped only in the tool's own record. A Monitor's launch is a result
// that opens `{"taskId": ..., "timeoutMs": ...}`; no other kind of result was found to open with `taskId`.
static LAUNCHED: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r#"(?:"(?:backgroundTaskId|agentId|resumedAgentId)"|"status":\s*"async_launched",\s*"taskId"|"toolUseResult":\s*\{\s*"taskId"):\s*"([A-Za-z0-9]+)""#,
    )
});
// The opening of a tool result, and whether it says `completed`. A foreground agent's result is its end: it opens
// `"status":"completed"` and carries the finished agent's `agentId` after its prompt, and no notice ever follows it, so read as a
// launch the agent would run for good. An id inside a result that opens so is therefore an end.
static RESULT: LazyLock<Regex> =
    LazyLock::new(|| re(r#""toolUseResult":\s*\{(\s*"status":\s*"completed")?"#));
static NOTIFIED: LazyLock<Regex> = LazyLock::new(|| re(r"<task-id>([A-Za-z0-9]+)</task-id>"));
// A task ended with TaskStop sends no notification, so its stop is its end.
static STOPPED: LazyLock<Regex> = LazyLock::new(|| {
    re(r#""name":\s*"TaskStop",\s*"input":\s*\{[^}]*?"(?:task_id|shell_id)":\s*"([A-Za-z0-9]+)""#)
});
// The end of a turn in an agent's own transcript: the record's own key, unescaped, on the record of its text block. Each block of
// a message is a record of its own, and that of its thinking carries `end_turn` too and may be written well before the text.
static TURN_END: LazyLock<Regex> = LazyLock::new(|| re(r#""stop_reason":\s*"end_turn""#));
static TEXT_BLOCK: LazyLock<Regex> = LazyLock::new(|| re(r#""type":\s*"text""#));
// How the summary of an interim notice ends: the agent stopped with background work of its own still running and will notify
// again, so the notice ends nothing.
const INTERIM: &str = "is waiting on its own background work";
// A request blob repeats the history sent to the model, so its copy of an old notice would end an agent resumed since. Over a
// dozen transcripts no task-id was named in a blob alone, so nothing is lost by not reading its line.
const BLOB: &[u8] = br#"{"type":"api-request-blob""#;

// What a record says of an id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Said {
    // Launched or resumed.
    Launched,
    // An interim notice: the agent waits on its own background work.
    Interim,
    // A final notice, a stop, or the result of a foreground agent.
    Ended,
}

fn put<'a>(pattern: &Regex, said: Said, line: &'a str, into: &mut Vec<(usize, Said, &'a str)>) {
    into.extend(
        pattern
            .captures_iter(line)
            .map_while(Result::ok)
            .filter_map(|m| m.get(1))
            .map(|g| (g.start(), said, g.as_str())),
    );
}

// Whether a notice's own text - from its id to the next notice or its close - holds an interim summary.
fn interim(body: &str) -> bool {
    body.split_once("<summary>")
        .and_then(|(_, rest)| rest.split_once("</summary>"))
        .is_some_and(|(summary, _)| summary.ends_with(INTERIM))
}

// A line's events in their order. One record can hold several notices, an interim one and its final one together.
fn events(line: &str) -> Vec<(usize, Said, &str)> {
    let mut out = Vec::new();
    put(&LAUNCHED, Said::Launched, line, &mut out);
    if !out.is_empty() {
        let results: Vec<(usize, bool)> = RESULT
            .captures_iter(line)
            .map_while(Result::ok)
            .filter_map(|c| Some((c.get(0)?.start(), c.get(1).is_some())))
            .collect();
        for event in &mut out {
            let done = results
                .iter()
                .rev()
                .find(|(at, _)| *at < event.0)
                .is_some_and(|(_, done)| *done);
            if done {
                event.1 = Said::Ended;
            }
        }
    }
    put(&STOPPED, Said::Ended, line, &mut out);
    let notices: Vec<_> = NOTIFIED
        .captures_iter(line)
        .map_while(Result::ok)
        .filter_map(|m| Some((m.get(0)?.start(), m.get(1)?)))
        .collect();
    for (k, (_, id)) in notices.iter().enumerate() {
        let to = notices.get(k + 1).map_or(line.len(), |next| next.0);
        let body = &line[id.end()..to];
        let body = body
            .split_once("</task-notification>")
            .map_or(body, |(own, _)| own);
        let said = if interim(body) {
            Said::Interim
        } else {
            Said::Ended
        };
        out.push((id.start(), said, id.as_str()));
    }
    out.sort_by_key(|e| e.0);
    out
}

use last_words::{read_in_order, Read};

// Whether an agent whose last word is an interim notice still runs. Its own transcript (`<dir>/agent-<id>.jsonl`, `dir` the
// session's `subagents` directory) must show work of its own running, or an interim sub-agent that runs by this same rule, or
// that it was woken since its last turn's end. With no transcript it is not running. `known` holds each agent's answer, and one
// still being asked reads as not running, so that a cycle ends.
// PROCESS: SESSION_SET_DOWN_CHECKED.running_read_in_order
fn awake(dir: &Path, id: &str, known: &mut HashMap<String, bool>) -> std::io::Result<bool> {
    if let Some(&is) = known.get(id) {
        return Ok(is);
    }
    known.insert(id.to_owned(), false);
    let file = dir.join(format!("agent-{id}.jsonl"));
    if !file.is_file() {
        return Ok(false);
    }
    let read = read_in_order(&file, id)?;
    let mut is = read.woken || read.ids.values().any(|s| *s == Said::Launched);
    for (sub, _) in read.ids.iter().filter(|(_, s)| **s == Said::Interim) {
        is = is || awake(dir, sub, known)?;
    }
    known.insert(id.to_owned(), is);
    Ok(is)
}

// The ids still running. An id launched or resumed after its last final notice runs. One whose last word is an interim notice
// runs while its own transcript says so ([`awake`]), and that is read only when nothing else plainly runs. The notice alone does
// not show it: some such agents never notify again, and taking them as running for good would keep the guard silent.
//
// The transcript is folded a line at a time and never held whole, because it can reach hundreds of megabytes.
// PROCESS: SESSION_SET_DOWN_CHECKED.running_read_in_order
fn running(path: &Path) -> std::io::Result<HashSet<String>> {
    let (ids, _) = last_words::kept_read(path, |read| read.ids.clone())?;
    let (live, waiting): (Vec<_>, Vec<_>) = ids
        .into_iter()
        .partition(|(_, said)| *said == Said::Launched);
    if !live.is_empty() {
        return Ok(live.into_iter().map(|(id, _)| id).collect());
    }
    let dir = path.with_extension("").join("subagents");
    let mut known = HashMap::new();
    let mut out = HashSet::new();
    for (id, _) in waiting {
        if awake(&dir, &id, &mut known)? {
            out.insert(id);
        }
    }
    Ok(out)
}

// Whether one agent still runs, by the reading of [`running`], for `finished_run_hooks`: a run that a still-running builder
// started is the builder's to wait on. An id that the transcript never names runs by its dispatcher's reading ([`alive`]).
//
// # Errors
// The transcript, or an agent's own, cannot be read.
// PROCESS: `LIVE_RUN_NOT_ABANDONED.starter_waits`
pub fn still_running(path: &Path, id: &str) -> std::io::Result<bool> {
    last_words::still_running(path, id).map(|(is, _)| is)
}

// How far up its dispatchers an agent is followed. A CONVENTION: a session's builders dispatch checks, which dispatch none, so
// two hops reach every agent seen, and four leave room.
// PROCESS: `LIVE_RUN_NOT_ABANDONED.starter_waits`
const HOPS: usize = 4;

// Whether agent `id` runs, one that another agent dispatched included. An id that the session's transcript never names was
// launched from an agent's own transcript. It runs while the agent that dispatched it (the `parentAgentId` of its meta) runs and
// that agent's transcript reads it as running, by the rule of [`runs`]. Without this, a run started by a builder's sub-agent
// would read as a stopped builder's, and the coordinator's turn would be refused over it.
// PROCESS: `LIVE_RUN_NOT_ABANDONED.starter_waits`
fn alive(
    read: &Read,
    dir: &Path,
    id: &str,
    known: &mut HashMap<String, bool>,
    hops: usize,
) -> std::io::Result<bool> {
    if read.ids.contains_key(id) {
        return runs(read, dir, id, known);
    }
    let Some(parent) = karo_event_log::agents::parent_of(dir, id) else {
        return Ok(false);
    };
    let own = dir.join(format!("agent-{parent}.jsonl"));
    if hops == 0 || !own.is_file() || !alive(read, dir, &parent, known, hops - 1)? {
        return Ok(false);
    }
    runs(&read_in_order(&own, &parent)?, dir, id, known)
}

// The rule of [`still_running`] for one id over a reading already made: launched or resumed, or interim and [`awake`].
fn runs(
    read: &Read,
    dir: &Path,
    id: &str,
    known: &mut HashMap<String, bool>,
) -> std::io::Result<bool> {
    match read.ids.get(id) {
        Some(Said::Launched) => Ok(true),
        Some(Said::Interim) => awake(dir, id, known),
        _ => Ok(false),
    }
}

// The brief of each agent that the session's transcript `path` reads as running, by [`running`]: its description and its prompt
// (`builders::brief_text`). A running id with neither, as a background shell, gives a blank one. The owed list, among others,
// reads the briefs, to pass over an item that a running agent is already at work on.
//
// # Errors
// The transcript, or an agent's own, cannot be read.
pub fn running_briefs(path: &Path) -> std::io::Result<Vec<String>> {
    let dir = subagents(path);
    let ids = running(path)?;
    Ok(ids
        .iter()
        .map(|id| builders::brief_text(&dir, id))
        .collect())
}

// [`running_briefs`] of the agents started within `age`, by when their meta was written, which is at their start; one with no meta is none.
//
// # Errors
// As [`running_briefs`].
pub fn young_briefs(path: &Path, age: std::time::Duration) -> std::io::Result<Vec<String>> {
    let dir = subagents(path);
    let young = |id: &&String| {
        std::fs::metadata(dir.join(format!("agent-{id}.meta.json")))
            .and_then(|m| m.modified())
            .is_ok_and(|at| at.elapsed().map_or(true, |t| t < age))
    };
    let ids = running(path)?;
    let ids = ids.iter().filter(young);
    Ok(ids.map(|id| builders::brief_text(&dir, id)).collect())
}

// The session's `subagents` directory, beside its transcript.
fn subagents(path: &Path) -> PathBuf {
    path.with_extension("").join("subagents")
}

// The refusal, or None to let the turn end. An Err is a read error, which lets it end too. `listed_idle` says that the Stop's own
// `background_tasks`, the harness's list of what it runs, was given and empty, so the transcript is not asked what runs.
// PROCESS: SESSION_SET_DOWN_CHECKED.open_work_told
// PROCESS: SESSION_SET_DOWN_CHECKED.held_unnamed
// PROCESS: SESSION_SET_DOWN_CHECKED.waiting_unnamed
// PROCESS: SESSION_SET_DOWN_CHECKED.runner_counted
pub(crate) fn verdict(
    root: &Path,
    transcript: &str,
    listed_idle: bool,
) -> Result<Option<String>, String> {
    let Some((git_dir, feature, since)) = idle::last_start(root)? else {
        return Ok(None);
    };
    let (feature, since) = (feature.as_str(), since.as_str());
    let downs = rows(&git_dir.join("set-downs.jsonl"))?;
    let boxes = active(root, &downs, feature, since, false)?;
    // a ruling that holds new work lets the session wait, and so does one that holds every open task by name: a held task is
    // never named as the next, though another task's wait still reads it as open
    let named = holds::named(root, feature);
    let free: Vec<&(String, String)> = boxes.iter().filter(|(id, _)| !named.contains(id)).collect();
    if free.is_empty() || holds::held(root, feature).is_some() {
        return Ok(None);
    }
    // a builder that the lane's runner started is in no list of the session's, and it counts as running
    if runner_builds(&git_dir) {
        return Ok(None);
    }
    // the transcript is read last because it is the costly read. Something running is waited on, since its end wakes the session.
    // An empty list from the harness is taken at its word
    let path = Path::new(transcript);
    if !listed_idle && path.is_file() && !running(path).map_err(|e| e.to_string())?.is_empty() {
        return Ok(None);
    }
    let number = |f: &str| f.split('-').next().unwrap_or(f).to_owned();
    // PROCESS: SESSION_SET_DOWN_CHECKED.parked_unnamed
    // only tasks that the project has wait are left: stopping before them is what its ruling asks, `make set-down` takes it, and none of
    // them is named as the next
    let _memo = Scope::begin(); // the project is asked once for this block and the policy's pick
    let waits = parked::of(root);
    if free.iter().all(|(_, t)| waits.why(t).is_some()) {
        return Ok(Some(format!(
            "BLOCKED: feature {feature} has {} open task(s), and the project has every one wait - do not start one; stop and set it down, which its ruling lets through: make set-down F={} WHY=\"every open task waits by the project's ruling\"\n\n{}",
            boxes.len(),
            number(feature),
            ruling(root, feature, &free)
        )));
    }
    // the next task named is the scheduling policy's pick, where work of a class it puts first can start in any feature, else the
    // feature's own first box that can
    let mut lands = Lands::new();
    // a pick that cannot be read is said and never passed over in silence
    let picked = policy_pick(&git_dir, feature);
    let unread = picked.as_ref().err().map_or_else(String::new, |e| {
        format!("the scheduling policy's pick could not be read: {e}; ")
    });
    // each next task is named with its start command, and where none can start the set-down stands alone. The pick's reason is
    // left out, since it changes nothing the reader does
    let num = number(feature);
    let start = format!("make task-start F={num}");
    let next = match picked.ok().flatten() {
        Some(p) => {
            let of = if p.feature == feature {
                String::new()
            } else {
                format!(" of {}", p.feature)
            };
            let short: String = p.title.chars().take(80).collect();
            let (tasks, key) = (p.tasks.join(","), p.key);
            Some(format!(
                "{tasks} {short}{of}: make task-start F={key} T={tasks}"
            ))
        }
        // PROCESS: SESSION_SET_DOWN_CHECKED.parked_unnamed
        // the first task that can start. A read error of its wait counts as no wait, and a task the project has wait is never named
        None => free
            .iter()
            .filter(|(_, t)| waits.why(t).is_none())
            .find(|(id, t)| {
                !matches!(
                    waits_on(root, feature, &boxes, (id, t), &mut lands),
                    Ok(Some(_))
                )
            })
            .map(|(id, t)| format!("{id} {t:.80}: {start} T={id}")),
    };
    let set_down = format!("make set-down F={num} WHY=\"<why it stops here>\"");
    let ask = next.map_or_else(
        || format!("{unread}none can start yet, each waiting on a day or a landing - set it down: {set_down}"),
        |n| format!("start the next ({unread}{n}), or set it down: {set_down}"),
    );
    let n = boxes.len();
    Ok(Some(format!(
        "BLOCKED: feature {feature} has {n} open task(s) and nothing is running - {ask}"
    )))
}

// Why the project has every task of `open` wait, as its `all-wait` words it; each task's own reason where that gives no answer.
fn ruling(root: &Path, feature: &str, open: &[&(String, String)]) -> String {
    let tasks = open.iter().map(|(id, t)| json!({"id": id, "text": t}));
    let input = json!({"feature": feature, "tasks": tasks.collect::<Vec<_>>()}).to_string();
    let list = read(root, TASKS).unwrap_or_default();
    let one = list.iter().find(|l| l.name == "all-wait");
    let said = one.and_then(|l| start_in_hook(root, l, &input).ok());
    if let Some(said) = said.filter(|s| s.ok() && !s.out.is_empty()) {
        return said.out;
    }
    let waits = parked::of(root);
    let each = open.iter();
    let each = each.filter_map(|(id, t)| Some(format!("{id}: {}", waits.why(t)?)));
    each.collect::<Vec<_>>().join("\n")
}

// The tree a turn's feature is read in: `seam` where one is given, else the session's clone, else the work tree `cwd` stands in.
fn root_of(event: &Event, session: &Session, seam: Option<String>) -> Option<PathBuf> {
    let named = seam
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| session.clone_dir().map(Path::to_path_buf));
    if let Some(dir) = named.filter(|d| d.is_dir()) {
        return Some(dir);
    }
    let cwd = Some(field(&event.input, "cwd"))
        .filter(|c| !c.is_empty())
        .unwrap_or(".");
    let said = ask(
        Path::new("."),
        "git",
        &["-C", cwd, "rev-parse", "--show-toplevel"],
        "",
    );
    said.ok().then(|| PathBuf::from(said.out.trim()))
}

// PROCESS: SESSION_SET_DOWN_CHECKED.said_once
// PROCESS: SESSION_SET_DOWN_CHECKED.read_error_passes
pub(crate) fn judge(event: &Event, session: &Session, seam: Option<String>) -> Vec<Answer> {
    let Some(root) = root_of(event, session, seam) else {
        return Vec::new();
    };
    // where the blocks already said are kept, so that an unchanged one is not said again
    let said = karo_base::once::file(&karo_text::layout::common_git_dir(&root), &event.input);
    // a compaction may drop a block from the session's context, so after one, a clear or a resume, the next check says it in
    // full. A SessionStart itself refuses nothing
    if event.name == "SessionStart" {
        karo_base::once::forget(said.as_deref(), field(&event.input, "source"));
        return Vec::new();
    }
    let transcript = field(&event.input, "transcript_path");
    let read_error = |why: String, detail: &str| {
        let _ = log::write(&Entry {
            guard: "set-down",
            event: "error",
            detail,
            rule: "read-error",
            context: Some(Value::String(why)),
            input: &event.input,
            session_name: &session.name(),
        });
        Vec::new()
    };
    // the open-task block is said once while its text is unchanged: a repeat would only wake a session that heard it and chose to
    // wait
    let listed_idle = event
        .input
        .get("background_tasks")
        .and_then(Value::as_array)
        .is_some_and(Vec::is_empty);
    let got = verdict(&root, transcript, listed_idle);
    if !matches!(got, Ok(Some(_))) {
        karo_base::once::clear(said.as_deref(), "set-down");
    }
    match got {
        Ok(None) => Vec::new(),
        Err(why) => read_error(why, "stop"),
        Ok(Some(text)) => {
            if karo_base::once::repeat(said.as_deref(), "set-down", &text, now() / 1_000_000)
                .is_some()
            {
                log::fire(
                    "set-down",
                    "permitted",
                    "idle, unchanged: said before",
                    "said-once",
                    &event.input,
                    session,
                );
                return Vec::new();
            }
            log::fire(
                "set-down",
                "blocked",
                "idle",
                "not-set-down",
                &event.input,
                session,
            );
            vec![Answer::Refuse(text)]
        }
    }
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    // read through `karo_text::env`, so that a test reads its own environment and never a session's export
    judge(event, session, karo_text::env::opt("SET_DOWN_ROOT"))
}

mod builders;
mod idle;
mod last_words;
mod stalls;
use builders::runner_builds;
pub use idle::{idle_check, idle_check_after, idle_check_with, status, Procs};
use karo_event_log::agents::builder_brief;

#[cfg(test)]
mod tests;
