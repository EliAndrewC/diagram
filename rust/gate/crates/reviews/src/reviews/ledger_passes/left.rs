// ANOTHER TASK'S PLAN REVIEW IS ITS OWN LANDING'S (feature 451 T147). WHY: every refusal of owed rows (`make land`'s first pass, the
// push's `ledger-owed` row, `make land-tooling`) refused on every owed pass in the clone's log, and a plan review of a task not yet
// landed is owed until that task's landing writes it: its verdict, committed with the task alone (land-alone, 451 T101), is not in a
// landing worktree's `plan-review.json`, so `--write-plan-reviews` passes it over there, another feature's `--write specs/<n>-...`
// does not trace it, and since 451 T105 `make ledger-owed WRITE=` refuses it as the landing's own. Measured 2026-11-22 (a worktree at
// the clone's HEAD bdb111b827, the landing's two writes run on a copy of its ledger): a 451 landing left 449's T158, T241, T250 and
// T197 plan reviews owed, and nothing but `LEDGER_ROWS_OK` at the push and nothing at all in the first pass could get it through.
//
// So a refusal leaves out a MODE 4 pass whose subject names its feature and task, where that task is not ticked in the feature's
// `tasks.md` or `tasks-done.md` and is not one the landing lands (`--landing <feature dir> --tasks "<ids>"`); its own landing writes
// it (a feature's landing traces it, 385 T72's `--write-plan-reviews` takes it once its verdict is committed). A plan review whose
// subject names no task (a block review), whose task is ticked or whose feature has no specs directory here, and every other pass,
// still refuses: no landing is left to write it. (The landing's two writes were unchanged by T147 - a feature's landing wrote every
// pass traced to it, another open task's among them - until 451 T231 and T305, below.)
//
// Since 451 T157 (`whose.rs`) a pass of any other check is left the same way where its own words, its builder or its page session's
// brief name another STARTED task, open, that the landing does not land: that task's landing or session writes its row.
//
// ONE READING OF WHOSE A ROW IS (451 T231). WHY: this split was the push's and the landing's check alone. The push's own write
// (`--write-plan-reviews`, sync-with-main) wrote a recorded plan review of ANY task, so a spec-only push carried an open task's rows
// forward - 451 T243's six plan-review rows were written by four unrelated pushes on 2026-11-25 (d2a61853be, 9a1c8cd121, fdce5cc36f,
// 546cd2b775) before T243 was ticked at f1458390c3 - while the listing and a commit's notice named the same rows as owed with
// "make ledger-owed WRITE=", which refuses them as the landing's own (451 T105). The notice was the noise: the coordinator's session
// read "N check pass(es) have no row" 906 times from 2026-11-12 to 2026-11-25, and on 2026-11-24 it wrote 449 T418's and T422's rows by hand
// (7f5d85fef7) after the clone's listing named them, though the refused landing had written both in its worktree (3214651875) and was
// refused on another session's passes. So every reader asks this split: the push's write (no landing) writes no row it leaves, the
// landing's write (`--landing --tasks`, `cheap.rs`) writes its own tasks', and the listing and notice name a left pass in the note
// line only. A plan review's row belongs to the push that lands its task (`make land`, the commit carrying its tick); a recorded one
// whose task has no open line - ticked, withdrawn, a block review - to the next push, whichever it is.

//
// A PASS IS OWED BY THE LANDING OF THE TASK IT RAN FOR (451 T305, `pool.rs`). WHY: a builder's check round from its pool tree was
// tied to no task and refused every other task's landing (2026-11-26: T272's once, the T281 and T284 landing three times), and the
// landing's own write (`--write specs/<feature>/`) wrote every pass its feature's trace reached, another open task's of that feature
// among them. So `whose.rs` reads the pool tree a pass was dispatched from, and a landing's write (`--write ... --landing --tasks`,
// `land`'s `cheap.rs`) asks this split too: a pass left to another open task is not written, and a pass of the landing's own tasks
// is written whether or not the trace reaches it (a message-check's subject names no feature). A write no landing asks is unchanged.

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

