// The stall watchdog's one pass: every live session judged from outside it.
//
// WHAT IS A STALL. All of: silent an hour or more (the newest write to its transcript or any of its subagents'); not waiting on the GM
// (registry status `waiting`, or a pending `AskUserQuestion`); unfinished work in its clone (uncommitted changes, commits not on main,
// or a live make - the mirror is never a workspace and never counts); not one of a page-session queue's own sessions while that queue
// is in its usage-limit retry wait, which holds only while the queue's runner lives and its retry line is younger than the wait it
// states, since a dead queue leaves its last retry line behind; and not the session that waits on its clone's landing lane by design
// ([`lane_works`]).
//
// WHAT IT DOES. The stalled session's tab is retitled at each pass and the bell rung, once per stall; in the session's OWN pane, when
// the input line is empty, one nudge is typed, once per stall. A session with no pane of its own is marked on its host's tab and never
// nudged: the watchdog may type into a stalled session's own pane only. Its log line carries the command that resumes it.
//
// A MAKE THAT RUNS TOO LONG IS TOLD TO ITS SESSION. A stall is a SILENT session, and a session that answers the GM while its background
// `make static` spins is not silent, so a stuck check can run for hours unseen. So each pass also looks for a `make` running in the
// session's clone past [`LONG_RUN`], whatever the session is doing, and says so once per make: the tab, the bell and, in its own pane,
// one nudge. Where its own input line is not empty, all of it waits for a later pass. It reports and kills nothing: only the session
// knows whether the run is meant to be long.
//
// THE LANE'S OWN WATCHDOG IS WATCHED TOO (502 T36, [`lane_watch`]): down while the lane runs, it is started again and said.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use fancy_regex::Regex;
use serde_json::{json, Value};

use karo_os::log::civil;
use karo_os::tool::{ask_within, Said};
use karo_text::names::is_gate;

pub(crate) mod lane_watch;
pub(crate) mod leaked;

// The runner resumes a minute or so after the wait it logged; five minutes of slack covers that and no more.
// PROCESS: `STALLED_SESSION_MARKED.retry_wait_exempt`
const RETRY_SLACK: f64 = 300.0;

static RETRY: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"^failed (\S+) .* - waiting (\d+) min")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// CONVENTION, a knob (`STALL_LONG_RUN`): thirty minutes, well past the 1,300 s within which 1,051 of 1,052 recorded gate runs ended;
// the one over it, 27,900 s, is an outlier.
// PROCESS: `STALLED_SESSION_MARKED.long_make_told`
const LONG_RUN: f64 = 1800.0;

// CONVENTION, a knob (`STALL_BUILDER_RUN`): two hours, well past the 67 minutes of the longest of 15,827 recorded runs of
// [`BUILDER_MAKES`] (2026-12-23 to 12-28). Such a run waits its turn on a machine that many builders share, and a gate run does not.
// PROCESS: `STALLED_SESSION_MARKED.long_make_told`
const BUILDER_RUN: f64 = 7200.0;

// The makes a builder checks and hands in its work by, each of which outlives its call and is followed to its end.
const BUILDER_MAKES: [&str; 4] = [
    "builder-checks",
    "builder-done",
    "crate-checks",
    "rust-test",
];

// Every path and the tmux binary, from the environment when set, so a suite drives a pass against fixtures.
pub(crate) struct Paths {
    pub sessions: PathBuf,
    pub projects: PathBuf,
    pub state: PathBuf,
    // the directory `STALL_CLONES_MAP` names in place of the mirror's session claim map
    pub clones: Option<PathBuf>,
    pub mirror: PathBuf,
    pub proc: PathBuf,
    pub tmux: Vec<String>,
    pub stall_after: f64,
    pub long_run: f64,
    // The same bound for one of [`BUILDER_MAKES`].
    pub builder_run: f64,
    // Past it a process under a session's shell or the tests' scratch directory is named ([`leaked`]).
    pub leak_age: f64,
    // The gate a stand-in of the lane's watchdog is started by, the coordinator's tree's own where none (502 T36, [`lane_watch`]).
    pub lane_gate: Option<PathBuf>,
    // The soft cap's directory, a cap set there lifting a recorded `make watchdog-stop`.
    pub caps: Option<PathBuf>,
    pub dry: bool,
}

