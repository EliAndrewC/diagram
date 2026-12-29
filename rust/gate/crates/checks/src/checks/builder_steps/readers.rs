// WHO IS READING A ROW. The runner starts the `builder-step-check` agent on each row that asks more of builders as the row lands on `staging`
// (`lane_dispatch`'s `run/step_readers.rs`), and a verdict takes minutes. A promotion that comes meanwhile is not stopped for it: the lane's
// log says who was asked, and what they answered, of the very answers a row holds (its key).
//
// Two moves of the lane's log carry it, each with its `rows`, a `step` and a `key` apiece:
//
// - [`ASKED`]: a reader started, its `agent_log` its name.
// - [`JUDGED`]: that reader ended; each row then has its `verdict`, or none where the reader gave none or it could not be filed.
//
// PROCESS: BUILDER_STEP_WEIGHED.reader_asked_as_it_lands

use std::fmt::Write as _;
use std::path::Path;

use karo_lane::lane_log::lines_with;
use serde_json::{json, Value};

use super::{list, worth, LIST};

pub const ASKED: &str = "step-readers-asked";
pub const JUDGED: &str = "step-readers-judged";
// How many readers may end with no verdict on one row before the session is asked for it, as it was before any was started by itself.
// PROCESS: GUESS
pub const TRIES: usize = 2;

// Where the reading of a row's answers stands.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Reading {
    // Nobody was asked, or every reader asked ended with no verdict: how many did.
    Nobody(usize),
    // A reader is at work.
    Out,
    // A reader ended with no verdict, and another is to be asked: how many did, and when the last one ended.
    Again(usize, String),
    // `adopt` or `refuse`, filed on `staging`.
    Said(String),
}

impl Reading {
    // Whether the row's verdict is on its way or favorable, so that a promotion may take the row as it stands.
    fn passes(&self) -> bool {
        match self {
            Self::Out | Self::Again(..) => true,
            Self::Said(verdict) => verdict == "adopt",
            Self::Nobody(_) => false,
        }
    }
}

// The moves of `common`'s lane log that readers left.
#[must_use]
pub fn moves(common: &Path) -> Vec<Value> {
    let log = karo_text::names::lane_dir(common).join("lane.jsonl");
    lines_with(&log, &[ASKED, JUDGED])
}

// The row of the move `m` that is `step` with the answers `key`.
fn of<'a>(m: &'a Value, step: &str, key: &str) -> Option<&'a Value> {
    let mut rows = m["rows"].as_array()?.iter();
    rows.find(|r| r["step"] == step && r["key"] == key)
}

// Where the reading of `step`'s answers `key` stands, by `moves`.
#[must_use]
pub fn reading(moves: &[Value], step: &str, key: &str) -> Reading {
    let mut failed = 0;
    let mut now = Reading::Nobody(0);
    for m in moves {
        let Some(r) = of(m, step, key) else { continue };
        now = match r["verdict"].as_str() {
            _ if m["move"] == ASKED => Reading::Out,
            Some(verdict) => Reading::Said(verdict.to_owned()),
            None => {
                failed += 1;
                if failed < TRIES {
                    let ended = m["utc"].as_str().unwrap_or_default();
                    Reading::Again(failed, ended.to_owned())
                } else {
                    Reading::Nobody(failed)
                }
            }
        };
    }
    now
}

// The list at `rev` of `repo`'s repository.
fn at(repo: &Path, rev: &str) -> Option<Vec<Value>> {
    list::parsed(&karo_gate_core::record::repo::git_show(repo, rev, LIST)?)
}

// Each row of `rev` that asks more of builders than `develop` does with no verdict on its answers, its step and its key; none for a row whose own
// figures refuse it, which promotion files with no reader asked, or where a list
// cannot be read, which promotion says.
#[must_use]
pub fn unread(repo: &Path, rev: &str) -> Vec<(String, String)> {
    let git = |args: &[&str]| karo_gate_core::record::repo::git_out(repo, args);
    // the runner asks this at each poll, and mostly nothing moved
    let blobs = git(&[
        "rev-parse",
        &format!("{rev}:{LIST}"),
        &format!("refs/heads/develop:{LIST}"),
    ]);
    let mut blobs = blobs.lines();
    if blobs.next() == blobs.next() {
        return Vec::new();
    }
    let base = git(&["merge-base", rev, "refs/heads/develop"]);
    let (Some(rows), Some(before)) = (at(repo, rev), at(repo, base.trim())) else {
        return Vec::new();
    };
    let read = |f: &str| karo_gate_core::record::repo::git_show(repo, rev, f);
    unread_of(&rows, &before, &read)
}

fn unread_of(
    rows: &[Value],
    before: &[Value],
    read: &dyn Fn(&str) -> Option<String>,
) -> Vec<(String, String)> {
    let owed = |r: &&Value| {
        let owes = list::owes_a_reader(r, list::row(before, list::name(r)));
        owes && worth::refusal(r, read).is_none()
    };
    let named = |r: &Value| (list::name(r).to_owned(), list::key(r));
    rows.iter().filter(owed).map(named).collect()
}

// The verdict that the list at `rev` holds for `step` on the answers `key`: none where the row is gone or its answers changed, "" where
// nobody has judged them.
#[must_use]
pub fn held(repo: &Path, rev: &str, step: &str, key: &str) -> Option<String> {
    held_of(&at(repo, rev)?, step, key)
}

