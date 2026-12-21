// `finished-run-hooks` (features 170, 246, 295; ported from the shell of the same name, feature 449 T017): A RUN THAT HAS FINISHED
// CANNOT BE REPORTED AS STILL GOING. A session reported a gate as waiting that had failed four hours earlier (2026-08-30). Three rules:
// a finished run nobody was told about is surfaced at the next prompt and at turn end; a turn may not close over a make run that is
// still going and that nothing will wake the session for (the GM, 2026-09-12: refused once per root make, a second attempt closes the
// turn, and a Stop payload carries no command, so there is no token escape); a waiter whose producer is dead is reported.
//
// Plan T017's decisions: (a) every mode and all the shell's Python ported, the rest of the modes [`cli`]; (b) the script stays a
// forwarder until T051 for `review_prereq.py`'s `live`; (c) `writer-alive.sh` stays theirs.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

use l7r_base::log;
use l7r_base::session::Session;
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event, Guard, Reply};

pub mod runs;

use runs::{Procs, Root, Starter, Status};

// The guard.
pub const GUARD: Guard = Guard {
    name: "finished-run-hooks",
    // SessionStart: a compaction forgets what was said in one line (451 T171, `once::forget`)
    events: &["UserPromptSubmit", "Stop", "SessionStart"],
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
            // `l7r_base::env`: a test's own (feature 451 T32), so a test of the real table runs its own tree's `writer-alive.sh`, never
            // the mirror's - whose wrapper, its guard stale, detached a build that outlived the test run (463 T145's repair r163)
            tree: l7r_base::env::opt("L7R_GUARD_TREE")
                .map_or_else(|| PathBuf::from("/diagram"), PathBuf::from),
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

// THE IDLE CHECK'S PROCESS TABLE (451 T193): which of a session's background shells still run, and which wait on a dead producer -
// the idle check's re-read of the Stop's list after its wait (`set_down_hooks::idle_check_with`).
impl l7r_set_down::guards::set_down_hooks::Procs for Ctx {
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

// The process table the idle check reads (451 T193).
#[must_use]
pub fn idle_procs() -> impl l7r_set_down::guards::set_down_hooks::Procs {
    Ctx::real()
}

// A duration a person reads.
pub(crate) fn human(secs: i64) -> String {
    if secs < 90 {
        format!("{secs}s")
    } else if secs < 5400 {
        format!("{} min", secs / 60)
    } else {
        format!("{} h", secs / 3600)
    }
}

// One line about the newest finished run the session has not been told about, or nothing.
pub(crate) fn report(clone: &Path, mark: bool, now: i64) -> Option<String> {
    // the run records' store is the clone's, every tree's runs in one (462 T595): the tree's own last run is the one its gate named in
    // its git dir (`last-run-record`, `l7r-gate log run`). A tree that names none is told of none: the store's newest is another
    // tree's run as often as not (462 T598: a fresh pool tree and the coordinating clone were told of the lane's `make done`)
    let last = std::fs::read_to_string(
        l7r_event_log::guards::event_log_hooks::own_git_dir(clone).join("last-run-record"),
    )
    .ok()
    .map(|p| PathBuf::from(p.trim()))
    .filter(|p| p.is_file())?;
    let name = last.file_name()?.to_string_lossy().into_owned();
    // the TREE's mark (451 T441): the run log it names is this tree's, so a linked worktree keeps it in its own git dir
    let seen = l7r_event_log::guards::event_log_hooks::own_git_dir(clone).join("finished-run.seen");
    if std::fs::read_to_string(&seen).is_ok_and(|s| s == name) {
        return None;
    }
    let doc: Value = std::fs::read_to_string(&last)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(Value::Null);
    let get = |k: &str| {
        doc.get(k).map_or_else(String::new, |v| {
            v.as_str().map_or_else(|| v.to_string(), str::to_owned)
        })
    };
    let age = crate::guards::measure_hooks::parse_utc(&get("utc")).map_or(0, |at| now - at);
    if mark {
        let _ = std::fs::write(&seen, &name);
    }
    let (target, result, seconds, when) =
        (get("target"), get("result"), get("seconds"), human(age));
    Some(if result == "green" || result == "already-verified" {
        format!("finished-run: `make {target}` finished {when} ago: {result} ({seconds}s). It is NOT still running.")
    } else {
        format!("finished-run: `make {target}` finished {when} ago and it is {result} ({seconds}s) - NOT still running. Read it before you report on it.")
    })
}

// The working tree a directory stands in.
fn clone_of(dir: &str) -> Option<PathBuf> {
    runs::owner(Path::new(dir)).filter(|_| Path::new(dir).is_dir())
}

// The git common directory of the tree a run is judged in, asked of the layout resolver (463 T018): `<clone>/.git` today, the main
// checkout's `.git` from a tree under `.worktrees/`, whose `.git` is a file. `tree` holds a `.git` (`clone_of`), so the resolver's
// walk stops at it; where its `.git` file names no `gitdir:`, the `.git` itself, as before.
fn common_of(tree: &Path) -> PathBuf {
    l7r_base::layout::common_dir(tree).unwrap_or_else(|| tree.join(".git"))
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
    // A COMPACTION FORGETS WHAT WAS SAID (451 T171): a SessionStart reports nothing; after a compaction, a clear or a resume, the next
    // Stop says the refusal in full
    if event.name == "SessionStart" {
        let git_dir = common_of(&clone);
        let said = l7r_base::once::file(&git_dir, &event.input);
        l7r_base::once::forget(said.as_deref(), field(&event.input, "source"));
        return Vec::new();
    }
    let stop = event.name == "Stop";
    let fire = |kind: &str, detail: &str, rule: &str| {
        log::fire("finished-run", kind, detail, rule, &event.input, session);
    };
    let mut lines = Vec::new();
    if let Some(out) = report(&clone, true, c.now) {
        lines.push(out.clone());
        if stop {
            lines.push(
                "finished-run: do not end a turn saying a run is still going when this one is not."
                    .to_owned(),
            );
        }
        fire("reminded", &out, "finished-not-running");
    }
    if stop {
        let transcript = Path::new(field(&event.input, "transcript_path"));
        let me = field(&event.input, "session_id");
        // AN UNCHANGED REFUSAL IS SAID ONCE (451 T171): in full, then in one line until it changes or a Stop passes without it
        let said = l7r_base::once::file(&common_of(&clone), &event.input);
        // A RUN THAT WILL WAKE THE SESSION ASKS NOTHING (468 T131): its pass is recorded, never said - its line rode on every other
        // hook's block, one a running wait, about 250 bytes each (2026-12-03)
        // PROCESS: `LIVE_RUN_NOT_ABANDONED.pass_silent`
        let mut waits = Vec::new();
        if let Some(refusal) = hold(&clone, c, (transcript, me), (&mut lines, &mut waits), &fire) {
            let words = l7r_base::once::say(said.as_deref(), "finished-run", &refusal, c.now);
            return vec![Answer::Refuse(words)];
        }
        l7r_base::once::clear(said.as_deref(), "finished-run");
    }
    if lines.is_empty() {
        Vec::new()
    } else {
        vec![Answer::Print(lines.join("\n"))]
    }
}

// The task id a run's output names: the harness's shell writes `<tmp>/<project>/<session>/tasks/<id>.output` (measured 2026-11-21:
// a builder's own Bash call's fd 1, `.../c6fd72d1-.../tasks/bnawljeqh.output`).
fn task_id(output: &str) -> Option<&str> {
    let path = Path::new(output);
    (path.parent()?.file_name()? == "tasks")
        .then(|| path.file_name()?.to_str()?.strip_suffix(".output"))
        .flatten()
}

// How long before a run's output was made a log may last have been written and still be read for its launch (477 T288): the launch
// line comes after the output, so this covers only a file time's coarse grain.
// PROCESS: GUESS - a knob: whole seconds past any file time's grain, far under the minutes between a run and its Stop.
// GUARD_EDIT_OK: 477 T288 - SINCE_SLACK, the margin of the launch logs' cut, with its process citation
const SINCE_SLACK: std::time::Duration = std::time::Duration::from_secs(5);

// The agent whose call launched a background task, from the event log's line for its launch (451 T85): `event_log_hooks` writes a
// backgrounded call's `PostToolUse` with the task's id as `bg` and, for a subagent's call, the hook payload's own `agent_id` as
// `by` (none for the session's own call). The clone's logs are read newest first, a line at a time, and only a line naming the id
// is parsed: the line's `by` (None for a session's own call) and its `sid`, or None for a launch no log names.
//
// A LOG LAST WRITTEN BEFORE THE RUN BEGAN IS NOT READ (477 T288): its launch line is written after its output file is made, so only
// a log written since `since` (that file's birth, less [`SINCE_SLACK`]) can hold it - a launch no log names read all of the clone's
// 75 logs, 317 MB, 0.26 to 1.2 s a Stop (2026-12-09). With no `since` every log is read.
// GUARD_EDIT_OK: 477 T288 - the logs read for a launch narrowed to those written since its run began, no decision changed
fn launch_of(
    logs: &Path,
    id: &str,
    since: Option<std::time::SystemTime>,
) -> Option<(Option<String>, String)> {
    use std::io::BufRead as _;
    let since = since.map_or(std::time::UNIX_EPOCH, |t| t - SINCE_SLACK);
    let needle = format!("\"bg\":\"{id}\"");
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
        let f = std::fs::File::open(file).ok()?;
        std::io::BufReader::new(f)
            .lines()
            .map_while(Result::ok)
            .filter(|l| l.contains(&needle))
            .map(|l| serde_json::from_str::<Value>(&l).unwrap_or(Value::Null))
            .find(|row| row.get("ev").and_then(Value::as_str) == Some("PostToolUse"))
    })?;
    let by = row.get("by").and_then(Value::as_str).map(str::to_owned);
    Some((by, field(&row, "sid").to_owned()))
}