impl Paths {
    pub(crate) fn from_env(env: &dyn Fn(&str) -> Option<String>) -> Self {
        let set = |k: &str| env(k).filter(|v| !v.is_empty());
        let home = set("HOME").unwrap_or_default();
        let under =
            |k: &str, rel: &str| set(k).map_or_else(|| Path::new(&home).join(rel), PathBuf::from);
        let or = |k: &str, d: &str| PathBuf::from(set(k).unwrap_or_else(|| d.to_owned()));
        Self {
            sessions: under("STALL_SESSIONS_DIR", ".claude/sessions"),
            projects: under("STALL_PROJECTS_DIR", ".claude/projects"),
            state: under("STALL_STATE_DIR", ".claude/stall-watchdog"),
            clones: set("STALL_CLONES_MAP").map(PathBuf::from),
            mirror: or("STALL_MIRROR", "/karo"),
            proc: or("STALL_PROC", "/proc"),
            tmux: set("STALL_TMUX")
                .unwrap_or_else(|| "tmux".to_owned())
                .split_whitespace()
                .map(str::to_owned)
                .collect(),
            stall_after: set("STALL_AFTER")
                .and_then(|v| v.parse().ok())
                .unwrap_or(3600.0),
            long_run: set("STALL_LONG_RUN")
                .and_then(|v| v.parse().ok())
                .unwrap_or(LONG_RUN),
            builder_run: set("STALL_BUILDER_RUN")
                .and_then(|v| v.parse().ok())
                .unwrap_or(BUILDER_RUN),
            leak_age: set("STALL_LEAK_AGE")
                .and_then(|v| v.parse().ok())
                .unwrap_or(leaked::LEAK_AGE),
            lane_gate: set("STALL_LANE_GATE").map(PathBuf::from),
            caps: karo_base::soft_cap::cap_dir(env),
            dry: set("STALL_DRYRUN").is_some(),
        }
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "a wall clock's seconds, far inside f64's exact range"
)]
fn float(secs: u64) -> f64 {
    secs as f64
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "whole seconds of a wall clock, as the Python's int() took them"
)]
fn whole(secs: f64) -> u64 {
    secs as u64
}

// A file's JSON, or None.
fn read_json(p: &Path) -> Option<Value> {
    serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()
}

fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

// The sorted entries of a directory that are not hidden, as a glob's `*` lists them.
fn listed(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|d| d.filter_map(Result::ok).map(|e| e.path()).collect())
        .unwrap_or_default();
    out.retain(|p| {
        p.file_name()
            .is_some_and(|n| !n.to_string_lossy().starts_with('.'))
    });
    out.sort();
    out
}

fn has_ext(p: &Path, ext: &str) -> bool {
    p.extension().is_some_and(|x| x == ext)
}

// The modification time in seconds since the epoch, with its fraction.
fn mtime(p: &Path) -> Option<f64> {
    let d = std::fs::metadata(p)
        .ok()?
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?;
    Some(float(d.as_secs()) + 1e-9 * f64::from(d.subsec_nanos()))
}

fn alive(pid: Option<&Value>) -> bool {
    pid.map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_owned))
        .filter(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
        .is_some_and(|p| Path::new("/proc").join(p).is_dir())
}

// Every registry entry whose process lives: stale files of dead pids stay behind and are skipped.
pub(crate) fn live_sessions(p: &Paths) -> Vec<Value> {
    listed(&p.sessions)
        .iter()
        .filter(|f| has_ext(f, "json"))
        .filter_map(|f| read_json(f))
        .filter(|d| d.is_object() && !text(d, "sessionId").is_empty() && alive(d.get("pid")))
        .collect()
}

// PROCESS: `STALLED_SESSION_MARKED.stall_shape`
fn transcripts(p: &Paths, sid: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for project in listed(&p.projects) {
        let main = project.join(format!("{sid}.jsonl"));
        if main.exists() {
            out.push(main);
        }
        // the session's own agents write in `subagents`, a workflow's in `subagents/workflows/<run>`
        let own = project.join(sid).join("subagents");
        let mut dirs = listed(&own.join("workflows"));
        dirs.push(own);
        out.extend(
            dirs.iter()
                .flat_map(|d| listed(d))
                .filter(|f| has_ext(f, "jsonl")),
        );
    }
    out
}

// Is the transcript's last record an `AskUserQuestion` call still waiting for its answer?
// PROCESS: `STALLED_SESSION_MARKED.stall_shape`
pub(crate) fn asking_gm(transcript: &Path) -> bool {
    const TAIL: usize = 262_144;
    let Ok(bytes) = std::fs::read(transcript) else {
        return false;
    };
    let body = String::from_utf8_lossy(&bytes[bytes.len().saturating_sub(TAIL)..]).into_owned();
    for line in body.lines().rev() {
        let Ok(rec) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let kind = text(&rec, "type");
        let Some(msg) = rec
            .get("message")
            .filter(|m| m.is_object())
            .filter(|_| kind == "assistant" || kind == "user")
        else {
            continue;
        };
        if kind == "user" {
            return false;
        }
        return msg
            .get("content")
            .and_then(Value::as_array)
            .is_some_and(|c| {
                c.iter()
                    .any(|b| text(b, "type") == "tool_use" && text(b, "name") == "AskUserQuestion")
            });
    }
    false
}

