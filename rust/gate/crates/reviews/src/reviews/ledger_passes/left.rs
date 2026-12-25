// Whose an owed pass is, so that a pass of another open task is left to that task.
//
// A landing cannot write a row for work it has not seen: an open task's plan review has its verdict in that task's own tree, and
// its record checks belong to the session or builder that ran them. A landing refused on them could not get past its first pass at
// all, and could pass the push only by the escape. So a pass that serves an open task is left to that task's own landing or
// session, unless the landing asking is that task's. A push that names no landing and is not the lane's lets none by
// ([`push_note`]).
//
// - A plan review (MODE 4) names its feature and task in its subject.
// - Any other pass is read by `whose.rs`: its own words, the pool tree it was dispatched from (`pool.rs`), its builder, its page
//   session's brief.
// - A pass tied to no task with an open line (a block review, a ticked or withdrawn task) is left to nobody, since no landing is
//   left to write it.
//
// Every reader asks this one split - the refusals, the writes, the listing and a commit's notice - so that no push writes another
// open task's row, and no listing names a row as owed that `make ledger-owed WRITE=` would refuse to write. Two writes do not ask
// it: a page session's write of its own passes (`--session` without `--by-hand`), and a write by a feature's trace with no landing
// named.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::settle::Transcripts;
use super::{text, Pass};

mod hand_in;
mod lane;
mod pool;
mod whose;

pub use hand_in::{held as hand_in, note as hand_in_note};
pub use lane::{note as lane_note, Lane};

fn re(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static FEATURE: LazyLock<Regex> = LazyLock::new(|| re(r"\bfeature ((?:\d{3}|standalone)-[\w-]+)"));
static TASK: LazyLock<Regex> = LazyLock::new(|| re(r"\btask ([ST]\d+[a-z]?)\b"));
const PLAN_REVIEW: &str = "MODE 4: PLAN REVIEW";

fn group(pattern: &Regex, text: &str) -> Option<String> {
    pattern
        .captures(text)
        .ok()
        .flatten()
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_owned())
}

// The landing asking: its feature's directory name and the tasks it lands, both empty for a refusal no landing asks (the push, the
// session's filing).
pub struct Landing<'a> {
    pub feature: &'a str,
    pub tasks: Vec<&'a str>,
}

// Has `feature`'s `tasks.md` an open line (`- [ ] T5 ...`) for `task`? An open line is asked for, not the lack of a ticked one: a
// withdrawn or renumbered task is ticked nowhere, and its row, left to a landing that never comes, would never be written.
fn open(repo: &Path, feature: &str, task: &str) -> bool {
    // read whole, a rolled-over tasks.md's parts too
    let text =
        l7r_records::features::task_view::open_tasks(&l7r_gate_core::spec_dir::dir(repo, feature));
    text.lines().any(|line| {
        line.strip_prefix("- [ ] ")
            .is_some_and(|rest| rest.split_whitespace().next() == Some(task))
    })
}

// A plan review's `feature` (a directory's name) and `task` where the task stands now: where the task map moved it, the directory
// of the feature it went to and its id there, since a review dispatched before the move names the old ones. As named where nothing
// moved it, or where not exactly one directory holds the number it moved to.
pub(super) fn moved(repo: &Path, feature: String, task: String) -> (String, String) {
    let Some((number, id)) = l7r_records::features::moved::moved_to(repo, &feature, &task) else {
        return (feature, task);
    };
    match l7r_check_rounds::checks::arbiter::spec_dirs(repo, &format!("{number}-")).as_slice() {
        [one] => (super::super::gm_review::name(one), id),
        _ => (feature, task),
    }
}

// Whose an owed pass is, as a landing (or the push, a landing of nothing) asks.
pub enum Side {
    // Another open task's (`<feature> <task>`): that task's landing or session writes its row.
    Left(String),
    // One of the landing's own tasks'.
    Own,
    // No open task's that can be read: owed here, but left to the session where the lane or a hand-in asks.
    Unowned,
}