fn held_of(rows: &[Value], step: &str, key: &str) -> Option<String> {
    let r = rows.iter().find(|r| list::name(r) == step)?;
    let stands = !list::out(r) && list::key(r) == key;
    let judged = &r["judged"];
    let said = judged["verdict"].as_str().filter(|_| judged["key"] == key);
    stands.then(|| said.unwrap_or_default().to_owned())
}

// Of the row `r`, which no reader has adopted: what promotion notes, since the lane sees to it by itself (`step_readers.rs`) - a reader at work,
// or one that adopted it on `staging` since, and a task filed as `develop` takes the row, where one refused it or none gave a verdict. None where
// nobody was asked of the row.
pub(super) fn said(moves: &[Value], r: &Value) -> Option<String> {
    let step = list::name(r);
    let now = reading(moves, step, &list::key(r));
    if now.passes() {
        return Some(format!("{step:?} asks more than it did, and its reader's verdict comes to staging by itself: nothing to do"));
    }
    match now {
        Reading::Nobody(0) => None,
        Reading::Nobody(tried) => Some(format!("{step:?} asks more than it did, and {tried} readers gave no verdict on it: a task is filed for it once develop holds it")),
        _ => Some(format!("{step:?} was refused by its reader: a task that takes the step out is filed once develop holds it")),
    }
}

// What a reader is told of `steps` at `rev`: of each row the words its two questions turn on, the steps that are out, and those that stand, which its notes are taken against. Its figures and what was said of it before are left
// out, since a program has weighed them.
// PROCESS: BUILDER_STEP_WEIGHED.worth_weighed
#[must_use]
pub fn shown(repo: &Path, rev: &str, steps: &[&str]) -> String {
    let rows = at(repo, rev).unwrap_or_default();
    let (mut said, mut out, mut stand) = (String::new(), String::new(), String::new());
    for r in &rows {
        let (step, does, f) = (list::name(r), &r["does"], &r["faults"]);
        if list::out(r) {
            let _ = writeln!(out, "- {step}: {}", does.as_str().unwrap_or_default());
        } else if steps.contains(&step) {
            let faults = json!({"what": f["what"], "count": f["count"]});
            let one =
                json!({"step": step, "does": does, "catches": r["catches"], "faults": faults});
            let _ = writeln!(said, "{one}");
        } else {
            let _ = writeln!(stand, "- {step}: {}", does.as_str().unwrap_or_default());
        }
    }
    format!("What their rows say:\n{said}The steps that are out:\n{out}The steps that stand:\n{stand}Read a file by `git show {rev}:<path>`: this tree may be older.")
}

// The verdicts `reply` gives on `steps`, one for each in their order: the last line that opens `ADOPT <step>` or `REFUSE <step>`.
#[must_use]
pub fn verdicts(reply: &str, steps: &[&str]) -> Vec<Option<&'static str>> {
    let bare = |l: &str| {
        l.trim_matches(|c: char| c.is_whitespace() || "*`#\"'-.:".contains(c))
            .to_owned()
    };
    let mut said = vec![None; steps.len()];
    for line in reply.lines().map(bare) {
        for (word, verdict) in [("ADOPT ", "adopt"), ("REFUSE ", "refuse")] {
            let Some(named) = line.strip_prefix(word).map(bare) else {
                continue;
            };
            // the longest name that opens the line, since one step's name may open another's
            let fits = |s: &&str| {
                named.strip_prefix(*s).is_some_and(|rest| {
                    !rest.starts_with(|c: char| c.is_alphanumeric() || c == '-')
                })
            };
            let best = (0..steps.len())
                .filter(|i| fits(&steps[*i]))
                .max_by_key(|i| steps[*i].len());
            if let Some(i) = best {
                said[i] = Some(verdict);
            }
        }
    }
    said
}

// What `reply` notes of `step`, each what follows `NOTE <step>: ` on a line of its own: a repeat, or a passage for few. It moves no verdict.
// PROCESS: BUILDER_STEP_WEIGHED.reader_notes_filed
#[must_use]
pub fn notes(reply: &str, step: &str) -> Vec<String> {
    let opens = format!("NOTE {step}: ");
    let said = reply
        .lines()
        .map(|l| l.trim_start_matches(['-', '*', ' ', '`']));
    said.filter_map(|l| l.strip_prefix(&*opens))
        .map(str::to_owned)
        .collect()
}

// `text`, the list as `staging` holds it, with `verdict` on `step` by `by` on `on`; none where the row holds that verdict already.
//
// # Errors
//
// No list, no such row, or a row whose answers are not `key`'s.
pub fn judged(
    text: &str,
    (step, key): (&str, &str),
    (verdict, by, on): (&str, &str, &str),
) -> Result<Option<String>, String> {
    let mut rows = list::parsed(text).ok_or_else(|| format!("{LIST} is no list of steps"))?;
    let stands = held_of(&rows, step, key).ok_or_else(|| {
        format!("{step:?} has no row on staging with the answers that were judged")
    })?;
    if stands == verdict {
        return Ok(None);
    }
    list::mark(&mut rows, step, (verdict, by, on));
    Ok(Some(list::written(&rows)))
}

// The key of the answers that the row of `step` holds in the list `text`.
#[must_use]
pub fn key_of(text: &str, step: &str) -> Option<String> {
    let rows = list::parsed(text)?;
    rows.iter().find(|r| list::name(r) == step).map(list::key)
}

// The list's path, from the root.
pub const PATH: &str = LIST;

#[cfg(test)]
mod tests;