// `git -C <clone> args`, given up after 30 seconds.
fn git(clone: &str, args: &[&str]) -> Said {
    let all: Vec<&str> = ["-C", clone]
        .into_iter()
        .chain(args.iter().copied())
        .collect();
    ask_within(Path::new("/"), "git", &all, Duration::from_secs(30))
}

fn real(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
}

// The working tree the session works in: its claim in the session claim map, else its cwd's - never the mirror.
// PROCESS: `STALLED_SESSION_MARKED.stall_shape`
pub(crate) fn clone_of(p: &Paths, entry: &Value) -> String {
    let sid = text(entry, "sessionId");
    let claim = p.clones.as_ref().map_or_else(
        || karo_text::session_claims::file(&p.mirror, &sid),
        |d| d.join(&sid),
    );
    let claimed = std::fs::read_to_string(claim).unwrap_or_default();
    let claimed = claimed.trim();
    let cwd = Some(text(entry, "cwd"))
        .filter(|c| !c.is_empty())
        .unwrap_or("/");
    let clone = if claimed.is_empty() {
        git(cwd, &["rev-parse", "--show-toplevel"]).out
    } else {
        claimed.to_owned()
    };
    if clone.is_empty() || real(Path::new(&clone)) == real(&p.mirror) {
        return String::new();
    }
    clone
}

// What is unfinished in the clone, in words, or nothing. Whether its commits are handed in is asked of the
// mirror, whose `staging` every tree shares; main, in a repository with no tiers, stands there as GitHub's does.
// PROCESS: `STALLED_SESSION_MARKED.stall_shape`
pub(crate) fn unfinished(p: &Paths, clone: &str) -> String {
    let mut what = Vec::new();
    if !git(clone, &["status", "--porcelain"]).out.is_empty() {
        what.push("uncommitted changes");
    }
    let head = git(clone, &["rev-parse", "HEAD"]).out;
    let mirror = p.mirror.to_string_lossy();
    let branch = match karo_os::work_base::handed_in(&p.mirror) {
        karo_os::work_base::MAIN => "main",
        tiers => tiers,
    };
    if !head.is_empty() && !git(&mirror, &["merge-base", "--is-ancestor", &head, branch]).ok() {
        what.push(match branch {
            "main" => "commits not on main",
            _ => "commits not handed in",
        });
    }
    let procs = crate::guards::finished_run_hooks::runs::Procs {
        root: p.proc.clone(),
        mine: std::process::id(),
    };
    if !procs.live_runs(Path::new(clone)).is_empty() {
        what.push("a live make");
    }
    what.join(", ")
}

fn cmdlines(p: &Paths) -> Vec<Vec<String>> {
    listed(&p.proc)
        .iter()
        .filter(|d| {
            d.file_name().is_some_and(|n| {
                n.to_string_lossy()
                    .starts_with(|c: char| c.is_ascii_digit())
            })
        })
        .filter_map(|d| std::fs::read(d.join("cmdline")).ok())
        .map(|b| {
            b.split(|c| *c == 0)
                .map(|a| String::from_utf8_lossy(a).into_owned())
                .collect()
        })
        .collect()
}

// Is `sid` a session of a page-session queue whose live runner is in a current usage-limit retry wait?
// PROCESS: `STALLED_SESSION_MARKED.retry_wait_exempt`
pub(crate) fn in_retry_wait(p: &Paths, clone: &str, sid: &str, now: f64) -> bool {
    let runs = listed(&Path::new(clone).join(".git/page-sessions"));
    runs.iter()
        .filter(|f| {
            f.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with("run-"))
                && has_ext(f, "log")
        })
        .any(|log| {
            let bytes = std::fs::read(log).unwrap_or_default();
            let body = String::from_utf8_lossy(&bytes);
            let lines: Vec<&str> = body.lines().filter(|l| !l.trim().is_empty()).collect();
            let waited = lines
                .last()
                .and_then(|l| RETRY.captures(l).ok().flatten())
                .and_then(|m| m[2].parse::<f64>().ok());
            let named = log.to_string_lossy();
            lines.iter().any(|l| l.contains(&format!("started {sid}")))
                && waited
                    .is_some_and(|min| now - mtime(log).unwrap_or(0.0) <= min * 60.0 + RETRY_SLACK)
                && cmdlines(p).iter().any(|argv| runs_queue(argv, &named))
        })
}

