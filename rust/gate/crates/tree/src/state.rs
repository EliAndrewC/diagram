// The verification state: the most recent verification event of each tree, in `verification-state.json` of the tree's own git directory,
// so that a merge a day after the local check can still lean on it. A source edit needs no event of its own: the record holds the
// content hash of the diagram area at the time of the run, and a later reader computes it again.
//
// A gate told to keep crate checks across a fix-up (`rustc/src/rustc/across.rs`) did not run them on the fixed code, so its green names
// the lane attempt it was part of, and only a run told of that attempt may read it ([`State::stands_for`]). Every other run gates again.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use l7r_base::layout;
use l7r_base::log::civil;
use serde_json::{json, Value};

use crate::codeid::{parsed, stated};
use crate::{delta, stamp};

const GREEN: &str = "green-local";
const FAILED: &str = "failed-gate";
const NAME: &str = "verification-state.json";

// One record, as `verification-state.json` holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    pub event: String,
    pub target: String,
    pub utc: String,
    pub hash: String,
    pub commit: String,
    pub engine_key: String,
    // the lane attempt alone that may read a green which kept checks unrun; empty where every reader may
    pub attempt: String,
}

impl State {
    fn json(&self) -> Value {
        json!({"event": self.event, "target": self.target, "utc": self.utc, "hash": self.hash, "commit": self.commit, "engine_key": self.engine_key, "attempt": self.attempt})
    }

    // Whether a run of `attempt` (none outside the lane) may read this record as its own content's.
    #[must_use]
    pub fn stands_for(&self, attempt: Option<&str>) -> bool {
        self.attempt.is_empty() || attempt == Some(self.attempt.as_str())
    }

    // Why a run that [`State::stands_for`] turns away may not read it.
    #[must_use]
    pub fn kept_unrun(&self) -> String {
        format!("`make {}` was green at {} for lane attempt {} alone, which kept checks across a fix-up and did not run them on this code", self.target, self.utc, self.attempt)
    }
}

// Where this checkout's record is: in the tree's OWN git directory and not in the common one, so that two worktrees of one repository
// never share a record. `make`'s gate files (`--absolute-git-dir`) are there too, and the pair guard's `own_git_dir` reads the record
// there.
fn state_file(root: &Path) -> PathBuf {
    layout::own_git_dir(root).join(NAME)
}

// Where a second red gate is owed: the git common directory, whatever tree the gate ran in, because every reader of
// `arbiter-owed.json` looks there (`checks::common_dir`): the gate's hold on the next `make done`, the landing's `gate-held`, `make
// arbiter-bundle` and `make arbiter-ruled`. In a worktree's own git directory nobody would read the row, and nothing would be held. The
// count of reds in a row is each tree's own (`last-gate`, [`dir_of`]), but the hold and its ruling are the repository's. The lane's own
// run never comes here ([`lane_run`]). Where no repository stands above `root`, it is the tree's own git directory.
fn owed_dir(root: &Path) -> PathBuf {
    layout::common_dir(root).unwrap_or_else(|| dir_of(root))
}

fn dir_of(root: &Path) -> PathBuf {
    state_file(root)
        .parent()
        .map_or_else(PathBuf::new, Path::to_path_buf)
}

fn text(data: &Value, key: &str) -> String {
    data[key].as_str().unwrap_or_default().to_owned()
}

// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn read(root: &Path) -> Result<Option<State>, String> {
    let path = state_file(root);
    if !path.is_file() {
        return Ok(None);
    }
    let data = parsed(&stated(std::fs::read_to_string(&path), NAME)?, NAME)?;
    Ok(Some(State {
        event: text(&data, "event"),
        target: text(&data, "target"),
        utc: text(&data, "utc"),
        hash: text(&data, "hash"),
        commit: text(&data, "commit"),
        engine_key: text(&data, "engine_key"),
        attempt: text(&data, "attempt"),
    }))
}

fn store(root: &Path, st: &State) -> Result<(), String> {
    let body = stated(
        serde_json::to_string_pretty(&st.json()).map_err(std::io::Error::other),
        NAME,
    )?;
    stated(std::fs::write(state_file(root), format!("{body}\n")), NAME)
}

fn clock() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

