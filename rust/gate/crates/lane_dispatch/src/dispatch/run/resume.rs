// A RUN-LIST TASK BRIEFED AGAIN IN ITS HELD TREE (477 T522): a run-list builder that ends owing the session something, its task
// still holding the tree it worked in - it stopped with the work uncommitted, at a BLOCKED plan review or at its context cap - is
// briefed again by the runner as the session briefed one by hand: its brief command, kept on its dispatch line (`cmd`), run again
// (`make builder-brief` hands back the tree a task holds), and a headless builder started there on the block, the task and a
// RESUME line naming its report and its handoffs, never starting over, the last check its tree keeps said under it (497 T38). Its report is moved aside first (`<feature>-<task>-ended-
// <n>.md`), so the next builder's report is its own (its end read from it, the reap of 477 T509 never timing it from the old one).
// WHY: on 2026-12-14 486 T09 (a BLOCKED review) and 486 T16 (its context cap) stopped so, and `make builder-next` said only `holds
// a tree and the queue lists no entry in flight` - each needed the session to brief a fresh builder from the handoff by hand.
//
// NOT AGAIN where: its report says a hand-in was REFUSED (a refusal the builder could not answer - an owed claims round - is the
// session's, `common.md`); its tree is no longer its task's (handed in, or taken since); the run list it was dispatched under no
// longer stands; its dispatch line keeps no brief command (one from before 477 T522); or the session HOLDS the task (`make
// pool-hold`, 494 T49, [`hold`]: 496 T21, held and its builder killed on 2026-12-19, was briefed again four minutes on). A held
// task's tree is freed where git lists no change in it, else kept with its work (494 T76, [`set_aside`]), whatever run list stands,
// the end's line saying which. The brief is made under the task's briefing lock, which a release, a hold and a stop of it
// take too (`run_held::turn`), and both are asked again once it is held. Past [`super::RESUMES`] such briefs a
// reviewer decides each further one (489 T98, `super::restart`), the end waking no one while it reads. A re-brief that does not
// start puts the report back and says why in the end's waking line; the session briefs it by hand, as before.
//
// LABELS: the bound is a GUESS knob ([`super::RESUMES`]); the handoffs named are a DECISION (unmeasured): every `.md` of
// `l7r-handoffs/` named for one of the task's ids (`T16-<agent id>.md`, the context cap's exit; `477-T16-build.md`, a build
// half's) written since its last dispatch, and the one its builder left under its session's id alone, found by its last words or that id
// (497 T66, `last_words`).

use std::path::{Path, PathBuf};

use l7r_gate_task_base::run_held;
use serde_json::Value;

use super::{dispatched, one_path, restart, started, RESUMES};
use crate::dispatch::builder::FIELD;
use crate::dispatch::finished;

// 497 T38: the last check its tree keeps
mod last_check;
// 497 T66: the handoff its last words name, and whether they leave work open
mod last_words;

// What the runner did with an ended run-list builder's task.
#[derive(Debug, PartialEq, Eq)]
pub enum Again {
    // Not its to brief again: its end said as ever.
    No,
    // The session holds its task (494 T49): the hold's words and what became of its tree ([`set_aside`]).
    Held(String),
    // Briefed [`RESUMES`] times already: after how many builders its restart is reviewed, and the reviewer's output (489 T98).
    Reviewing(usize, String),
    // Briefed [`RESUMES`] times already and no reviewer started: why, and the override's command.
    Unreviewed(String),
    // Its brief again did not start a builder, and why.
    Unstarted(String),
    // Started: the resume's number and the path its report was moved to.
    Started(usize, String),
}

impl Again {
    // Whether the end it follows wakes no one (a builder took the task on), and the words its end's line adds.
    #[must_use]
    pub fn said(&self) -> (bool, String) {
        match self {
            Self::No => (false, String::new()),
            Self::Held(why) => (false, format!("; not briefed again - {why}")),
            Self::Reviewing(n, out) => (
                true,
                format!("; stopped {n} times, its restart is reviewed (489 T98; the reviewer's output: {out})"),
            ),
            Self::Unreviewed(why) => (
                false,
                format!("; briefed again {RESUMES} times already, it is the session's - {why}"),
            ),
            Self::Unstarted(why) => (
                false,
                format!("; the runner's brief of it again did not start - {why}"),
            ),
            Self::Started(n, _) => (
                true,
                format!("; the runner briefed it again in its tree (resume {n} of {RESUMES})"),
            ),
        }
    }
}

