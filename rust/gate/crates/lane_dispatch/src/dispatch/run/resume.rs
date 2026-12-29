// A RUN-LIST TASK BRIEFED AGAIN IN ITS HELD TREE: a run-list builder can end owing the session something while its task still
// holds the tree it worked in, as when it stops with uncommitted work at a BLOCKED plan review or at its context cap. The runner
// then briefs the task again itself, or it would wait for the session to brief a fresh builder by hand. It runs the brief command
// kept on the dispatch line (`cmd`) again, since `make builder-brief` hands back the tree a task holds, and starts a headless
// builder there on the block, the task and a RESUME line. That line names the earlier report and handoffs, so that the work does
// not start over, and under it stands the last check the tree keeps. The report is moved aside first
// (`<feature>-<task>-ended-<n>.md`), so that a report at the usual path is the next builder's own and neither its end nor its
// reap is read from the old one.
//
// The task is not briefed again where:
//
// - Its report says its hand-in was refused: a refusal the builder could not answer, such as an owed claims round, is the
//   session's. One stopped at its context cap with a handoff goes on all the same ([`turned_back`]).
// - Its tree is no longer its task's (handed in, or taken since).
// - The run list it was dispatched under no longer stands.
// - Its dispatch line keeps no brief command.
// - Its builder stopped before building, too early (`super::early`): the ranking holds the task off instead.
// - The environment names no program to start.
// - The session holds the task (`make pool-hold`, [`hold`]). Its tree is then freed where git lists no change in it and kept with
//   its work where it does ([`set_aside`]), whatever run list stands, and the end's line says which.
//
// The brief is made under the task's briefing lock, which a release, a hold and a stop of the task take too (`run_held::turn`),
// and the tree and the hold are asked again once the lock is held. Past [`super::RESUMES`] such briefs a reviewer decides each
// further one (`super::restart`), and the end wakes no one while it reads. A brief that starts no builder puts the report back
// and says why in the end's waking line, and the session briefs the task by hand.
//
// Which handoffs are named is a decision that no measurement backs: every `.md` of `karo-handoffs/` written since the task's last
// dispatch and named for one of its ids (`T16-<agent id>.md`, as the context cap's exit names one, or `477-T16-build.md`, as a
// build half does), and the one its builder left under its session's id alone, found by its last words or by that id
// (`last_words`).

use std::path::{Path, PathBuf};

use karo_gate_task_base::run_held;
use karo_queue::handout::idle::{outside::left_aside, turned_back};
use serde_json::{json, Value};

use super::{dispatched, launch, one_path, restart, started, RESUMES};
use crate::dispatch::builder::FIELD;
use crate::dispatch::{account, finished};

// the last check its tree keeps
mod last_check;
// the handoff its last words name, and whether they leave work open
mod last_words;

// What the runner did with an ended run-list builder's task.
#[derive(Debug, PartialEq, Eq)]
pub enum Again {
    // Not the runner's to brief again: its end is said as any other.
    No,
    // The session holds its task: the hold's words and what became of its tree ([`set_aside`]).
    Held(String),
    // Its task is outside the designated work (`make designate`): its tree keeps its work, and it is briefed again once that is over.
    PutOff,
    // Briefed again [`RESUMES`] times already: after how many builders its restart is reviewed, and the reviewer's output.
    Reviewing(usize, String),
    // Briefed again [`RESUMES`] times already and no reviewer started: why, and the override's command.
    Unreviewed(String),
    // Its new brief started no builder, and why.
    Unstarted(String),
    // Started: the resume's number and the path its report was moved to.
    Started(usize, String),
}