fn utc(secs: f64) -> String {
    let (y, mo, d, h, mi, s) = civil(secs.trunc().to_string().parse().unwrap_or(0));
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

fn commit(root: &Path) -> String {
    let mut cmd = std::process::Command::new("git");
    cmd.arg("-C")
        .arg(root)
        .args(["rev-parse", "--short", "HEAD"]);
    let done = l7r_base::spawn::output(&mut cmd);
    let out = done.map(|o| o.stdout).unwrap_or_default();
    String::from_utf8_lossy(&out).trim().to_owned()
}

// A second red `make done` in a row owes the round arbiter a ruling before the next gate, unless the run is the landing lane's own
// ([`lane_run`]). The row names the landing that was red: `home`, its feature, where the run was told one that has a directory under
// `specs/`, and `tasks`, the tasks it was landing. So the ruling is filed in that feature's `arbiter.jsonl` and its fix is owed by those
// tasks, not by whichever feature the clone's `.tooling/feature.json` names. The field is `home` and not `feature`, because `feature`
// limits a row to that feature's gates (`mine` in `l7r_check_rounds::checks::arbiter`), and a red gate holds every gate.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.red_gate_held
fn second_red_gate(root: &Path, now: f64, run: &Run) -> Result<(), String> {
    let trigger = format!("red-gate@{}", utc(now));
    let mut row = json!({"detail": "a second red make done in a row", "kind": "red-gate", "t": now, "unit": ""});
    let feature = run.feature.trim();
    if !feature.is_empty()
        && !feature.contains('/')
        && l7r_gate_core::spec_dir::dir(root, feature).is_dir()
    {
        row["home"] = json!(feature);
        let tasks: Vec<&str> = run.tasks.split_whitespace().collect();
        if !tasks.is_empty() {
            row["tasks"] = json!(tasks);
        }
    }
    l7r_check_rounds::checks::with_owed(&owed_dir(root), &mut |owed| {
        if let Some(map) = owed.as_object_mut() {
            map.insert(trigger.clone(), row.clone());
        }
        true
    })
}

// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn current_hash(root: &Path) -> Result<String, String> {
    stamp::area_key_named(root, "diagram")
}

// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn write(root: &Path, event: &str, target: &str) -> Result<State, String> {
    write_for(root, event, target, Only::Every)
}

// Whom a green is recorded for.
#[derive(Clone, Default)]
enum Only {
    // every reader
    #[default]
    Every,
    // the lane attempt named, none where the run was told of none
    Attempt(Option<String>),
}

fn write_for(root: &Path, event: &str, target: &str, only: Only) -> Result<State, String> {
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    let run = Run {
        batch: var("L7R_LANE_BATCH"),
        me: std::process::id(),
        // what the landing told its gate comes first (`make land`), then the feature the shell exported
        feature: [var(GATE_FEATURE), var("SPECIFY_FEATURE")]
            .into_iter()
            .find(|f| !f.trim().is_empty())
            .unwrap_or_default(),
        tasks: var(GATE_TASKS),
        only,
    };
    record(root, event, target, &run)
}

// The feature that a landing tells its gate it is landing: `make land` sets it and [`GATE_TASKS`] on its `make done`. The landing's
// `long_runs::run_gate` spells both names out itself, since its crate does not build on this one.
const GATE_FEATURE: &str = "L7R_GATE_FEATURE";
// The tasks of [`GATE_FEATURE`]'s landing, space-separated.
const GATE_TASKS: &str = "L7R_GATE_TASKS";

// Who runs the gate: the batch that `L7R_LANE_BATCH` names, and this process. And the landing it runs for, which a second red names.
#[derive(Default)]
struct Run {
    batch: String,
    me: u32,
    feature: String,
    tasks: String,
    only: Only,
}