// THE BRIEF AGAIN (the module's doc) of the ended dispatch `d` of the lane's `lines`, its report's `text`, at `now`; `env` names
// the program. Its [`DISPATCHED`] move written where it starts, `resumes` naming `d`'s output.
#[must_use]
pub fn again(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    (lines, d): (&[Value], &Value),
    text: Option<&str>,
) -> Again {
    let refused = text
        .into_iter()
        .flat_map(str::lines)
        .find_map(|l| l.trim().strip_prefix("STATE:"))
        .is_some_and(|s| s.contains("refused"));
    if refused || !holds(common, d) {
        return Again::No;
    }
    if let Some(why) = hold(common, d).and_then(|_| set_aside(common, env, d)) {
        return Again::Held(why);
    }
    let (Some(_), Some(run), Some(program)) = (
        d["cmd"].as_str(),
        l7r_lane::pool_hold::run::read(common),
        crate::dispatch::program(env, crate::gate::exe().is_none()),
    ) else {
        return Again::No;
    };
    if d["run"] != run.utc.as_str() {
        return Again::No;
    }
    let at = restart::At { common, env, now };
    let n = attempted(lines, d);
    if n > RESUMES {
        return restart::review(at, &program, (lines, d));
    }
    let on = format!("of {RESUMES}, 477 T522");
    match brief(at, &program, d, (&run.utc, n), &on) {
        Ok(kept) => Again::Started(n, kept),
        Err(why) => Again::Unstarted(why),
    }
}

// How many builders the task of dispatch `d` has had in `lines`: its dispatches ([`restart::attempts`]) and the briefs of its hold before
// the first, a hand builder's that stopped (501 T68, [`super::stopped`]), so its restart's review comes at the same total.
pub(super) fn attempted(lines: &[Value], d: &Value) -> usize {
    let tries = restart::attempts(lines, d);
    let before = tries
        .first()
        .and_then(|f| f[super::stopped::BEFORE].as_u64());
    tries.len() + usize::try_from(before.unwrap_or(0)).unwrap_or(0)
}

// The ended dispatch `d` briefed again in its held tree as `program`, its task's `n`th resume, under the run list set at `run`: its
// report moved aside, `on` closing its RESUME line; where the report was moved to.
//
// # Errors
//
// Why no builder started, the report put back.
pub(super) fn brief(
    at: restart::At<'_>,
    program: &str,
    d: &Value,
    (run, n): (&str, usize),
    on: &str,
) -> Result<String, String> {
    let restart::At { common, env, now } = at;
    let name = d["task"].as_str().unwrap_or_default();
    let cmd = d["cmd"].as_str().unwrap_or_default();
    let report = d["report"].as_str().unwrap_or_default();
    // 489 T60: a repair's turn held too, its re-brief one path's
    let _turn = super::repair_of(name).map(|r| one_path::turn(common, r, one_path::WAIT_S));
    // 477 T611: the task's briefing lock held to its dispatch line, as `super::next` holds it
    let briefing = run_held::briefing(common, name, std::process::id());
    // 494 T49: what a release, a hold or a stop of the task did before this had the lock
    if briefing.missed() {
        return Err(MISSED.to_owned());
    }
    if !holds(common, d) {
        let tree = d[FIELD].as_str().unwrap_or_default();
        return Err(format!("its tree {tree} is no longer its task's"));
    }
    if let Some(why) = aside_held(common, env, d) {
        return Err(why);
    }
    let kept = aside(report, n);
    let handoffs = handoffs(at, &[d]);
    let wrote = kept.as_deref().map(read).unwrap_or_default();
    let open = last_words::open([&final_message(d), &wrote], !handoffs.is_empty());
    let mut line = resume_line(d, kept.as_deref(), &handoffs, (n, on));
    let tree = Path::new(d[FIELD].as_str().unwrap_or_default());
    let pool = l7r_base::builder_pool::read(common);
    let taken = pool.iter().find(|t| t.tree == tree);
    line.push_str(&taken.map_or_else(String::new, |t| last_check::line(tree, &t.since, open)));
    match started(common, env, program, (name, cmd), &line) {
        Ok(mut mv) => {
            mv["resumes"] = d["agent_log"].clone();
            let _ = dispatched(common, now, mv, run);
            Ok(kept.unwrap_or_default())
        }
        Err(why) => {
            if let Some(k) = &kept {
                let _ = std::fs::rename(k, report);
            }
            Err(why.why)
        }
    }
}