// Is `argv` the page-session runner's detached queue writing the run log `log`? Exactly its own command line, `<dir>/karo-gate
// page-session --work <root> <name> <extra> <queue> <log>`, never a process that merely names the log.
pub(crate) fn runs_queue(argv: &[String], log: &str) -> bool {
    // `/proc/<pid>/cmdline` ends each argument with a NUL, so its split ends with an empty one
    let argv = argv.strip_suffix(&[String::new()]).unwrap_or(argv);
    matches!(argv, [exe, verb, work, _, _, _, _, at]
        if is_gate(exe) && verb == "page-session" && work == "--work" && at == log)
}

// Is `argv` a runner of the lane of the git common directory `common`, either tier's? Exactly its own command line, `<dir>/karo-gate
// lane --work <common>` (the gate's `lane_base` crate, `locks::argv`) or `<dir>/karo-gate lane --work --tier check <common>` (its
// `check_lock::argv`), never a process that merely names the directory.
pub(crate) fn runs_lane(argv: &[String], common: &Path) -> bool {
    let argv = argv.strip_suffix(&[String::new()]).unwrap_or(argv);
    matches!(argv, [exe, words @ .., at]
        if is_gate(exe)
            && (words == ["lane", "--work"] || words == ["lane", "--work", "--tier", "check"])
            && real(Path::new(at)) == real(common))
}

// Is `argv` the landing lane's wake-up, exactly `<dir>/karo-gate lane wait`?
#[must_use]
pub fn waits_on_lane(argv: &[String]) -> bool {
    let argv = argv.strip_suffix(&[String::new()]).unwrap_or(argv);
    matches!(argv, [exe, verb, wait] if is_gate(exe) && verb == "lane" && wait == "wait")
}

// The coordinator's waits on its lane, long and silent by design: each one's make target, and the word `karo-gate lane` runs it by. The
// stall's exemption ([`lane_works`]) and the long-make check ([`long_run`]) both read this list, so a new wait is named here once
// (S1177: named apart, `make watchdog` was in the one and not in the other).
const LANE_WAITS: [(&str, &str); 2] = [("lane-wait", "wait"), ("watchdog", "watchdog")];

// Is `argv` one of the [`LANE_WAITS`] as the gate runs it, exactly `<dir>/karo-gate lane <word>`?
fn waits_by_design(argv: &[String]) -> bool {
    let argv = argv.strip_suffix(&[String::new()]).unwrap_or(argv);
    matches!(argv, [exe, verb, word]
        if is_gate(exe) && verb == "lane" && LANE_WAITS.iter().any(|(_, w)| w == word))
}

// Is `argv`, a make's, one of the [`LANE_WAITS`] by its one target?
fn wait_make(argv: &[String]) -> bool {
    let targets = make_targets(argv.get(1..).unwrap_or_default());
    LANE_WAITS.iter().any(|(target, _)| targets == [*target])
}

// Is `argv` (a make's, its trailing NUL's empty word kept or not) `make lane-wait` - its one target `lane-wait`, past its flags and
// `VAR=` words, a valued flag's value too? It stands for the wait from its start, while `karo-gate.sh` may still be building the
// binary that runs `karo-gate lane wait`, which can take minutes.
#[must_use]
pub fn lane_wait_make(argv: &[String]) -> bool {
    let Some((exe, rest)) = argv.split_first() else {
        return false;
    };
    exe.rsplit('/').next() == Some("make") && make_targets(rest) == ["lane-wait"]
}

// Is `argv` `make watchdog` - its one target `watchdog`, read as [`lane_wait_make`] reads its target?
#[must_use]
pub fn watchdog_make(argv: &[String]) -> bool {
    let Some((exe, rest)) = argv.split_first() else {
        return false;
    };
    exe.rsplit('/').next() == Some("make") && make_targets(rest) == ["watchdog"]
}

// Is `argv` the conditional waiter - a make whose one target is `wait-for`? It runs until its condition holds, up to its ceiling
// (`KARO_WAIT_FOR_CEILING_S`), by design, as `make lane-wait` does, so a long one is no stall to tell.
pub(crate) fn waiter_make(argv: &[String]) -> bool {
    let Some((exe, rest)) = argv.split_first() else {
        return false;
    };
    exe.rsplit('/').next() == Some("make") && make_targets(rest) == ["wait-for"]
}

// A make's targets from its arguments (`argv` past the binary): each word that is no flag, no `VAR=` assignment and no valued flag's
// value, in any order (`make -C <clone> -s lane-wait`, `make -s -C <clone> lane-wait`), so a flag's value is never taken for a target.
#[must_use]
pub fn make_targets(rest: &[String]) -> Vec<&str> {
    // a flag that takes the next word as its value (`make -C <clone> lane-wait`), its long forms too
    let valued = [
        "-C",
        "-f",
        "-I",
        "-o",
        "-W",
        "--directory",
        "--file",
        "--makefile",
        "--include-dir",
        "--old-file",
        "--assume-old",
        "--what-if",
        "--new-file",
        "--assume-new",
    ];
    rest.iter()
        .enumerate()
        .filter(|(i, _)| *i == 0 || !valued.contains(&rest[i - 1].as_str()))
        .map(|(_, a)| a.as_str())
        .filter(|a| !a.is_empty() && !a.starts_with('-') && !a.contains('='))
        .collect()
}

