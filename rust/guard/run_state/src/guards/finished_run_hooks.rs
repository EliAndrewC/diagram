// `finished-run-hooks`: a run that has finished cannot be reported as still going. Three rules:
// - A finished run that the session was not told about is said at its next prompt or turn end, and marked told only where the line
//   reaches it: at a Stop that is this guard's refusal or added context, since a line printed there reaches no model.
// - A turn may not close over a gate, test or check run (`runs::VERDICT_RUNS`) that is still going and that nothing will wake the
//   session for. It is refused once for each root make, and a second attempt closes the turn. That second attempt is the way out, since a Stop payload carries no
//   command that could hold an escape.
// - A waiter whose producer is dead is reported once at a turn's end, where no make run of the tree is still going.
//
// [`cli`] holds the modes run by hand and through `scripts/hooks/finished-run-hooks.sh`, which `karo-gate reviews prereq` asks for
// the live runs.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use memchr::memmem;
use serde_json::{json, Value};

use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event, Guard, OnPass, Reply};
use karo_os::log;
use karo_os::session::Session;

mod background;
mod recorded;
pub mod runs;

use runs::{Procs, Root, Starter, Status};

pub const GUARD: Guard = Guard {
    name: "finished-run-hooks",
    // SessionStart: after a compaction the next refusal is said in full again (`once::forget`)
    // the end of a call: a background make is noted at its launch, to be said once it has ended, and a call that writes over a noted
    // run's log is marked on it
    events: &[
        "UserPromptSubmit",
        "Stop",
        "SessionStart",
        "PostToolUse",
        "PostToolUseFailure",
    ],
    matcher: "*",
    decide,
};

// What one decision reads.
pub(crate) struct Ctx {
    pub procs: Procs,
    pub tree: PathBuf,
    pub now: i64,
    // The working directory, for a payload that names none.
    pub pwd: String,
}

impl Ctx {
    fn real() -> Self {
        Self {
            procs: Procs {
                root: PathBuf::from("/proc"),
                mine: std::process::id(),
            },
            // `karo_text::env`, where a test sets its own: a test of the real process table must run its own tree's
            // `writer-alive.sh`, since the main checkout's, its guard stale, would start a build that outlives the test run
            tree: karo_text::env::opt("KARO_GUARD_TREE")
                .map_or_else(|| PathBuf::from("/karo"), karo_base::kept_tree::files),
            now: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0)),
            pwd: std::env::current_dir()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
        }
    }
}

// The idle check's process table: which of a session's background shells still run, and which wait on a dead producer. The idle
// check reads it to look at the Stop's list again after its wait (`set_down_hooks::idle_check_with`).
impl karo_set_down::guards::set_down_hooks::Procs for Ctx {
    fn writers(&self, session: &str) -> Option<HashMap<String, Vec<u32>>> {
        let pids = self.procs.pids();
        if pids.is_empty() {
            return None;
        }
        let mut out: HashMap<String, Vec<u32>> = HashMap::new();
        for p in pids {
            for fd in ["fd/1", "fd/2"] {
                let Some(link) = self.procs.link(p, fd) else {
                    continue;
                };
                let dir = link.parent().unwrap_or(&link);
                let ours = link.extension().is_some_and(|e| e == "output")
                    && dir.file_name().is_some_and(|n| n == "tasks")
                    && dir
                        .parent()
                        .and_then(Path::file_name)
                        .is_some_and(|n| n == session);
                if let (true, Some(id)) = (ours, link.file_stem()) {
                    let held = out.entry(id.to_string_lossy().into_owned()).or_default();
                    if !held.contains(&p) {
                        held.push(p);
                    }
                }
            }
        }
        Some(out)
    }

    fn running(&self, fragment: &str) -> Vec<u32> {
        self.procs.running(fragment)
    }

    // PROCESS: `WAIT_BOUNDED_BY_PRODUCER.dead_waiter_reported`
    fn stale(&self) -> Vec<(u32, String)> {
        self.procs
            .stale_waiters(&self.tree, None)
            .iter()
            .filter_map(|l| {
                let (pid, file) = l.split_once(' ')?;
                Some((pid.parse().ok()?, file.to_owned()))
            })
            .collect()
    }
}

