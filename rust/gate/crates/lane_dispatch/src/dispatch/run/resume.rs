// A RUN-LIST TASK BRIEFED AGAIN IN ITS HELD TREE (477 T522): a run-list builder that ends owing the session something, its task
// still holding the tree it worked in - it stopped with the work uncommitted, at a BLOCKED plan review or at its context cap - is
// briefed again by the runner as the session briefed one by hand: its brief command, kept on its dispatch line (`cmd`), run again
// (`make builder-brief` hands back the tree a task holds), and a headless builder started there on the block, the task and a
// RESUME line naming its report and its handoffs, never starting over. Its report is moved aside first (`<feature>-<task>-ended-
// <n>.md`), so the next builder's report is its own (its end read from it, the reap of 477 T509 never timing it from the old one).
// WHY: on 2026-12-14 486 T09 (a BLOCKED review) and 486 T16 (its context cap) stopped so, and `make builder-next` said only `holds
// a tree and the queue lists no entry in flight` - each needed the session to brief a fresh builder from the handoff by hand.
//
// NOT AGAIN where: its report says a hand-in was REFUSED (a refusal the builder could not answer - an owed claims round - is the
// session's, `common.md`); its tree is no longer its task's (handed in, or taken since); the run list it was dispatched under no
// longer stands; its dispatch line keeps no brief command (one from before 477 T522); or the task was dispatched
// [`super::RESUMES`] + 1 times under the list already - its end then wakes as ever, saying so. A re-brief that does not start
// puts the report back and says why in the end's waking line; the session briefs it by hand, as before.
//
// LABELS: the bound is a GUESS knob ([`super::RESUMES`]); the handoffs named are a DECISION (unmeasured): every `.md` of
// `l7r-handoffs/` named for one of the task's ids (`T16-<agent id>.md`, the context cap's exit; `477-T16-build.md`, a build
// half's) written since its last dispatch.

use std::path::{Path, PathBuf};

use l7r_gate_task::builder_brief::run_held;
use serde_json::Value;

use super::{dispatched, one_path, started, DISPATCHED, RESUMES};
use crate::dispatch::builder::FIELD;
use crate::moves;

// What the runner did with an ended run-list builder's task.
#[derive(Debug, PartialEq, Eq)]
pub enum Again {
    // Not its to brief again: its end said as ever.
    No,
    // Briefed [`RESUMES`] times already: its end wakes, saying so.
    Spent,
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
            Self::Spent => (
                false,
                format!("; briefed again {RESUMES} times already, it is the session's (477 T522)"),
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
    let name = d["task"].as_str().unwrap_or_default();
    let (Some(cmd), Some(run), Some(program)) = (
        d["cmd"].as_str(),
        l7r_shared::pool_hold::run::read(common),
        crate::dispatch::program(env, crate::gate::exe().is_none()),
    ) else {
        return Again::No;
    };
    let refused = text
        .into_iter()
        .flat_map(str::lines)
        .find_map(|l| l.trim().strip_prefix("STATE:"))
        .is_some_and(|s| s.contains("refused"));
    if d["run"] != run.utc.as_str() || refused || !holds(common, d) {
        return Again::No;
    }
    let n = lines
        .iter()
        .filter(|l| l["event"] == moves::MOVE && l["move"] == DISPATCHED)
        .filter(|l| l["task"] == name && l["run"] == run.utc.as_str())
        .count();
    if n > RESUMES {
        return Again::Spent;
    }
    let report = d["report"].as_str().unwrap_or_default();
    let kept = aside(report, n);
    let handoffs = handoffs(common, name, d["utc"].as_str().unwrap_or_default());
    let line = resume_line(d, kept.as_deref(), &handoffs, n);
    // 489 T60: a repair's turn held too, its re-brief one path's
    let _turn = super::repair_of(name).map(|r| one_path::turn(common, r, one_path::WAIT_S));
    // 477 T611: the task's briefing lock held to its dispatch line, as `super::next` holds it
    let _briefing = run_held::briefing(common, name, std::process::id());
    match started(common, env, &program, (name, cmd), &line) {
        Ok(mut mv) => {
            mv["resumes"] = d["agent_log"].clone();
            let _ = dispatched(common, now, mv, &run.utc);
            Again::Started(n, kept.unwrap_or_default())
        }
        Err(why) => {
            if let Some(k) = &kept {
                let _ = std::fs::rename(k, report);
            }
            Again::Unstarted(why.why)
        }
    }
}

// Whether the pool's tree `d` names is still held by its task (its feature, every id of its name).
fn holds(common: &Path, d: &Value) -> bool {
    let mut words = d["task"].as_str().unwrap_or_default().split_whitespace();
    let (feature, ids) = (
        words.next().unwrap_or_default(),
        words.next().unwrap_or_default(),
    );
    let tree = Path::new(d[FIELD].as_str().unwrap_or_default());
    l7r_shared::builder_pool::read(common).iter().any(|t| {
        t.tree == tree
            && t.feature == feature
            && ids.split(',').all(|i| t.tasks.iter().any(|x| x == i))
    })
}

// The report `report` moved aside as its `n`th end (`477-T16.md` -> `477-T16-ended-1.md`), its new path; none where it is not a
// file or cannot be moved.
fn aside(report: &str, n: usize) -> Option<String> {
    let from = Path::new(report);
    let stem = from.file_stem()?.to_string_lossy();
    let to = from.with_file_name(format!("{stem}-ended-{n}.md"));
    std::fs::rename(from, &to).ok()?;
    Some(to.to_string_lossy().into_owned())
}

// The handoffs of the task named `name` under `common` written since `since` (its dispatch): each `.md` of `l7r-handoffs/` named
// `<id>-...` or `<feature>-<id>-...` for one of its ids, sorted.
fn handoffs(common: &Path, name: &str, since: &str) -> Vec<PathBuf> {
    let mut words = name.split_whitespace();
    let (feature, ids) = (
        words.next().unwrap_or_default(),
        words.next().unwrap_or_default(),
    );
    let since = l7r_shared::iso::parse(since).unwrap_or(0.0);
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
        .filter(|p| p.file_name().is_some_and(|f| ours(&f.to_string_lossy())))
        .filter(|p| super::super::reap::written(&p.to_string_lossy()).is_some_and(|t| t >= since))
        .collect();
    found.sort();
    found
}

// The RESUME line a builder briefed again reads after its task: the builder before it, its report `kept` and its `handoffs`.
fn resume_line(d: &Value, kept: Option<&str>, handoffs: &[PathBuf], n: usize) -> String {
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
        "RESUME: this task's run-list builder before you (its output {}) ended with its work uncommitted in this tree, which the task still holds - {first}; keep the tree's changes and carry on from where it stopped, never starting over (resume {n} of {RESUMES}, 477 T522).\n",
        d["agent_log"].as_str().unwrap_or_default()
    )
}