// The names `make pool-hold` holds the run-list work `name` by: a repair its id alone, else each of its tasks, `<feature> <id>`.
pub(super) fn hold_names(name: &str) -> Vec<String> {
    if let Some(r) = super::repair_of(name) {
        return vec![r.to_owned()];
    }
    let (feature, ids) = name.split_once(' ').unwrap_or_default();
    ids.split(',').map(|i| format!("{feature} {i}")).collect()
}

// The session's hold of the task of dispatch `d` (494 T49): its words, and how it is lifted; none where none stands.
fn hold(common: &Path, d: &Value) -> Option<String> {
    let held = l7r_lane::pool_hold::read(common);
    let names = hold_names(d["task"].as_str().unwrap_or_default());
    let h = names
        .iter()
        .find_map(|n| l7r_lane::pool_hold::holding(&held, n))?;
    Some(format!(
        "{} is held (make pool-hold: {}); to go on, brief it by hand, which lifts the hold: {}",
        h.name,
        h.reason,
        d["cmd"].as_str().unwrap_or_default()
    ))
}

// Why a command found its task's briefing lock taken.
pub(super) const MISSED: &str =
    "another command holds its briefing lock (a hand brief, its tree's release, a hold or a stop of it)";

// THE HELD TASK SET ASIDE (494 T76) at the end of its dispatch `d`: the hold's words and what became of its tree, under the task's
// briefing lock; none where the hold was lifted before this had the lock, so the task is briefed again as any.
fn set_aside(common: &Path, env: &dyn Fn(&str) -> Option<String>, d: &Value) -> Option<String> {
    let name = d["task"].as_str().unwrap_or_default();
    let by = (std::process::id(), run_held::SETS_ASIDE);
    let briefing = run_held::briefing_within(common, name, by, run_held::BRIEFING_WAIT_S);
    if briefing.missed() {
        return hold(common, d).map(|why| format!("{why}; its tree still held - {MISSED}"));
    }
    aside_held(common, env, d)
}

// [`set_aside`] under a briefing lock the caller holds.
fn aside_held(common: &Path, env: &dyn Fn(&str) -> Option<String>, d: &Value) -> Option<String> {
    let why = hold(common, d)?;
    let tree = Path::new(d[FIELD].as_str().unwrap_or_default());
    let name = d["task"].as_str().unwrap_or_default();
    let became = if holds(common, d) {
        super::stop::let_go(common, env, tree, restart::feature_ids(name))
    } else {
        "no longer its task's".to_owned()
    };
    Some(format!("{why}; its tree {became}"))
}

// Whether the pool's tree `d` names is still held by its task (its feature, every id of its name).
pub(super) fn holds(common: &Path, d: &Value) -> bool {
    let mut words = d["task"].as_str().unwrap_or_default().split_whitespace();
    let (feature, ids) = (
        words.next().unwrap_or_default(),
        words.next().unwrap_or_default(),
    );
    let tree = Path::new(d[FIELD].as_str().unwrap_or_default());
    l7r_base::builder_pool::read(common).iter().any(|t| {
        t.tree == tree
            && t.feature == feature
            && ids.split(',').all(|i| t.tasks.iter().any(|x| x == i))
    })
}