// The process table the idle check reads.
#[must_use]
pub fn idle_procs() -> impl karo_set_down::guards::set_down_hooks::Procs {
    Ctx::real()
}

// A duration as a message says it.
pub(crate) fn human(secs: i64) -> String {
    if secs < 90 {
        format!("{secs}s")
    } else if secs < 5400 {
        format!("{} min", secs / 60)
    } else {
        format!("{} h", secs / 3600)
    }
}

// The finished runs the session has not been told of: their lines, and what [`told`] does once those lines reach the session.
#[derive(Debug, PartialEq)]
pub(crate) struct Report {
    pub line: String,
    // The runs as a refusal over a live run says them: each another run, since both may be of one target.
    pub beside: String,
    pub mark: Value,
}

// One finished run, as a report says it and as a refusal does.
struct Said {
    line: String,
    beside: String,
}

// Marks a report told: each file its marks name written, or removed where a mark holds no text. A background run's note is written over
// with a truncate ([`background::is_note`]), any other mark swapped.
pub(crate) fn told(mark: &Value) {
    let one = std::slice::from_ref(mark);
    for m in mark.as_array().map_or(one, Vec::as_slice) {
        let file = field(m, "file");
        let _ = m["text"].as_str().map_or_else(
            || std::fs::remove_file(file),
            |text| {
                let at = Path::new(file);
                if background::is_note(at) {
                    std::fs::write(at, text)
                } else {
                    karo_os::file_swap::put(at, text.as_bytes())
                }
            },
        );
    }
}

// The finished runs the session has not been told about, newest first, since a long list shows its first few, or nothing: the runs
// the tree's gate recorded, then its background makes that have ended (`background`). It marks nothing: only the caller knows
// whether the line reaches the session, and a run marked told by a line nobody read is never said. `me` is the session asking, None
// for a mode run by hand, which asks for every session's.
// PROCESS: FINISHED_RUN_REPORTED.told_once
// PROCESS: FINISHED_RUN_REPORTED.own_tree_run
// PROCESS: GUARD_MESSAGE_TERSE.list_capped
pub(crate) fn report(clone: &Path, me: Option<&str>, c: &Ctx) -> Option<Report> {
    let (mut said, ended, mut marks) = recorded::report(clone, c.now);
    let (more, notes) = background::report(clone, (me, &ended), c);
    said.extend(more);
    marks.extend(notes);
    let listed = |of: fn(&Said) -> &String| {
        let lines: Vec<String> = said.iter().map(of).cloned().collect();
        karo_base::listed::capped_kept(&lines, "", &common_of(clone))
    };
    (!said.is_empty()).then(|| Report {
        line: listed(|s| &s.line),
        beside: listed(|s| &s.beside),
        mark: Value::Array(marks),
    })
}

// The working tree a directory stands in.
fn clone_of(dir: &str) -> Option<PathBuf> {
    runs::owner(Path::new(dir)).filter(|_| Path::new(dir).is_dir())
}

// The git common directory of the tree a run is judged in, from the layout resolver: the clone's own `.git`, or the main checkout's
// from a tree under `.worktrees/`, whose `.git` is a file. `tree` holds a `.git` (`clone_of`), so the resolver's walk stops at it.
// Where that file names no `gitdir:`, the answer is the `.git` itself.
fn common_of(tree: &Path) -> PathBuf {
    karo_text::layout::common_dir(tree).unwrap_or_else(|| tree.join(".git"))
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    judge(event, session, &Ctx::real())
}