// Whether this run is the lane's own. The lane has its own rule for a second red, which counts by task, so [`second_red_gate`] is not
// asked of its runs. A run is the lane's where `L7R_LANE_BATCH` is set, it runs in the lane's tree (the one that the pool's registry
// holds under [`LANE`](l7r_base::builder_pool::LANE)), and either its batch is open in `l7r-lane/lane.jsonl` or the runner that holds
// `l7r-lane/lane.lock` started it.
//
// Every other run meets [`second_red_gate`], such as a `make land` by hand with the variable exported, in the coordinator's tree or in
// the lane's with no such batch open. Otherwise the variable would be an escape that nothing records. The tree is asked of the runner's
// runs too, which costs the lane nothing, since all of them run there.
fn lane_run(root: &Path, run: &Run) -> bool {
    if run.batch.is_empty() {
        return false;
    }
    // no common directory where no repository stands above, and so no lane
    let Some(common) = layout::common_dir(root) else {
        return false;
    };
    let here = std::fs::canonicalize(root).unwrap_or_default();
    let in_tree = l7r_base::builder_pool::read_all(&common)
        .iter()
        .any(|t| t.lane() && std::fs::canonicalize(&t.tree).is_ok_and(|p| p == here));
    in_tree && (batch_open(&common, &run.batch) || runner_started(&common, run.me))
}

// Whether the lane's log has a `batch` line for `batch` with no `landed` or `stop` of it after. A `stop` marked open
// (`l7r_lane_facts::runner::OPEN_FIELD`) ends nothing: it holds a change, not the batch. A line that does not parse is skipped, as the lane skips it.
// The log is read here because the lane crate builds on this one.
fn batch_open(common: &Path, batch: &str) -> bool {
    let text = std::fs::read_to_string(common.join("l7r-lane/lane.jsonl")).unwrap_or_default();
    let mut open = false;
    for line in text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        if line["batch"] == batch {
            match line["event"].as_str().unwrap_or_default() {
                "batch" => open = true,
                "stop" if line[l7r_lane_facts::runner::OPEN_FIELD] == true => open = true,
                "landed" | "stop" => open = false,
                _ => {}
            }
        }
    }
    open
}

// Whether `me` was started by the lane's runner: the lane's lock is held, and the pid in its file is `me` or an ancestor of it, found
// through `/proc/<pid>/stat`. The pid is trusted only while the lock is held.
fn runner_started(common: &Path, me: u32) -> bool {
    let lock = common.join("l7r-lane/lane.lock");
    // the probe shared with the guards
    let held = l7r_lane_facts::runner::runner_lives(common);
    let holder = std::fs::read_to_string(&lock)
        .ok()
        .and_then(|t| t.trim().parse::<u32>().ok());
    let Some(holder) = holder.filter(|_| held) else {
        return false;
    };
    let mut pid = me;
    while pid > 0 {
        if pid == holder {
            return true;
        }
        pid = parent(pid);
    }
    false
}

// A process's parent, 0 where `/proc` does not say: the field after the state, past the command's closing parenthesis.
fn parent(pid: u32) -> u32 {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
    let after = stat.rsplit_once(')').map_or("", |(_, rest)| rest);
    after
        .split_whitespace()
        .nth(1)
        .and_then(|p| p.parse().ok())
        .unwrap_or(0)
}

fn record(root: &Path, event: &str, target: &str, run: &Run) -> Result<State, String> {
    if event != GREEN && event != FAILED {
        return Err(format!(
            "unknown verification event '{event}' (want {GREEN} or {FAILED})"
        ));
    }
    let prior = read(root)?;
    if target == "done" {
        let last = dir_of(root).join("last-gate");
        if event == FAILED
            && std::fs::read_to_string(&last).unwrap_or_default().trim() == FAILED
            && !lane_run(root, run)
        {
            second_red_gate(root, clock(), run)?;
        }
        stated(std::fs::write(&last, format!("{event}\n")), "last-gate")?;
    }
    let attempt = match &run.only {
        Only::Every => String::new(),
        Only::Attempt(Some(a)) => a.clone(),
        Only::Attempt(None) => {
            return Err(format!(
                "no green recorded - {} names no attempt to keep it for",
                stamp::ATTEMPT
            ))
        }
    };
    let hash = current_hash(root)?;
    let engine_key = delta::engine_key_worktree(root)?;
    // the record is one slot, so a green run of less than the gate never replaces a green gate on the same content,
    // nor does an attempt's green a whole one
    if let Some(standing) = prior.as_ref().filter(|p| {
        event == GREEN
            && (target != "done" || (p.attempt.is_empty() && !attempt.is_empty()))
            && p.event == GREEN
            && p.target == "done"
            && p.hash == hash
            && p.engine_key == engine_key
    }) {
        return Ok(standing.clone());
    }
    let st = State {
        event: event.to_owned(),
        target: target.to_owned(),
        utc: utc(clock()),
        hash,
        commit: commit(root),
        engine_key,
        attempt,
    };
    store(root, &st)?;
    Ok(st)
}