// Where the report `report` is moved as its `n`th end: `477-T16.md` -> `477-T16-ended-1.md`.
pub(super) fn aside_of(report: &Path, n: usize) -> PathBuf {
    let stem = report.file_stem().unwrap_or_default().to_string_lossy();
    report.with_file_name(format!("{stem}-ended-{n}.md"))
}

// The report `report` moved aside ([`aside_of`]), its new path; none where it is not a file or cannot be moved.
fn aside(report: &str, n: usize) -> Option<String> {
    let from = Path::new(report);
    let to = aside_of(from, n);
    std::fs::rename(from, &to).ok()?;
    Some(to.to_string_lossy().into_owned())
}

// The text of `file`, empty where it cannot be read.
fn read(file: &str) -> String {
    std::fs::read_to_string(file).unwrap_or_default()
}

// The final message of dispatch `d`'s builder, its output file's text; empty where it wrote none.
fn final_message(d: &Value) -> String {
    read(d["agent_log"].as_str().unwrap_or_default())
}

// The handoffs the builders of `tries`, one task's dispatches oldest first, left, sorted: each `.md` of `l7r-handoffs/` written since the
// first was sent and named `<id>-...` or `<feature>-<id>-...` for one of the task's ids, or for the session that last worked in
// its tree; and the one each builder's final message names last (497 T66).
pub(super) fn handoffs(at: restart::At<'_>, tries: &[&Value]) -> Vec<PathBuf> {
    let common = at.common;
    let of = |d: Option<&&Value>, k: &str| {
        let v = d.and_then(|d| d[k].as_str());
        v.unwrap_or_default().to_owned()
    };
    let (name, since) = (of(tries.first(), "task"), of(tries.first(), "utc"));
    let home = PathBuf::from((at.env)("HOME").unwrap_or_default());
    let session = finished::session(&home, &of(tries.last(), FIELD));
    let left = session.and_then(|s| finished::handoff_of(common, &s));
    let mut words = name.split_whitespace();
    let (feature, ids) = (
        words.next().unwrap_or_default(),
        words.next().unwrap_or_default(),
    );
    let since = l7r_base::iso::parse(&since).unwrap_or(0.0);
    let ours = |f: &str| {
        ids.split(',')
            .any(|i| f.starts_with(&format!("{i}-")) || f.starts_with(&format!("{feature}-{i}-")))
    };
    let dir = std::fs::read_dir(common.join("l7r-handoffs"));
    let mut found: Vec<PathBuf> = dir
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "md"))
        .filter(|p| {
            left.as_ref() == Some(p) || p.file_name().is_some_and(|f| ours(&f.to_string_lossy()))
        })
        .filter(|p| {
            super::super::reap::written(&p.to_string_lossy())
                .is_some_and(|t| super::not_before(t, since))
        })
        .collect();
    let named = |d: &&Value| last_words::named(common, &final_message(d));
    found.extend(tries.iter().filter_map(named));
    found.sort();
    found.dedup();
    found
}

// The RESUME line a builder briefed again reads after its task: the builder before it, its report `kept`, its `handoffs`, and the
// resume's number `n` with what it was made on (`on`: the runner's own count, or a review's words, 489 T98).
fn resume_line(
    d: &Value,
    kept: Option<&str>,
    handoffs: &[PathBuf],
    (n, on): (usize, &str),
) -> String {
    let mut read: Vec<String> = kept
        .map(|k| format!("its report {k}"))
        .into_iter()
        .collect();
    read.extend(
        handoffs
            .iter()
            .map(|h| format!("its handoff {}", h.display())),
    );
    let first = if read.is_empty() {
        "it left no report or handoff: read the tree's changes (git status, git diff) first"
            .to_owned()
    } else {
        format!("read {} first", read.join(" and "))
    };
    format!(
        "RESUME: this task's run-list builder before you (its output {}) ended with its work uncommitted in this tree, which the task still holds - {first}; keep the tree's changes and carry on from where it stopped, never starting over (resume {n} {on}).\n",
        d["agent_log"].as_str().unwrap_or_default()
    )
}