// Does the session whose process is `session` wait on `clone`'s landing lane by design? The coordinator ends its turn on a
// `make watchdog`, its one wake-up, or on a `make lane-wait`, so its silence is not a stall. Both hold: a runner of the clone's lane
// lives (its exact argv, [`runs_lane`]); and a `karo-gate lane watchdog` or `lane wait` THIS session started (a descendant of its
// registry pid, [`descends`]) runs with its working directory in the clone. Another session of the clone, whose process the wait does
// not descend from, is judged as any other, and the stand-in [`lane_watch`] starts is no session's.
// The exemption ends with the wait or the runner.
// PROCESS: `STALLED_SESSION_MARKED.own_lane_wait_exempt`
pub(crate) fn lane_works(p: &Paths, clone: &str, session: Option<u64>) -> bool {
    let Some(session) = session else {
        return false;
    };
    // the clone's git common directory, the layout resolver's word: `<clone>/.git` in a plain clone; in the develop branch layout the
    // coordinator's tree is a worktree whose `.git` is a file, and the lane works on the main checkout's `.git`
    let common = karo_text::layout::common_dir(Path::new(clone))
        .unwrap_or_else(|| Path::new(clone).join(".git"));
    cmdlines(p).iter().any(|argv| runs_lane(argv, &common))
        && listed(&p.proc).iter().any(|d| {
            let bytes = std::fs::read(d.join("cmdline")).unwrap_or_default();
            let argv: Vec<String> = bytes
                .split(|c| *c == 0)
                .map(|a| String::from_utf8_lossy(a).into_owned())
                .collect();
            waits_by_design(&argv)
                && std::fs::read_link(d.join("cwd")).is_ok_and(|c| c.starts_with(clone))
                && descends(p, d, session)
        })
}

// Does the process at `dir` (a `/proc/<pid>`) descend from `ancestor`, by its parents' `stat` (the field after the state)? Bounded
// at 64 steps, a GUESS well past any shell's nesting, so a cycle in a fake or racing `/proc` ends.
fn descends(p: &Paths, dir: &Path, ancestor: u64) -> bool {
    let mut at = dir.to_path_buf();
    for _ in 0..64 {
        let stat = std::fs::read_to_string(at.join("stat")).unwrap_or_default();
        let parent = stat
            .rsplit(')')
            .next()
            .and_then(|rest| rest.split_whitespace().nth(1))
            .and_then(|f| f.parse::<u64>().ok());
        match parent {
            Some(pid) if pid == ancestor => return true,
            Some(pid) if pid > 1 => at = p.proc.join(pid.to_string()),
            _ => return false,
        }
    }
    false
}

fn dispatcher_of(p: &Paths, pid: Option<&Value>) -> String {
    let id = pid.map_or_else(String::new, |v| {
        v.as_str().map_or_else(|| v.to_string(), str::to_owned)
    });
    let bytes = std::fs::read(p.proc.join(id).join("environ")).unwrap_or_default();
    bytes
        .split(|c| *c == 0)
        .find_map(|e| {
            e.strip_prefix(b"KARO_DISPATCHER=")
                .map(|v| String::from_utf8_lossy(v).into_owned())
        })
        .unwrap_or_default()
}

fn pane(entry: &Value) -> String {
    text(entry, "tmux")
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_owned()
}

// Is `entry` a session driven by a program, not a terminal (`claude -p`, the SDK: its `entrypoint` `sdk-cli`)? Its `tmux` names the
// pane it was started from, never one of its own, so marking or typing there would reach whoever works in that pane.
// PROCESS: `STALLED_SESSION_MARKED.host_tab_marked`
fn headless(entry: &Value) -> bool {
    text(entry, "entrypoint").starts_with("sdk")
}