// The green a gate that found its content verified renews: as wide as the record it stands on, never wider.
fn renewed(root: &Path) -> Result<Only, String> {
    let kept = read(root)?.map(|s| s.attempt).filter(|a| !a.is_empty());
    Ok(kept.map_or(Only::Every, |a| Only::Attempt(Some(a))))
}

// Whether a green `make done` that a run of `attempt` may read already stands on exactly this content, and why.
// PROCESS: PUSH_NEEDS_GREEN_GATE.stamped_on_green
fn already_verified(root: &Path, attempt: Option<&str>) -> Result<(bool, String), String> {
    let Some(st) = read(root)? else {
        return Ok((false, "no local check recorded in this tree".to_owned()));
    };
    let (at, sha) = (&st.utc, &st.commit);
    if st.event != GREEN || st.target != "done" {
        return Ok((
            false,
            format!(
                "the last record is `make {}` ({}) - only a green `make done` can be reused",
                st.target, st.event
            ),
        ));
    }
    if st.hash != current_hash(root)? {
        return Ok((false, format!("`make done` was green at {at} ({sha}), but the engine code it tested (Python, Rust, the pool's sources) changed since - that run vouched for different code")));
    }
    if st.engine_key.is_empty() || st.engine_key != delta::engine_key_worktree(root)? {
        return Ok((false, format!("`make done` was green at {at} ({sha}), but it recorded no engine key, or the engine content changed since - that run vouched for different content")));
    }
    if !st.stands_for(attempt) {
        return Ok((false, format!("{} - this gate runs them", st.kept_unrun())));
    }
    Ok((true, format!("already verified: `make done` was green at {at} ({sha}) against exactly this engine content - nothing it exercises has changed (docs, the Makefile, config and scripts/ do not count)")))
}

// `l7r-gate state write EVENT TARGET [reused | --this-attempt] | read | dir | verified-done | kept-for`. `--this-attempt` records a green
// for the lane attempt the run is part of alone, and is refused where none is named; `kept-for` prints that word where the green that
// stands is an attempt's, for the stamp that a gate which found it verified writes.
pub fn cli(args: &[String], root: &Path) -> crate::Reply {
    answer(args, root, stamp::lane_attempt())
}

fn answer(args: &[String], root: &Path, attempt: Option<String>) -> crate::Reply {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let verified = |(ok, why): (bool, String)| (format!("make done: {why}\n"), i32::from(!ok));
    let recorded = |s: State| {
        let line = format!("verification-state: {} ({}) recorded\n", s.event, s.target);
        (line, 0)
    };
    let said: Result<(String, i32), String> = match words.as_slice() {
        ["write", event, target] => write(root, event, target).map(recorded),
        ["write", event, target, "reused"] => renewed(root)
            .and_then(|only| write_for(root, event, target, only))
            .map(recorded),
        ["write", event, target, "--this-attempt"] => {
            write_for(root, event, target, Only::Attempt(attempt)).map(recorded)
        }
        ["kept-for"] => renewed(root).map(|only| match only {
            Only::Every => (String::new(), 0),
            Only::Attempt(_) => ("--this-attempt\n".to_owned(), 0),
        }),
        ["read"] => read(root).map(|s| (format!("{}\n", s.map_or(Value::Null, |st| st.json())), 0)),
        ["dir"] => Ok((format!("{}\n", dir_of(root).display()), 0)),
        ["verified-done"] => already_verified(root, attempt.as_deref()).map(verified),
        _ => return crate::Reply {
            stdout: String::new(),
            stderr:
                "usage: l7r-gate state write EVENT TARGET [reused | --this-attempt] | read | dir | verified-done | kept-for\n"
                    .to_owned(),
            code: 2,
        },
    };
    match said {
        Ok((stdout, code)) => crate::Reply {
            stdout,
            stderr: String::new(),
            code,
        },
        Err(why) => crate::Reply {
            stdout: String::new(),
            stderr: format!("l7r-gate state: {why}\n"),
            code: 1,
        },
    }
}

#[cfg(test)]
mod tests;