static FEATURE: LazyLock<Regex> = LazyLock::new(|| re(r"\bfeature (\d{3}-[\w-]+)"));
static TASK: LazyLock<Regex> = LazyLock::new(|| re(r"\btask (T\d+[a-z]?)\b"));
const PLAN_REVIEW: &str = "MODE 4: PLAN REVIEW";

fn group(pattern: &Regex, text: &str) -> Option<String> {
    pattern
        .captures(text)
        .ok()
        .flatten()
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_owned())
}

// The landing asking: its feature's directory name and the tasks it lands, both empty for a refusal no landing asks (the push).
pub struct Landing<'a> {
    pub feature: &'a str,
    pub tasks: Vec<&'a str>,
}

// Has `feature`'s `tasks.md` an open line (`- [ ] T5 ...`) for `task`? Since 451 T231 a plan review is left to its task's landing
// only while it has one: read as "ticked in neither file", a withdrawn or renumbered task was open for ever, and once the push's write
// left it too (451 T231) its row would never be written.
fn open(repo: &Path, feature: &str, task: &str) -> bool {
    // read whole, a rolled-over tasks.md's parts too (477 T330)
    let text = l7r_records::features::archive::tasks_parts::full(&l7r_gate_core::spec_dir::dir(
        repo, feature,
    ));
    text.lines().any(|line| {
        line.strip_prefix("- [ ] ")
            .is_some_and(|rest| rest.split_whitespace().next() == Some(task))
    })
}

// A plan review's `feature` (a directory's name) and `task` where the task stands now (489 T27, plan D10 (b)): the directory of the
// feature the map moved it to and its id there, a review dispatched before the move naming its old slug; as named where nothing moved
// it, or no one directory holds the number it moved to.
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
    // No open task's that can be read: owed here, whoever asks.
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

// Each owed pass with whose it is; `transcripts` is where the passes' transcripts and meta files are found.
#[must_use]
pub fn sides(
    owed: &[Pass],
    repo: &Path,
    transcripts: &Path,
    landing: &Landing,
) -> Vec<(Pass, Side)> {
    sides_in(owed, repo, &mut Transcripts::new(transcripts), landing)
}

// [`sides`], the transcripts asked of the run's own index (477 T322, `settle.rs`'s [`Transcripts`]).
fn sides_in<'a>(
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

// The owed passes a refusal counts, and the open tasks (`<feature> <task>`, once each, in order) whose landings or sessions write the
// rest.
#[must_use]
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only
pub(super) fn split<'a>(
    owed: &[Pass],
    repo: &'a Path,
    transcripts: &mut Transcripts<'a>,
    landing: &Landing,
) -> (Vec<Pass>, Vec<String>) {
    let (mut kept, mut left) = (Vec::new(), Vec::new());
    for (p, side) in sides_in(owed, repo, transcripts, landing) {
        match side {
            Side::Left(whose) if !left.contains(&whose) => left.push(whose),
            Side::Left(_) => {}
            Side::Own | Side::Unowned => kept.push(p),
        }
    }
    (kept, left)
}

// As [`split`], for a refusal that is the lane's (461 T122, `lane.rs`) or a hand-in's (461 T124, `hand_in.rs`, the tasks handed in its
// batch): only the passes of the batch's own tasks are counted, another
// open task's are left as there, and the rest - tied to none of the batch's tasks, the session's own - are counted, left to the
// session's own push.
#[must_use]
pub(super) fn split_lane<'a>(
    owed: &[Pass],
    repo: &'a Path,
    transcripts: &mut Transcripts<'a>,
    landing: &Landing,
) -> (Vec<Pass>, Vec<String>, usize) {
    let (mut kept, mut left, mut session) = (Vec::new(), Vec::new(), 0);
    for (p, side) in sides_in(owed, repo, transcripts, landing) {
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

#[cfg(test)]
mod tests;
