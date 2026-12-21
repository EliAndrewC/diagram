// `set-down-hooks` (feature 385 T70; ported from the shell of the same name and `lib/hm_setdown.py`, feature 449 T049): A FEATURE IS WORKED UNTIL
// IT IS SET DOWN (the GM, 2026-10-18: "stopping with tasks partially done is a constant problem with the Opus line of models"). At a turn's end,
// for the clone's last `make task-start`: an open box, nothing the session or the lane's runner started still running, no `make set-down` since - refused. A turn ending
// on a question is no way out (the plan review, 2026-10-19). A read error lets the turn end, recorded: a Stop guard that fails closed can hold a
// session. Since 451 T183 the block is said by the background idle check (`idle.rs`), never a Stop that waits on running work, nor
// for a feature or a task a ruling holds (`holds.rs`); nothing names a free builder slot while builders run (T183's MODE 4, D10).
// Its readings - the waits, the holds, the active test and the policy's class pick - are the queue's (499 T90,
// `l7r_queue::builder_queue::readings`), so the guard is its own crate above the queue and its edits rebuild none of the queue's
// dependents.
// GUARD_EDIT_OK: 499 T90 - the guard parted from its readings, which moved down into the queue

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use l7r_base::log::{self, Entry};
use l7r_base::session::Session;
use l7r_base::state::field;
use l7r_base::tool::ask;
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_queue::builder_queue::readings::{
    active, holds, instant, landings, now, open_boxes, policy_pick, rows, waits_on, Lands,
};

// The guard.
pub const GUARD: Guard = Guard {
    name: "set-down-hooks",
    // SessionStart: a compaction forgets what was said in one line (451 T171, `once::forget`). A Stop is no longer decided here: its
    // block is the idle check's (451 T183), and nothing names a free builder slot while a builder runs (T183's MODE 4, D10)
    events: &["SessionStart"],
    matcher: "*",
    decide,
};