pub(crate) fn judge(event: &Event, session: &Session, c: &Ctx) -> Vec<Answer> {
    let cwd = Some(field(&event.input, "cwd"))
        .filter(|s| !s.is_empty())
        .unwrap_or(&c.pwd)
        .to_owned();
    let Some(clone) = clone_of(&cwd) else {
        return Vec::new();
    };
    if event.name.starts_with("PostToolUse") {
        background::note(&clone, &event.input, Path::new(&cwd), c);
        return Vec::new();
    }
    // a SessionStart reports nothing; after a compaction, a clear or a resume the next refusal is said in full, since the session
    // may no longer hold what was said
    if event.name == "SessionStart" {
        let git_dir = common_of(&clone);
        let said = karo_base::once::file(&git_dir, &event.input);
        karo_base::once::forget(said.as_deref(), field(&event.input, "source"));
        return Vec::new();
    }
    let stop = event.name == "Stop";
    let fire = |kind: &str, detail: &str, rule: &str| {
        log::fire("finished-run", kind, detail, rule, &event.input, session);
    };
    let finished = report(&clone, Some(field(&event.input, "session_id")), c);
    if stop {
        let transcript = Path::new(field(&event.input, "transcript_path"));
        let me = field(&event.input, "session_id");
        // an unchanged refusal is said in full once, then in one line until it changes or a Stop passes without it
        let said = karo_base::once::file(&common_of(&clone), &event.input);
        // a run that will wake the session asks nothing of it: its pass is recorded and never said, since the line would ride on
        // every other hook's block
        // PROCESS: `LIVE_RUN_NOT_ABANDONED.pass_silent`
        let mut waits = Vec::new();
        let Some(refusal) = hold(&clone, c, (transcript, me), &mut waits, &fire) else {
            karo_base::once::clear(said.as_deref(), "finished-run");
            return at_the_end(&clone, c, finished, &fire);
        };
        let mut words = karo_base::once::say(said.as_deref(), "finished-run", &refusal, c.now);
        // every refusal reaches the session, so the finished run rides on this one and is told; it stands outside the text said
        // once, whose repeat is one line
        // PROCESS: FINISHED_RUN_REPORTED.told_once
        if let Some(r) = finished {
            fire("reminded", &r.line, "finished-not-running");
            told(&r.mark);
            words = format!("{words}\n{}", r.beside);
        }
        return vec![Answer::Refuse(words)];
    }
    // PROCESS: FINISHED_RUN_REPORTED.told_once
    finished.map_or_else(Vec::new, |r| {
        fire("reminded", &r.line, "finished-not-running");
        vec![Answer::Print(r.line), once_passed(r.mark)]
    })
}

// A mark written once the call has passed every guard: a refusal or a hold by another drops this guard's line.
fn once_passed(mark: Value) -> Answer {
    Answer::OnPass(OnPass {
        apply: told,
        with: mark,
    })
}

// What a turn's end that nothing refuses says, as added context, the one channel there that the model reads. It keeps the turn going
// for the session to act on, so each run and each waiter is said once: said at every Stop, it would never let the turn end.
fn at_the_end(
    clone: &Path,
    c: &Ctx,
    finished: Option<Report>,
    fire: &dyn Fn(&str, &str, &str),
) -> Vec<Answer> {
    let (mut lines, mut marks) = (Vec::new(), Vec::new());
    // PROCESS: FINISHED_RUN_REPORTED.told_once
    // PROCESS: FINISHED_RUN_REPORTED.report_only
    if let Some(r) = finished {
        fire("reminded", &r.line, "finished-not-running");
        lines.push(r.line);
        marks.push(once_passed(r.mark));
    }
    if let Some((line, mark)) = dead_waiters(clone, c) {
        fire("reminded", &line, "waiter-on-a-dead-producer");
        lines.push(line);
        marks.push(once_passed(mark));
    }
    if !lines.is_empty() {
        marks.insert(0, Answer::Notice(lines.join("\n")));
    }
    marks
}