// WHO STARTED A RUN THE HARNESS HOLDS (451 T85), by its output: the session itself - or a call no launch line names, which an agent
// mid-call holds (a foreground call; or a background one whose `PostToolUse` has not come, 4 s after its run started on 2026-11-20
// 23:22:49) - is the harness's to wake (feature 246); a builder still running by `set_down_hooks`' reading of the session's transcript
// (T65: launched or resumed, or interim with its own work going) is the builder's, whose own notice wakes the session; any other
// builder has stopped, or the transcript cannot say, and its run is judged as a detached one. `known` holds each builder's answer, so
// a transcript is read once a turn's end however many of a builder's runs are live.
//
// A RUN IS ITS STARTER'S TO WAIT ON (451 T171): a launch line whose `sid` is another session's - a page session's, in the same clone -
// is that session's run, which its own Stop names; and an agent the session's transcript never names, a builder's own sub-agent, runs
// while its dispatcher does (`set_down_hooks::still_running`). `me` is the Stop's own session id, "" where the payload names none.
// PROCESS: `LIVE_RUN_NOT_ABANDONED.starter_waits`
fn starter(
    logs: &Path,
    transcript: &Path,
    (me, output): (&str, &str),
    known: &std::cell::RefCell<std::collections::HashMap<String, bool>>,
) -> Starter {
    // the output's birth: no log last written before it holds the launch (477 T288)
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
        l7r_set_down::guards::set_down_hooks::still_running(transcript, &agent).unwrap_or(false)
    });
    if running {
        Starter::Builder(agent)
    } else {
        Starter::Stopped
    }
}