// The pane the stall lands on, and whether it is the session's OWN. A headless session's `tmux` ([`headless`]) is no pane of its own
// and no host's: such a session is placed by the host rules below alone, and where none holds its stall is only logged.
// PROCESS: `STALLED_SESSION_MARKED.host_tab_marked`
pub(crate) fn host_pane(p: &Paths, entry: &Value, regs: &[Value], clone: &str) -> (String, bool) {
    if !text(entry, "tmux").is_empty() && !headless(entry) {
        return (pane(entry), true);
    }
    // a headless session's inherited pane is no host's either
    let with_pane = |r: &&Value| !text(r, "tmux").is_empty() && !headless(r);
    let disp = dispatcher_of(p, entry.get("pid"));
    let job = text(entry, "jobId");
    let dispatched = regs
        .iter()
        .filter(with_pane)
        .find(|r| !disp.is_empty() && text(r, "sessionId") == disp);
    let parked = regs
        .iter()
        .filter(with_pane)
        .find(|r| !job.is_empty() && text(r, "parkedJobId") == job);
    let shared = || {
        regs.iter().filter(with_pane).find(|r| {
            *r != entry
                && text(r, "kind") == "interactive"
                && !clone.is_empty()
                && clone_of(p, r) == clone
        })
    };
    dispatched
        .or(parked)
        .or_else(shared)
        .map_or_else(|| (String::new(), false), |r| (pane(r), false))
}

// A stall.
pub(crate) struct Stall {
    pub last: f64,
    pub idle: u64,
    pub clone: String,
    pub what: String,
}

// The stall, or None.
// PROCESS: `STALLED_SESSION_MARKED.stall_shape`
pub(crate) fn judge(p: &Paths, entry: &Value, now: f64) -> Option<Stall> {
    let sid = text(entry, "sessionId");
    let all = transcripts(p, sid);
    let last = all
        .iter()
        .filter_map(|t| mtime(t))
        .fold(None, |m: Option<f64>, t| Some(m.map_or(t, |x| x.max(t))))?;
    if now - last < p.stall_after || text(entry, "status") == "waiting" {
        return None;
    }
    let name = format!("{sid}.jsonl");
    if all
        .iter()
        .find(|t| t.file_name().is_some_and(|n| n.to_string_lossy() == name))
        .is_some_and(|t| asking_gm(t))
    {
        return None;
    }
    let clone = clone_of(p, entry);
    let what = if clone.is_empty() {
        String::new()
    } else {
        unfinished(p, &clone)
    };
    if what.is_empty()
        || in_retry_wait(p, &clone, sid, now)
        || lane_works(p, &clone, entry.get("pid").and_then(Value::as_u64))
    {
        return None;
    }
    Some(Stall {
        last,
        idle: whole(now - last),
        clone,
        what,
    })
}

pub(crate) fn human(seconds: u64) -> String {
    let (h, m) = (seconds / 3600, seconds / 60 % 60);
    if h > 0 {
        format!("{h}h{m:02}m")
    } else {
        format!("{m}m")
    }
}

fn tmux(p: &Paths, args: &[&str]) -> String {
    let all: Vec<&str> = p.tmux[1..]
        .iter()
        .map(String::as_str)
        .chain(args.iter().copied())
        .collect();
    ask_within(Path::new("/"), &p.tmux[0], &all, Duration::from_secs(10)).out
}

// One line between the last two rules, and it is the prompt mark with nothing typed after it.
// PROCESS: `STALLED_SESSION_MARKED.nudged_in_own_pane`
pub(crate) fn input_empty(p: &Paths, target: &str) -> bool {
    let screen = tmux(p, &["capture-pane", "-p", "-t", target]);
    let lines: Vec<&str> = screen.lines().collect();
    let rules: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| l.trim_start().chars().take_while(|c| *c == '─').count() >= 10)
        .map(|(i, _)| i)
        .collect();
    let [.., a, b] = rules[..] else {
        return false;
    };
    let between = &lines[a + 1..b];
    between.len() == 1 && between[0].trim() == "❯"
}

// PROCESS: `STALLED_SESSION_MARKED.tab_marked`
fn mark(p: &Paths, target: &str, name: &str, idle: u64, bell: bool) -> bool {
    let tty = tmux(p, &["display", "-p", "-t", target, "#{pane_tty}"]);
    let title = format!(
        "\u{1b}]0;\u{26a0} STALLED {} - {name}\u{7}{}",
        human(idle),
        if bell { "\u{7}" } else { "" }
    );
    !tty.trim().is_empty() && std::fs::write(tty.trim(), title).is_ok()
}

// The command that resumes a session with no pane of its own.
// PROCESS: `STALLED_SESSION_MARKED.host_tab_marked`
pub(crate) fn resume_command(entry: &Value, clone: &str) -> String {
    let sid = text(entry, "sessionId");
    let index = std::fs::read_to_string(Path::new(clone).join(".git/page-sessions/index.txt"))
        .unwrap_or_default();
    let prefix = format!("{sid} ");
    let brief = index
        .lines()
        .find_map(|l| l.strip_prefix(&prefix))
        .map_or("", str::trim);
    if brief.is_empty() {
        let cwd = Some(text(entry, "cwd"))
            .filter(|c| !c.is_empty())
            .unwrap_or(clone);
        return format!("cd {cwd} && claude --resume {sid}");
    }
    format!("make page-session BRIEF=\"resume:{sid}:{brief}\"")
}