// The tree's waiters whose producer is dead and which no turn's end has named yet; none while a make run of the tree is going.
// PROCESS: `WAIT_BOUNDED_BY_PRODUCER.dead_waiter_reported`
fn dead_waiters(clone: &Path, c: &Ctx) -> Option<(String, Value)> {
    if !c.procs.live_runs(clone).is_empty() {
        return None;
    }
    let file = karo_event_log::guards::event_log_hooks::own_git_dir(clone).join("dead-waiter.told");
    let stale = c.procs.stale_waiters(&c.tree, Some(clone));
    if stale.is_empty() {
        let _ = std::fs::remove_file(&file);
        return None;
    }
    let earlier = std::fs::read_to_string(&file).unwrap_or_default();
    let new: Vec<&String> = stale
        .iter()
        .filter(|s| !earlier.lines().any(|e| e == s.as_str()))
        .collect();
    (!new.is_empty()).then(|| {
        let named: String = new.iter().map(|s| format!("  pid {s}\n")).collect();
        let pids: Vec<&str> = new.iter().filter_map(|s| s.split(' ').next()).collect();
        (
            format!(
                "A WAITER IS SPINNING ON A DEAD PRODUCER (nothing writes its file any more):\n{named}Read what the file DOES have, then: kill {}",
                pids.join(" ")
            ),
            json!({"file": file, "text": stale.join("\n")}),
        )
    })
}

// The task id a run's output names: the harness's shell writes `<tmp>/<project>/<session>/tasks/<id>.output`.
fn task_id(output: &str) -> Option<&str> {
    let path = Path::new(output);
    (path.parent()?.file_name()? == "tasks")
        .then(|| path.file_name()?.to_str()?.strip_suffix(".output"))
        .flatten()
}

// How long before a run's output was made a log may last have been written and still be read for its launch. The launch line comes
// after the output, so this covers only a file time's coarse grain.
// PROCESS: GUESS - a knob: whole seconds past any file time's grain, far under the minutes between a run and its Stop.
const SINCE_SLACK: std::time::Duration = std::time::Duration::from_secs(5);

// How long before a run's output was made a `PostToolUse` line must be stamped for the reading back to stop at it. The hook stamps its
// line and then writes it, and a stalled machine can hold it between the two, so the log is not quite in the order of its stamps.
// PROCESS: GUESS - a knob: over the 422 s by which the latest of 20,000 lines of any kind stood behind an earlier one (2026-12-26), at
// most 0.31 MB of that log.
const LATE: std::time::Duration = std::time::Duration::from_secs(600);

// The same for a `Phase` line, a make step's record. A log that no session is assigned holds little else (98,543 of the last 98,594 lines
// of `_unassigned.jsonl`, 35 MB, on 2026-12-26), so without a bound of its own that log is read back for days.
// PROCESS: GUESS - a knob: over the 2,166 s by which the latest `Phase` line of the 14 logs last written stood behind an earlier line
// in the three days to 2026-12-26.
const LATE_PHASE: std::time::Duration = std::time::Duration::from_secs(3600);

// How a `Phase` line opens, and the name of its stamp, which stands after its step's two times.
const PHASE: &[u8] = br#"{"ev":"Phase""#;
const STAMP: &str = r#""t":""#;

// How a line of any other kind opens: with its stamp.
const OPENS: &[u8] = br#"{"t":""#;

// Whether `stamp` opens with a time (`YYYY-MM-DDTHH:MM:SS`) before the second `floor`.
fn before_second(stamp: &[u8], floor: &str) -> bool {
    let second = stamp.get(..19);
    second.is_some_and(|s| s < floor.get(..19).unwrap_or(floor).as_bytes())
}