// THE TURN MAY NOT CLOSE OVER A RUN THAT IS STILL GOING, unless the run will wake the session (feature 246) or a builder still
// running started it (451 T85); and a waiter on a dead producer is reported. The refusal's words, when there is one.
// PROCESS: `WAIT_BOUNDED_BY_PRODUCER.dead_waiter_reported`
// PROCESS: `LIVE_RUN_NOT_ABANDONED.unwatched_refused`
// PROCESS: `LIVE_RUN_NOT_ABANDONED.once_per_root`
fn hold(
    clone: &Path,
    c: &Ctx,
    (transcript, me): (&Path, &str),
    (lines, waits): (&mut Vec<String>, &mut Vec<String>),
    fire: &dyn Fn(&str, &str, &str),
) -> Option<String> {
    // the TREE's mark (451 T441): the runs it lists are this tree's, and another tree's empty list would clear a shared one
    let told = l7r_event_log::guards::event_log_hooks::own_git_dir(clone).join("live-run.told");
    let live = c.procs.live_runs(clone);
    if live.is_empty() {
        let _ = std::fs::remove_file(&told);
        let stale = c.procs.stale_waiters(&c.tree, Some(clone));
        if !stale.is_empty() {
            lines.push(
                "A WAITER IS SPINNING ON A DEAD PRODUCER - it will never finish on its own:"
                    .to_owned(),
            );
            lines.extend(stale.iter().map(|s| format!("  pid {s}")));
            lines.push("Nothing is writing that file any more. Read what it DOES have, then stop the loop by its pid.".to_owned());
            fire("reminded", &stale.join("\n"), "waiter-on-a-dead-producer");
        }
        return None;
    }
    let logs = l7r_base::layout::log_path(clone, "_");
    let logs = logs.parent().unwrap_or(clone);
    let known = std::cell::RefCell::default();
    let roots = c
        .procs
        .judge_runs_by(clone, &|out| starter(logs, transcript, (me, out), &known));
    let unwatched: Vec<&Root> = roots
        .iter()
        .filter(|r| matches!(r.status, Status::Unwatched(_)))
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
    let _ = std::fs::write(&told, pids.join(","));
    let listed = live
        .iter()
        .map(|(p, t)| format!("{p} {t}"))
        .collect::<Vec<_>>()
        .join("\n");
    fire("blocked", &listed, "run-still-going");
    Some(refusal(&unwatched, &common_of(clone)))
}