impl Again {
    // Whether the end it follows wakes no one (a builder or a reviewer took the task on), and the words its end's line adds.
    #[must_use]
    pub fn said(&self) -> (bool, String) {
        match self {
            Self::No => (false, String::new()),
            Self::Held(why) => (false, format!("; not briefed again - {why}")),
            Self::PutOff => (
                false,
                "; outside the designated work (make designate), its tree keeps its work and it is briefed again once that ends".to_owned(),
            ),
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

// Briefs again the ended dispatch `d` of the lane's `lines`, whose report reads `text`, at `now`; `env` names the program. Where
// a builder starts, its [`DISPATCHED`] move is written, `resumes` naming `d`'s output.
#[must_use]
pub fn again(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    (lines, d): (&[Value], &Value),
    text: Option<&str>,
) -> Again {
    let since = d["utc"].as_str().and_then(karo_os::iso::parse);
    let refused =
        text.is_some_and(|t| turned_back::left_to_session(common, t, since.unwrap_or(0.0)));
    if refused || !holds(common, d) {
        return Again::No;
    }
    if let Some(why) = hold(common, d).and_then(|_| set_aside(common, env, d)) {
        return Again::Held(why);
    }
    let name = d["task"].as_str().unwrap_or_default();
    let (feature, ids) = restart::feature_ids(name);
    let ids: Vec<String> = ids.split(',').map(str::to_owned).collect();
    if left_aside(common, (feature, &ids), super::repair_of(name).is_some()) {
        return Again::PutOff;
    }
    let (Some(_), Some(run), Some(program)) = (
        d["cmd"].as_str(),
        karo_lane::pool_hold::run::dispatching(common),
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

// How many builders the task of dispatch `d` has had in `lines`: its dispatches ([`restart::attempts`]) and those its hold had
// before the first of them, where the runner took over from a builder that stopped ([`super::stopped`]). Counting both, the
// restart review comes at the same total whoever briefed them.
pub(super) fn attempted(lines: &[Value], d: &Value) -> usize {
    let tries = restart::attempts(lines, d);
    let before = tries
        .first()
        .and_then(|f| f[super::stopped::BEFORE].as_u64());
    tries.len() + usize::try_from(before.unwrap_or(0)).unwrap_or(0)
}

// Briefs the ended dispatch `d` again in its held tree as `program`, its task's `n`th resume, under the run list set at `run`.
// Its report is moved aside and `on` closes its RESUME line; where the report was moved to is returned.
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
    // a repair's turn is held too, so that the path that filed it does not brief it meanwhile
    let _turn = super::repair_of(name).map(|r| one_path::turn(common, r, one_path::WAIT_S));
    // the task's briefing lock is held until its dispatch line is written, as `super::next` holds it
    let briefing = launch::briefing(common, env, name, run_held::BRIEFS);
    // asked under the lock: a release, a hold or a stop of the task may have come just before it was taken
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
    let pool = karo_text::builder_pool::read(common);
    let taken = pool.iter().find(|t| t.tree == tree);
    line.push_str(&taken.map_or_else(String::new, |t| last_check::line(tree, &t.since, open)));
    // on the account its first start was given, where it was given one
    let one = d[account::FIELD].as_str().map(str::to_owned);
    let env = |k: &str| {
        if k == account::ONE {
            one.clone()
        } else {
            env(k)
        }
    };
    match started(common, &env, program, (name, cmd), &line) {
        Ok(mut mv) => {
            mv["resumes"] = d["agent_log"].clone();
            mv[KEPT] = json!(kept);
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

// The session's hold of the task of dispatch `d`: its words, and how it is lifted; none where none stands.
fn hold(common: &Path, d: &Value) -> Option<String> {
    let held = karo_lane::pool_hold::read_at_work(common);
    let names = hold_names(d["task"].as_str().unwrap_or_default());
    let h = names
        .iter()
        .find_map(|n| karo_lane::pool_hold::holding(&held, n))?;
    if let Some(c) = &h.covers {
        // a brief by hand lifts no category
        return Some(format!(
            "the category {} is on hold ({}); to go on, lift it ({}) or brief it by hand: {}",
            h.name,
            h.reason,
            c.lifts,
            d["cmd"].as_str().unwrap_or_default()
        ));
    }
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

// Sets a held task aside at the end of its dispatch `d`, under the task's briefing lock: the hold's words and what became of its
// tree. None where the hold was lifted before the lock was taken, so that the task is briefed again as any other.
fn set_aside(common: &Path, env: &dyn Fn(&str) -> Option<String>, d: &Value) -> Option<String> {
    let name = d["task"].as_str().unwrap_or_default();
    let briefing = launch::briefing(common, env, name, run_held::SETS_ASIDE);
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
    karo_text::builder_pool::read(common).iter().any(|t| {
        t.tree == tree
            && t.feature == feature
            && ids.split(',').all(|i| t.tasks.iter().any(|x| x == i))
    })
}

// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
// The field of a resume's dispatch line: where the report of the builder it resumes was moved, null where that left none. A reader
// takes the path from here and never works it out: the count in the name differs with what is counted.
pub(super) const KEPT: &str = "kept";

// The report `report` moved aside as its task's `n`th end (`477-T16.md` -> `477-T16-ended-1.md`), its new path; none where it is
// not a file or cannot be moved. A number an earlier report has is passed over, so none is ever written over.
fn aside(report: &str, n: usize) -> Option<String> {
    let from = Path::new(report);
    let stem = from.file_stem().unwrap_or_default().to_string_lossy();
    let to = (n..)
        .map(|n| from.with_file_name(format!("{stem}-ended-{n}.md")))
        .find(|to| !to.exists())?;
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

// The handoffs left by the builders of `tries`, one task's dispatches oldest first, sorted. They are each `.md` of
// `karo-handoffs/` written since the first was sent and named `<id>-...` or `<feature>-<id>-...` for one of the task's ids, or for
// the session that last worked in its tree; and the one each builder's final message names last.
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
    let since = karo_os::iso::parse(&since).unwrap_or(0.0);
    let ours = |f: &str| {
        ids.split(',')
            .any(|i| f.starts_with(&format!("{i}-")) || f.starts_with(&format!("{feature}-{i}-")))
    };
    let dir = std::fs::read_dir(common.join("karo-handoffs"));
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

// How a builder briefed again is told to report a wait, so that one reported in words the runner does not read costs one builder at most.
// PROCESS: `POOL_TREES_KEPT_BUSY.too_early_held_off`
pub(super) const WAIT_WORDS: &str = "If you can only wait, stop: a STATE of `NOT met: <what is open>, until S128 and 502 T26 land` or `NOT met: <what is open>, not before <YYYY-MM-DDTHH:MMZ>` holds the task off in its tree.";

// The RESUME line a builder briefed again reads after its task: the report `kept` and the `handoffs` of the builder before it,
// and the resume's number `n` with what it rests on (`on`: the runner's own count, or a review's words).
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
        "RESUME: this task's run-list builder before you (its output {}) ended with its work uncommitted in this tree, which the task still holds - {first}; keep the tree's changes and carry on from where it stopped, never starting over (resume {n} {on}). {WAIT_WORDS}\n",
        d["agent_log"].as_str().unwrap_or_default()
    )
}