// Who launched a background task, from the event log's line for its launch: the line's `by` (None for a session's own call) and its
// `sid`, or None for a launch no log names. `event_log_hooks` writes a backgrounded call's `PostToolUse` with the task's id as `bg`
// and, for a subagent's call, the hook payload's `agent_id` as `by`. The clone's logs are read newest first, a line at a time, and
// only a line naming the id is parsed. The others are looked at as bytes: ten minutes of a busy day's logs are some megabytes.
//
// A log last written before the run began is not read. The launch line is written after the run's output file is made, so only a
// log written since `since` (that file's birth), less [`SINCE_SLACK`], can hold it, and each is read from its end back to the first
// `PostToolUse` line stamped more than [`LATE`] before that birth, or `Phase` line more than [`LATE_PHASE`] before it. A launch no log
// names, as a foreground run's, would otherwise have whole logs read at a turn's end, five of 50 to 117 MB written in one day
// (2026-12-26). With no `since` every log is read whole.
fn launch_of(
    logs: &Path,
    id: &str,
    since: Option<std::time::SystemTime>,
) -> Option<(Option<String>, String)> {
    let born = since.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
    let before = |late| born.map(|d| karo_os::iso::utc(d.saturating_sub(late).as_secs()));
    let (floor, phase_floor) = (before(LATE), before(LATE_PHASE));
    let since = since.map_or(std::time::UNIX_EPOCH, |t| t - SINCE_SLACK);
    let needle = format!("\"bg\":\"{id}\"");
    let needle = memmem::Finder::new(&needle);
    let post = memmem::Finder::new(r#""ev":"PostToolUse""#);
    let stamp = memmem::Finder::new(STAMP);
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(logs)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .map(|p| {
            (
                p.metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::UNIX_EPOCH),
                p,
            )
        })
        .filter(|(at, _)| *at >= since)
        .collect();
    files.sort_unstable();
    files.reverse();
    let row = files.into_iter().find_map(|(_, file)| {
        let mut found = None;
        let _ = karo_base::transcript::backward::lines(&file, &mut |raw| {
            if needle.find(raw).is_some() {
                found = serde_json::from_slice::<Value>(raw)
                    .ok()
                    .filter(|row| row["ev"] == "PostToolUse");
            }
            let early = |floor: &Option<String>, at: usize| {
                floor.as_ref().is_some_and(|f| before_second(&raw[at..], f))
            };
            let past = if raw.starts_with(PHASE) {
                let at = stamp.find(raw);
                at.is_some_and(|at| early(&phase_floor, at + STAMP.len()))
            } else {
                raw.starts_with(OPENS) && early(&floor, OPENS.len()) && post.find(raw).is_some()
            };
            found.is_some() || past
        });
        found
    })?;
    let by = row.get("by").and_then(Value::as_str).map(str::to_owned);
    Some((by, field(&row, "sid").to_owned()))
}

// Who started a run that the harness holds, by its output:
// - The session itself, or a call that no launch line names, which an agent mid-call holds: a foreground call, or a background one
//   whose `PostToolUse` has not come. The harness wakes that agent.
// - A builder still running, by `set_down_hooks`' reading of the session's transcript: launched or resumed, or between turns with
//   work of its own going. The run is the builder's, whose own notice wakes the session. An agent the transcript never names, a
//   builder's own sub-agent, runs while its dispatcher does.
// - A builder that has stopped, or of which the transcript cannot say. Its run is judged as a detached one.
// - Another session in the same clone, where the launch line's `sid` is not `me`. That session's own Stop names the run.
//
// `me` is the Stop's own session id, "" where the payload names none. `known` holds each builder's answer, so a transcript is read
// once a turn's end however many of a builder's runs are live.
// PROCESS: `LIVE_RUN_NOT_ABANDONED.starter_waits`
fn starter(
    logs: &Path,
    transcript: &Path,
    (me, output): (&str, &str),
    known: &std::cell::RefCell<std::collections::HashMap<String, bool>>,
) -> Starter {
    // the output's birth: no log last written before it holds the launch
    let born = std::fs::metadata(output).and_then(|m| m.created()).ok();
    let Some((by, sid)) = task_id(output).and_then(|id| launch_of(logs, id, born)) else {
        return Starter::Harness;
    };
    if !me.is_empty() && !sid.is_empty() && sid != me {
        return Starter::Session(sid);
    }
    let Some(agent) = by else {
        return Starter::Harness;
    };
    let running = *known.borrow_mut().entry(agent.clone()).or_insert_with(|| {
        karo_set_down::guards::set_down_hooks::still_running(transcript, &agent).unwrap_or(false)
    });
    if running {
        Starter::Builder(agent)
    } else {
        Starter::Stopped
    }
}