// The stall's tab, bell and nudge, and the record of them: the log line.
// PROCESS: `STALLED_SESSION_MARKED.tab_marked`
// PROCESS: `STALLED_SESSION_MARKED.nudged_in_own_pane`
fn act(p: &Paths, entry: &Value, regs: &[Value], stall: &Stall, now: f64) -> String {
    let sid = text(entry, "sessionId");
    let path = p.state.join(format!("{sid}.json"));
    let earlier = read_json(&path).unwrap_or(Value::Null);
    // activity since the last stall makes a new one; within a microsecond, because JSON's float does not come back to the last bit
    let same = earlier
        .get("stall")
        .and_then(Value::as_f64)
        .is_some_and(|at| (at - stall.last).abs() < 1e-6);
    let flag = |k: &str| same && earlier.get(k).and_then(Value::as_bool).unwrap_or(false);
    let (mut belled, mut nudged) = (flag("belled"), flag("nudged"));
    let name = Some(text(entry, "name"))
        .filter(|n| !n.is_empty())
        .map_or_else(
            || {
                Path::new(&stall.clone)
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default()
            },
            str::to_owned,
        );
    let (target, own) = host_pane(p, entry, regs, &stall.clone);
    let marked = !target.is_empty() && mark(p, &target, &name, stall.idle, !belled);
    belled = belled || marked;
    let mut said_nudge = "";
    if own && marked && !nudged && input_empty(p, &target) {
        let words = format!(
            "watchdog (feature 295): this session has been idle {} min with unfinished work in {} ({}). If you are waiting on the GM, say so in one line and stop; otherwise check your background work and carry on.",
            stall.idle / 60, stall.clone, stall.what
        );
        tmux(p, &["send-keys", "-t", &target, "-l", &words]);
        tmux(p, &["send-keys", "-t", &target, "Enter"]);
        nudged = true;
        said_nudge = "; nudged";
    }
    let place = if !marked {
        "no tab, logged only".to_owned()
    } else if own {
        format!("marked {target} (own)")
    } else {
        format!("marked {target} (host)")
    };
    let resume = if own {
        String::new()
    } else {
        format!("; resume: {}", resume_command(entry, &stall.clone))
    };
    let _ = std::fs::write(
        &path,
        json!({"stall": stall.last, "belled": belled, "nudged": nudged}).to_string(),
    );
    let (year, month, day, hour, minute, second) = civil(whole(now));
    format!(
        "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z stalled {name} ({sid}) idle {} min, {} in {}; {place}{said_nudge}{resume}",
        stall.idle / 60, stall.what, stall.clone
    )
}

// A `make` in a clone: its pid, how long it has run, its command line.
struct LongRun {
    pid: String,
    seconds: u64,
    command: String,
    argv: Vec<String>,
}

// The make at `dir` (a `/proc/<pid>`), when it is one and runs inside `clone`.
fn make_in(dir: &Path, clone: &str, boot: u64, now: f64) -> Option<LongRun> {
    let bytes = std::fs::read(dir.join("cmdline")).ok()?;
    let command = String::from_utf8_lossy(&bytes).replace('\0', " ");
    if Path::new(command.split(' ').next()?).file_name()? != "make" {
        return None;
    }
    if !std::fs::read_link(dir.join("cwd")).ok()?.starts_with(clone) {
        return None;
    }
    let stat = std::fs::read_to_string(dir.join("stat")).ok()?;
    // the fields after the name in parentheses, the state first: the start time, in ticks since boot, is the twentieth of them
    let ticks: u64 = stat
        .rsplit(')')
        .next()?
        .split_whitespace()
        .nth(19)?
        .parse()
        .ok()?;
    Some(LongRun {
        pid: dir.file_name()?.to_string_lossy().into_owned(),
        seconds: whole(now).saturating_sub(boot + ticks / 100),
        command: command.trim().to_owned(),
        argv: bytes
            .split(|c| *c == 0)
            .map(|a| String::from_utf8_lossy(a).into_owned())
            .collect(),
    })
}

// How long a make of this command line may run untold: a builder's own bound where its one target is one of [`BUILDER_MAKES`].
// PROCESS: `STALLED_SESSION_MARKED.long_make_told`
fn bound(p: &Paths, argv: &[String]) -> u64 {
    match make_targets(argv.get(1..).unwrap_or_default())[..] {
        [target] if BUILDER_MAKES.contains(&target) => whole(p.builder_run),
        _ => whole(p.long_run),
    }
}