// One line for a run that will wake the session, recorded; the caller says it nowhere (468 T131) - the tests read it.
// PROCESS: `LIVE_RUN_NOT_ABANDONED.pass_silent`
fn woken(r: &Root, fire: &dyn Fn(&str, &str, &str)) -> String {
    let (pid, target) = (r.pid, &r.target);
    let (line, rule) = if let Status::Watched(waiter, file) = &r.status {
        (format!("finished-run: `make {target}` (pid {pid}) is still going; a waiter (pid {waiter}) is watching {file} and will wake this session. Nothing more to arm."), "waiter-armed")
    } else if let Status::Builder(agent, out) = &r.status {
        (format!("finished-run: `make {target}` (pid {pid}) is still going; its builder {agent} is still running, which the run will wake, and the builder's own notice will wake this session (its output: {out}). Nothing more to arm."), "builder-running")
    } else if let Status::Session(sid, out) = &r.status {
        (format!("finished-run: `make {target}` (pid {pid}) is still going; session {sid} started it, and that session's own Stop names it, not this one's (its output: {out}). Nothing more to arm."), "another-session")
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

// One run left unwatched: its pid, target and output, and the wait on it. 451 T177 (message-check): where the wait greps the
// output it names it, so the run line does not name it again (about 100 characters a run, the coordinator's 269 blocks of
// 2026-11-17 to 23); a run with no output file is waited on by its pid, since a grep of `(no file)` would never end.
// PROCESS: `LIVE_RUN_NOT_ABANDONED.wait_named`
#[must_use]
pub fn run_said(pid: u32, target: &str, detail: &str) -> String {
    if detail.contains("/verify-gate") {
        return format!("  pid {pid} `make {target}`, output in {detail}\n  wait on it: `make verify-wait`, run_in_background - it ends when the gate does");
    }
    if detail == "(no file)" {
        return format!("  pid {pid} `make {target}`, no output file: wait on it in the background: while kill -0 {pid} 2>/dev/null; do sleep 20; done");
    }
    format!("  pid {pid} `make {target}`: wait on it in the background: until grep -qE \"gate green|GATE NOT GREEN|GATE FAILED\" {detail}; do sleep 20; done")
}

// The block over the runs said: the first few and the file holding them all (451 T170: the list grows two lines a run). Its first
// eight words stand, since `l7r_base::once`'s one-line repeat is made of them.
// PROCESS: GUARD_MESSAGE_TERSE.list_capped
// PROCESS: `LIVE_RUN_NOT_ABANDONED.unwatched_refused`
// PROCESS: `LIVE_RUN_NOT_ABANDONED.wait_named`
#[must_use]
pub fn refusal_of(runs: &[String], git_dir: &Path) -> String {
    format!(
        "A MAKE RUN THIS SESSION STARTED IS STILL RUNNING; NOTHING WILL WAKE THIS SESSION FOR IT:\n{}\n\
Then REPORT WHAT IT SAID. (A run started with run_in_background needs NO loop.) Ending the turn on purpose: end it again.",
        l7r_base::listed::capped_kept(runs, "  ", git_dir)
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
        ("check", false) => say(report(clone, false, c.now).into_iter().collect()),
        ("seen", false) => {
            let _ = report(clone, true, c.now);
            say(Vec::new())
        }
        ("live", false) => say(c.procs.live_runs(clone).iter().map(|(p, t)| format!("{p} {t}")).collect()),
        ("judge", false) => say(c.procs.judge_runs(clone).iter().map(Root::line).collect()),
        ("stale", _) => say(c.procs.stale_waiters(&c.tree, (!arg.is_empty()).then_some(clone))),
        // `writer-alive.sh`'s last question before "gone" (451 T61): `alive <pid> <how>` where a run names the file, exit 1 where none does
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
            stderr: "usage: l7r-guard --finished-run check <clone>|seen <clone>|live <clone>|judge <clone>|stale [clone]|alive <file>\n".to_owned(),
            code: 2,
        },
    }
}

#[cfg(test)]
pub(crate) mod tests;