// The turn may not close over a run that is still going and ends in a verdict ([`runs::VERDICT_RUNS`]), unless something will wake the session for it or it is another session's.
// The refusal's words, when there is one.
// PROCESS: `LIVE_RUN_NOT_ABANDONED.unwatched_refused`
// PROCESS: `LIVE_RUN_NOT_ABANDONED.once_per_root`
fn hold(
    clone: &Path,
    c: &Ctx,
    (transcript, me): (&Path, &str),
    waits: &mut Vec<String>,
    fire: &dyn Fn(&str, &str, &str),
) -> Option<String> {
    // the mark is the tree's: the runs it lists are this tree's, and another tree's empty list would clear a shared one
    let told = karo_event_log::guards::event_log_hooks::own_git_dir(clone).join("live-run.told");
    let live = c.procs.live_runs(clone);
    if live.is_empty() {
        let _ = std::fs::remove_file(&told);
        return None;
    }
    let logs = karo_text::layout::log_path(clone, "_");
    let logs = logs.parent().unwrap_or(clone);
    let known = std::cell::RefCell::default();
    let roots = c
        .procs
        .judge_runs_by(clone, &|out| starter(logs, transcript, (me, out), &known));
    let unwatched: Vec<&Root> = roots
        .iter()
        .filter(|r| r.verdict && matches!(r.status, Status::Unwatched(_)))
        .collect();
    if unwatched.is_empty() {
        waits.extend(roots.iter().map(|r| woken(r, fire)));
        return None;
    }
    let earlier = std::fs::read_to_string(&told).unwrap_or_default();
    let known: Vec<&str> = earlier.split(',').collect();
    let pids: Vec<String> = unwatched.iter().map(|r| r.pid.to_string()).collect();
    if pids.iter().all(|p| known.contains(&p.as_str())) {
        return None; // already told for every one of these runs: a turn may close deliberately
    }
    let _ = karo_os::file_swap::put(&told, pids.join(",").as_bytes());
    // the runs refused and no other live one, since the guard log's refusals are counted by the target named first
    let listed = unwatched
        .iter()
        .map(|r| format!("{} {}", r.pid, r.target))
        .collect::<Vec<_>>()
        .join("\n");
    fire("blocked", &listed, "run-still-going");
    Some(refusal(&unwatched, &common_of(clone)))
}

// One line for a run that will wake the session, or whose end it owes nobody, its pass written to the guard's log. No hook says the line; the tests read it.
// PROCESS: `LIVE_RUN_NOT_ABANDONED.pass_silent`
fn woken(r: &Root, fire: &dyn Fn(&str, &str, &str)) -> String {
    let (pid, target) = (r.pid, &r.target);
    let (line, rule) = if let Status::Watched(waiter, file) = &r.status {
        (format!("finished-run: `make {target}` (pid {pid}) is still going; a waiter (pid {waiter}) is watching {file} and will wake this session. Nothing more to arm."), "waiter-armed")
    } else if let Status::Builder(agent, out) = &r.status {
        (format!("finished-run: `make {target}` (pid {pid}) is still going; its builder {agent} is still running, which the run will wake, and the builder's own notice will wake this session (its output: {out}). Nothing more to arm."), "builder-running")
    } else if let Status::Session(sid, out) = &r.status {
        (format!("finished-run: `make {target}` (pid {pid}) is still going; session {sid} started it, and that session's own Stop names it, not this one's (its output: {out}). Nothing more to arm."), "another-session")
    } else if let Status::Unwatched(out) = &r.status {
        (format!("finished-run: `make {target}` (pid {pid}) is still going; it ends in no verdict this session must report (its output: {out}). Nothing to arm."), "no-verdict")
    } else {
        (format!("finished-run: `make {target}` (pid {pid}) is still going; the harness will wake this session when it finishes (its output: {}). Nothing more to arm.", r.detail()), "tracked-run")
    };
    fire("permitted", &format!("{pid} {target} {}", r.detail()), rule);
    line
}