// The oldest `make` in the clone that has run past its limit ([`bound`]). A `make lane-wait`, a `make watchdog` and the
// conditional waiter (`make wait-for`) are passed over: each runs until it has something to say, long by design.
// PROCESS: `STALLED_SESSION_MARKED.long_make_told`
fn long_run(p: &Paths, clone: &str, now: f64) -> Option<LongRun> {
    let stat = std::fs::read_to_string(p.proc.join("stat")).ok()?;
    let boot: u64 = stat
        .lines()
        .find_map(|l| l.strip_prefix("btime "))?
        .trim()
        .parse()
        .ok()?;
    listed(&p.proc)
        .iter()
        .filter_map(|d| make_in(d, clone, boot, now))
        .filter(|r| r.seconds >= bound(p, &r.argv))
        .filter(|r| !wait_make(&r.argv) && !waiter_make(&r.argv))
        .max_by_key(|r| r.seconds)
}

// Tell the session about this make, once, holding back while its own input line is not empty; the log line when told.
// PROCESS: `STALLED_SESSION_MARKED.long_make_told`
fn warn_long(
    p: &Paths,
    entry: &Value,
    regs: &[Value],
    clone: &str,
    run: &LongRun,
    now: f64,
) -> Option<String> {
    let sid = text(entry, "sessionId");
    let path = p.state.join(format!("{sid}.long-run"));
    if std::fs::read_to_string(&path).is_ok_and(|told| told == run.pid) {
        return None;
    }
    let (target, own) = host_pane(p, entry, regs, clone);
    if own && !input_empty(p, &target) {
        return None;
    }
    let name = text(entry, "name");
    let marked = !target.is_empty() && mark(p, &target, name, run.seconds, true);
    if own && marked {
        let words = format!(
            "watchdog: `{}` (pid {}) has been running {} in {clone}, past any recorded gate run. Check that it is still making progress; if it is stuck, kill it by pid and fix the cause, and if it is meant to run this long, say why in one line and carry on.",
            run.command, run.pid, human(run.seconds)
        );
        tmux(p, &["send-keys", "-t", &target, "-l", &words]);
        tmux(p, &["send-keys", "-t", &target, "Enter"]);
    }
    let _ = std::fs::write(&path, &run.pid);
    let (year, month, day, hour, minute, second) = civil(whole(now));
    Some(format!(
        "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z long run {name} ({sid}): {} (pid {}) {} in {clone}",
        run.command, run.pid, human(run.seconds)
    ))
}

// What a pass says about a long make in this session's clone, if anything.
fn long_run_line(p: &Paths, entry: &Value, regs: &[Value], now: f64) -> Option<String> {
    let clone = clone_of(p, entry);
    if clone.is_empty() {
        return None;
    }
    // The coordinator's `make lane-wait` runs until the lane owes it an action, so it is always passed over, the lane's runner alive
    // or not: it outlives an idle lane between batches and reports a dead runner over an open batch itself. Telling the session of a
    // healthy wait would wake it for nothing, at hundreds of thousands of tokens a wake. Only that make: another long one beside it
    // is told.
    let run = long_run(p, &clone, now)?;
    if p.dry {
        return Some(format!(
            "would warn {} of {} (pid {})",
            text(entry, "name"),
            run.command,
            run.pid
        ));
    }
    warn_long(p, entry, regs, &clone, &run, now)
}

// One pass over every live session; the log lines it wrote.
pub(crate) fn run_pass(p: &Paths, now: f64) -> Vec<String> {
    let _ = std::fs::create_dir_all(&p.state);
    let regs = live_sessions(p);
    // a process left behind under a session's shell or the tests' scratch directory, named once and never killed
    let mut said = leaked::leak_lines(p, &regs, now);
    // GUARD_EDIT_OK: 502 T36 - adding an operation: the lane's watchdog started and its being down said
    said.extend(lane_watch::line(p, now));
    for entry in &regs {
        said.extend(long_run_line(p, entry, &regs, now));
        let Some(stall) = judge(p, entry, now) else {
            continue;
        };
        if p.dry {
            said.push(format!(
                "would mark {} ({}) idle {} min, {} in {}",
                text(entry, "name"),
                text(entry, "sessionId"),
                stall.idle / 60,
                stall.what,
                stall.clone
            ));
            continue;
        }
        said.push(act(p, entry, &regs, &stall, now));
    }
    if !said.is_empty() && !p.dry {
        let log = p.state.join("log");
        let earlier = std::fs::read_to_string(&log).unwrap_or_default();
        let added: String = said.iter().map(|s| s.clone() + "\n").collect();
        let _ = std::fs::write(&log, earlier + &added);
    }
    said
}

// The time now, for a pass.
pub(crate) fn now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

#[cfg(test)]
mod tests;