// Whose `p` is: a MODE 4 pass naming its feature and task is that task's while its line is open in its feature's `tasks.md` here;
// any other pass, the task `whose.rs` reads it as serving.
fn side(p: &Pass, repo: &Path, clues: &mut whose::Clues<'_, '_>, landing: &Landing) -> Side {
    let subject = text(p, "subject");
    if !subject.starts_with(PLAN_REVIEW) {
        return clues.side(p, landing);
    }
    let (Some(feature), Some(task)) = (group(&FEATURE, subject), group(&TASK, subject)) else {
        return Side::Unowned;
    };
    let (feature, task) = moved(repo, feature, task);
    if !open(repo, &feature, &task) {
        return Side::Unowned;
    }
    if landing.feature == feature && landing.tasks.contains(&task.as_str()) {
        return Side::Own;
    }
    Side::Left(format!("{feature} {task}"))
}

// Each owed pass with whose it is.
pub(super) fn sides<'a>(
    owed: &[Pass],
    repo: &'a Path,
    transcripts: &mut Transcripts<'a>,
    landing: &Landing,
) -> Vec<(Pass, Side)> {
    let mut clues = whose::Clues::new(repo, transcripts);
    owed.iter()
        .map(|p| (p.clone(), side(p, repo, &mut clues, landing)))
        .collect()
}

// The owed passes a refusal counts, and the open tasks (`<feature> <task>`, once each, in order) whose landings or sessions write
// the rest.
#[must_use]
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only
pub(super) fn split<'a>(
    owed: &[Pass],
    repo: &'a Path,
    transcripts: &mut Transcripts<'a>,
    landing: &Landing,
) -> (Vec<Pass>, Vec<String>) {
    let (mut kept, mut left) = (Vec::new(), Vec::new());
    for (p, side) in sides(owed, repo, transcripts, landing) {
        match side {
            Side::Left(whose) if !left.contains(&whose) => left.push(whose),
            Side::Left(_) => {}
            Side::Own | Side::Unowned => kept.push(p),
        }
    }
    (kept, left)
}

// As [`split`], for a refusal that is the lane's (`lane.rs`) or a hand-in's (`hand_in.rs`): only the passes of the tasks it lands
// are counted, and another open task's are left as there. The rest, tied to no task, are the session's own to write, so they are
// left and their number given.
#[must_use]
pub(super) fn split_lane<'a>(
    owed: &[Pass],
    repo: &'a Path,
    transcripts: &mut Transcripts<'a>,
    landing: &Landing,
) -> (Vec<Pass>, Vec<String>, usize) {
    let (mut kept, mut left, mut session) = (Vec::new(), Vec::new(), 0);
    for (p, side) in sides(owed, repo, transcripts, landing) {
        match side {
            Side::Left(whose) if !left.contains(&whose) => left.push(whose),
            Side::Left(_) => {}
            Side::Own => kept.push(p),
            Side::Unowned => session += 1,
        }
    }
    (kept, left, session)
}

// The line saying which passes were left, and to whom; "" where none was.
#[must_use]
pub fn note(left: &[String]) -> String {
    if left.is_empty() {
        return String::new();
    }
    format!("ledger-owed: the passes of {} open task(s) left to their own landings and sessions (451 T147, T157), which write their rows: {}\n", left.len(), left.join(", "))
}

// The line a push says beside its refusal: which open tasks' hand-ins write some of the rows it asks for, since `make ledger-owed
// WRITE=` leaves those; "" where none does.
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only
#[must_use]
pub fn push_note(whose: &[String]) -> String {
    if whose.is_empty() {
        return String::new();
    }
    format!("ledger-owed: some of these passes are of {} open task(s), whose own hand-ins write their rows (WRITE= leaves them): {} - push after those, or LEDGER_ROWS_OK=\"<reason>\"\n", whose.len(), whose.join(", "))
}

#[cfg(test)]
mod tests;