fn refusal(unwatched: &[&Root], git_dir: &Path) -> String {
    let runs: Vec<String> = unwatched
        .iter()
        .map(|r| run_said(r.pid, &r.target, &r.detail()))
        .collect();
    refusal_of(&runs, git_dir)
}

// One run left unwatched: its pid, target and the wait on it, which the header says to run in the background. Every wait is on the
// process, never on a word its output should hold: a run killed, or one that is no gate, prints none of the gate's closing lines, and
// a loop on them would never end. A verify gate's `make verify-wait` ends with the process too, and gives its verdict. Where the wait
// names the output, the line does not name it twice. The wait is a `tail --pid` and no loop, since `no-poll` refuses a loop that
// sleeps on a pid.
// PROCESS: `LIVE_RUN_NOT_ABANDONED.wait_named`
#[must_use]
pub fn run_said(pid: u32, target: &str, detail: &str) -> String {
    if detail.contains("/verify-gate") {
        return format!("  pid {pid} `make {target}`, output in {detail}: make verify-wait");
    }
    if ["(no file)", "/dev/null"].contains(&detail) {
        return format!(
            "  pid {pid} `make {target}`, no output file: tail --pid={pid} -f /dev/null"
        );
    }
    format!("  pid {pid} `make {target}`: tail --pid={pid} -f /dev/null; tail -20 {detail}")
}

// The block over the runs said: the first few and the file holding them all, since the list grows with the runs. Its first eight
// words stay as they are, since `karo_base::once` makes its one-line repeat of them.
// PROCESS: GUARD_MESSAGE_TERSE.list_capped
// PROCESS: `LIVE_RUN_NOT_ABANDONED.unwatched_refused`
// PROCESS: `LIVE_RUN_NOT_ABANDONED.wait_named`
#[must_use]
pub fn refusal_of(runs: &[String], git_dir: &Path) -> String {
    format!(
        "A MAKE RUN THIS SESSION STARTED IS STILL RUNNING; nothing will wake you for it. Wait in the background:\n{}\n\
Then report what it said. Ending on purpose: end the turn again.",
        karo_base::listed::capped_kept(runs, "  ", git_dir)
    )
}

// `--finished-run check <clone>`, `seen <clone>`, `live <clone>`, `judge <clone>`, `stale [clone]`, `alive <file>`.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    with(args, &Ctx::real())
}

pub(crate) fn with(args: &[String], c: &Ctx) -> Reply {
    let say = |lines: Vec<String>| Reply {
        stdout: lines.into_iter().map(|l| l + "\n").collect(),
        stderr: String::new(),
        code: 0,
    };
    let arg = args.get(1).map_or("", String::as_str);
    let clone = Path::new(arg);
    match (args.first().map_or("", String::as_str), arg.is_empty()) {
        ("check", false) => say(report(clone, None, c).map(|r| r.line).into_iter().collect()),
        ("seen", false) => {
            if let Some(r) = report(clone, None, c) {
                told(&r.mark);
            }
            say(Vec::new())
        }
        ("live", false) => say(c.procs.live_runs(clone).iter().map(|(p, t)| format!("{p} {t}")).collect()),
        ("judge", false) => say(c.procs.judge_runs(clone).iter().map(Root::line).collect()),
        ("stale", _) => say(c.procs.stale_waiters(&c.tree, (!arg.is_empty()).then_some(clone))),
        // `writer-alive.sh`'s last question before it says "gone": `alive <pid> <how>` where a live process writes the file, exit 1
        // where none does
        ("alive", false) => c.procs.runner_of(clone).map_or_else(
            || Reply {
                stdout: String::new(),
                stderr: String::new(),
                code: 1,
            },
            |r| say(vec![format!("alive {r}")]),
        ),
        _ => Reply {
            stdout: String::new(),
            stderr: "usage: karo-guard --finished-run check <clone>|seen <clone>|live <clone>|judge <clone>|stale [clone]|alive <file>\n".to_owned(),
            code: 2,
        },
    }
}

#[cfg(test)]
pub(crate) mod tests;