fn re(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// A launch is the tool's own record, never its text (2026-10-28): the notice's words reach the transcript quoted, and each quote read as a launch
// kept the guard silent. A workflow's launch is its own shape (2026-11-01). A SendMessage resume is a launch (451 T65: a resumed builder
// read as finished, its turn refused as "nothing is running"): its result's `resumedAgentId`, unescaped in the tool's own record alone.
// A Monitor's launch is its result opening `{"taskId": ..., "timeoutMs": ...}` (451 T193: T184's builder's watch `bx5gtybg3` read as no
// work; the only result opening `taskId` in the transcripts of 2026-11-22 and 23, 214 of them, measured 2026-11-23).
static LAUNCHED: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r#"(?:"(?:backgroundTaskId|agentId|resumedAgentId)"|"status":\s*"async_launched",\s*"taskId"|"toolUseResult":\s*\{\s*"taskId"):\s*"([A-Za-z0-9]+)""#,
    )
});
// A FOREGROUND AGENT'S RESULT IS ITS END (449 T268): a synchronous Agent call's `toolUseResult` opens `"status":"completed"` and carries
// the finished agent's `agentId` after its prompt, and no notice ever follows it, so read as a launch it ran for good - the Stop hook of
// T197 G2's check session read 28 ids running where 1 was (27 foreground results, 2 notices, measured 2026-11-22 over its transcript
// `e4a31b0e-...jsonl`); over 12 of the clone's transcripts the result's status was `async_launched` 3,387 times and `completed` 89.
// Each tool result's opening is matched, and an id inside one that opens `completed` is an end.
static RESULT: LazyLock<Regex> =
    LazyLock::new(|| re(r#""toolUseResult":\s*\{(\s*"status":\s*"completed")?"#));
static NOTIFIED: LazyLock<Regex> = LazyLock::new(|| re(r"<task-id>([A-Za-z0-9]+)</task-id>"));
// A task ended with TaskStop sends no notification, so its stop is its end (2026-10-28).
static STOPPED: LazyLock<Regex> = LazyLock::new(|| {
    re(r#""name":\s*"TaskStop",\s*"input":\s*\{[^}]*?"(?:task_id|shell_id)":\s*"([A-Za-z0-9]+)""#)
});
// A turn's end in an agent's own transcript (451 T65): the record's own key, unescaped, on its text block's record - each block of a
// message is a record of its own, its thinking's carrying `end_turn` too, written first (an agent's at 21:27:45 and its text 19 s later,
// measured 2026-11-21 in `agent-a4e93c6a157b06302.jsonl`).
static TURN_END: LazyLock<Regex> = LazyLock::new(|| re(r#""stop_reason":\s*"end_turn""#));
static TEXT_BLOCK: LazyLock<Regex> = LazyLock::new(|| re(r#""type":\s*"text""#));
// An interim notice's summary ends so (451 T65; read 2026-11-21 from a session's transcript, its note "the same task-id notifies again
// if it does; the result below may be interim"): the agent stopped with background work of its own running, so the notice ends nothing.
const INTERIM: &str = "is waiting on its own background work";
// A request blob re-emits the history sent to the model (451 T65), so its copy of an old notice would end an agent resumed since; no
// task-id of 6,636 in 12 transcripts is named in a blob alone (measured 2026-11-21), so a blob's line is not read.
const BLOB: &[u8] = br#"{"type":"api-request-blob""#;

// What a record says of an id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Said {
    // Launched or resumed.
    Launched,
    // An interim notice: the agent waits on its own background work.
    Interim,
    // A final notice, or a stop.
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

// A line's events in their order: a record can hold several notices, an interim one and its final one together.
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

// the in-order reading (451 T65) and its record live beside the reading from the end, each id's word taken at its record's own time
// GUARD_EDIT_OK: 477 T299 - a notice delivered after a resume ends nothing the resume started
use last_words::{read_in_order, Read};

// Whether an agent whose last word is an interim notice still runs (451 T65): its own transcript (`<dir>/agent-<id>.jsonl`, the
// session's `subagents` directory) holds work of its own running - or an interim sub-agent that does - or it was woken since its last
// turn's end. No transcript, not running, as before T65. `known` holds each agent's answer, one on the way reading as not running, so a
// cycle ends.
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

// The ids still running, a line at a time: a transcript reached 206 MB on 2026-10-26, and read whole this guard grew past 1.2 GB at each
// turn's end. Read in order (451 T65): an id launched or resumed after its last final notice runs; one whose last word is an interim
// notice runs while its own transcript says so ([`awake`]), read only when nothing else plainly runs. Taken literally, an interim
// notice never ending anything kept 8 of a session's 58 interim agents running for good - they never notified again - and the guard
// silent from its line 2,132 of 50,891 on (measured 2026-11-21, a replay of `c6fd72d1-...jsonl`).
fn running(path: &Path) -> std::io::Result<HashSet<String>> {
    // GUARD_EDIT_OK: 477 T373 - a slow guard: the same in-order reading, kept by the transcript's growth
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

// Whether one agent still runs by [`running`]'s reading of the session's transcript, for `finished_run_hooks` (451 T85: a run a
// still-running builder started is the builder's to wait on): launched or resumed since its last final notice, or its last word an
// interim notice and its own transcript [`awake`]. An id the transcript never names runs by its dispatcher's reading ([`alive`]).
//
// # Errors
// The transcript, or an agent's own, cannot be read.
// PROCESS: `LIVE_RUN_NOT_ABANDONED.starter_waits`
pub fn still_running(path: &Path, id: &str) -> std::io::Result<bool> {
    last_words::still_running(path, id).map(|(is, _)| is)
}

// How far up its dispatchers an agent is followed (a CONVENTION: the session's builders dispatch checks, which dispatch none, so
// two hops is every agent seen; four leaves room).
// PROCESS: `LIVE_RUN_NOT_ABANDONED.starter_waits`
const HOPS: usize = 4;

// A BUILDER'S OWN SUB-AGENT RUNS WHILE ITS DISPATCHER DOES (451 T171): an id the session's transcript never names - it was launched
// from an agent's own transcript - runs while the agent that dispatched it (its meta's `parentAgentId`) runs and that agent's own
// transcript reads it as running, by [`runs`]' rule. WHY: a run a builder's sub-agent started was read as a stopped builder's and the
// coordinator's turn refused over it (T85's rule asked the session's transcript alone, which names no sub-agent's launch).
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
    let Some(parent) = l7r_event_log::agents::parent_of(dir, id) else {
        return Ok(false);
    };
    let own = dir.join(format!("agent-{parent}.jsonl"));
    if hops == 0 || !own.is_file() || !alive(read, dir, &parent, known, hops - 1)? {
        return Ok(false);
    }
    runs(&read_in_order(&own, &parent)?, dir, id, known)
}

// [`still_running`]'s rule for one id over a reading already made: launched or resumed, or interim and [`awake`].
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

// GUARD_EDIT_OK: feature 468 T142 - the owed list's Stop passes a due item a running agent's brief names
// The brief of each agent the session's transcript `path` reads as running ([`running`]'s reading): its description and its prompt
// (`builders::brief_text`), a bare line for a running id with neither (a background shell). The owed list's in-flight pass reads it
// (468 T142).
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

// The session's `subagents` directory, beside its transcript.
fn subagents(path: &Path) -> PathBuf {
    path.with_extension("").join("subagents")
}

// None to let the turn end, else the refusal; an Err is a read error, which lets it end too.
// `listed_idle`: the Stop's own `background_tasks` (the harness's list of what it runs, 451 T183) was given and empty, so the
// transcript's reading of what runs is not asked.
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
    // A RULING THAT HOLDS NEW WORK lets the session wait (451 T183, `holds`), and so does one that holds every open task by name
    // (T183's MODE 4, D6): a held task is never named, though a wait still reads it as open
    let named = holds::named(root, feature);
    let free: Vec<&(String, String)> = boxes.iter().filter(|(id, _)| !named.contains(id)).collect();
    if free.is_empty() || holds::held(root, feature).is_some() {
        return Ok(None);
    }
    // GUARD_EDIT_OK: feature 494 T46 - fixing a guard that holds correct work: the runner's live builders count as running
    if runner_builds(&git_dir) {
        return Ok(None);
    }
    // the transcript last: the costly read (206 MB on 2026-10-26), where the status line is one small file. Something running is
    // waited on, its end waking the session (451 T183); the harness's own empty list of what runs is taken at its word
    let path = Path::new(transcript);
    if !listed_idle && path.is_file() && !running(path).map_err(|e| e.to_string())?.is_empty() {
        return Ok(None);
    }
    let number = |f: &str| f.split('-').next().unwrap_or(f).to_owned();
    // ONLY PARKED STAGES LEFT (449 T244): the stop the GM asked for, which `make set-down` takes; never one of them named as the next
    if free
        .iter()
        .all(|(_, t)| l7r_tree_walk::parked::held_task(root, &git_dir, t).is_some())
    {
        return Ok(Some(format!(
            "BLOCKED: feature {feature} has {} open task(s), every one a parked hamlet stage the GM stops before (feature 449 T244) - do not start one; stop and set it down, which this ruling lets through: make set-down F={} WHY=\"the parked stages wait for the GM, 2026-11-21\"\n\n{}",
            boxes.len(),
            number(feature),
            l7r_tree_walk::parked::RULING
        )));
    }
    // THE SCHEDULING POLICY'S CLASS PICK FIRST (461 T104, FR-011; 451 FR-013 its performance class): the next named is the policy's
    // pick where class work of any feature can start, else the feature's own first box that can
    let mut lands = Lands::new();
    // a pick that cannot be read is said, never passed over in silence (the plan review of 461 T104, round 1)
    let picked = policy_pick(&git_dir, feature);
    let unread = picked.as_ref().err().map_or_else(String::new, |e| {
        format!("the scheduling policy's pick could not be read: {e}; ")
    });
    // GUARD_EDIT_OK: 477 T129 - message-check's 4 FAILs: each next named with its start command, a set-down alone where none can
    // start; the pick's reason and the history tags left out, which change nothing the reader does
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
        // the first task that can start (451 T102), a wait's read error counted as none, a parked stage's never (449 T244)
        None => free
            .iter()
            .filter(|(_, t)| l7r_tree_walk::parked::held_task(root, &git_dir, t).is_none())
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

// The tree a turn's feature is read in: the seam, else the session's clone, else the work tree `cwd` stands in.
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

pub(crate) fn judge(event: &Event, session: &Session, seam: Option<String>) -> Vec<Answer> {
    let Some(root) = root_of(event, session, seam) else {
        return Vec::new();
    };
    // AN UNCHANGED REFUSAL IS SAID ONCE (451 T171): in full, then in one line until it changes or a Stop passes without it
    let said = l7r_base::once::file(&l7r_base::layout::common_git_dir(&root), &event.input);
    // A COMPACTION FORGETS WHAT WAS SAID (451 T171): a SessionStart refuses nothing; after a compaction, a clear or a resume, the next
    // Stop says the block in full
    if event.name == "SessionStart" {
        l7r_base::once::forget(said.as_deref(), field(&event.input, "source"));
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
    // THE IDLE CHECK (451 T183, [`idle_check`]): the open-task block, said once while its text is unchanged - a repeat would only wake
    // a session that already heard it and chose to wait
    let listed_idle = event
        .input
        .get("background_tasks")
        .and_then(Value::as_array)
        .is_some_and(Vec::is_empty);
    let got = verdict(&root, transcript, listed_idle);
    if !matches!(got, Ok(Some(_))) {
        l7r_base::once::clear(said.as_deref(), "set-down");
    }
    match got {
        Ok(None) => Vec::new(),
        Err(why) => read_error(why, "stop"),
        Ok(Some(text)) => {
            if l7r_base::once::repeat(said.as_deref(), "set-down", &text, now() / 1_000_000)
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
    // `l7r_base::env`: a test reads its own environment, never a session's export (feature 451 T32)
    judge(event, session, l7r_base::env::opt("SET_DOWN_ROOT"))
}

mod builders;
mod idle;
mod last_words;
mod stalls;
// the agent readers moved to the event log's crate (497 T93): `l7r_event_log::agents`; the waits, holds and set-down readings, with
// the policy's class pick, to the queue's (499 T90): `l7r_queue::builder_queue::readings`
use builders::runner_builds;
pub use idle::{idle_check, idle_check_with, status, Procs};
use l7r_event_log::agents::builder_brief;

#[cfg(test)]
mod tests;
