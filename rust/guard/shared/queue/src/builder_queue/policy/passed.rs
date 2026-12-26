// THE WORK PASSED OVER: every place the ranking drops an open task it would else offer says so here, except where the task is in
// a tree, on a queue line or handed in, one [`Passed`] each - its feature not put forward, a ruling, a parked stage or a wait
// holding it, a held tree it overlaps - and a reader that names no pick lists them by reason ([`summary`]). Else `make
// builder-next` could print a free slot beside dozens of open tasks and name neither a pick nor a reason. Beside them stands the
// work set aside by the sizing rule.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::super::Entry;
use super::Board;

// An open task the ranking would offer but for one reason (the module's doc).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Passed {
    // As a reader names it: `467 T25`.
    pub name: String,
    // Why, in one clause.
    pub why: String,
}

// THE GM'S GO NOT YET GIVEN: each piece of `out` with a task the clone at `clone` holds by `make pool-hold`
// ([`l7r_lane::pool_hold`]) dropped, said in `passed` with its reason; a lane repair stays, held by its id alone in the repairs'
// offer (`repairs::set_aside`). A held task whose box is ticked is lifted from the hold first ([`ticked`]): its go is moot.
// Beside the hold, a piece a `SCHED_OK` passed over is dropped while its command and hand-ins read as the pass kept them
// (`crate::sched_pass`; its own record, said as set aside, never as held for the GM's go) - its state read with the owed repairs
// and the held pool trees the pass's line names (`remember::Waits`, over the pool's trees `held`), so a pick set aside for a
// repair holding no tree is offered again once that repair holds its tree, and one set aside for a busy tree once that tree
// frees. A task a process reviewer's note holds is passed over as a hold too, said with its note
// ([`l7r_lane::pool_hold::reviewer`]).
// PROCESS: BUILDER_SCHEDULING_POLICY.pass_kept
pub(super) fn held_over(
    out: &mut Vec<super::Work>,
    clone: &std::path::Path,
    reads: &super::super::Reads,
    held: &[l7r_text::builder_pool::Tree],
    passed: &mut Vec<Passed>,
) {
    let common = super::super::common_of(clone);
    // the file first, so that a hold set between the two reads is not taken for one past its end
    let recorded = l7r_lane::pool_hold::recorded(&common);
    let mut holds = holds(clone, &common);
    // a ticked task's hold is lifted, or it would stand though the work is done
    let (done, open): (Vec<_>, Vec<_>) = recorded
        .into_iter()
        .partition(|h| ticked(clone, reads, &h.name));
    // PROCESS: `POOL_TREES_KEPT_BUSY.decision_clears`
    // an open one's hold past its time or its conditions is ended in the file too, for make builder-next to say
    let past: Vec<_> = open.into_iter().filter(|h| !holds.contains(h)).collect();
    let _ = l7r_lane::pool_hold::ended::sweep(&common, &past);
    let done: Vec<String> = done.into_iter().map(|h| h.name).collect();
    if !done.is_empty() {
        let _ = l7r_lane::pool_hold::clear(&common, &done);
        holds.retain(|h| !done.contains(&h.name));
    }
    // a `SCHED_OK`'s pass stands while its pick reads the same; a ticked task's pass is ended as its hold is
    let mut sched = crate::sched_pass::read(&common);
    // and a lapsed pass is ended too, so `make pool-hold` lists none that stands no more
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds"
    )]
    let now = l7r_os::iso::now() as u64;
    let lapsed = crate::sched_pass::lapsed(&sched, now);
    let done: Vec<String> = sched
        .iter()
        .filter(|p| lapsed.contains(&p.name) || ticked(clone, reads, &p.name))
        .map(|p| p.name.clone())
        .collect();
    if !done.is_empty() {
        let _ = crate::sched_pass::clear(&common, &done);
        sched.retain(|p| !done.contains(&p.name));
    }
    // the hand-ins' states over the ranking's logs, never parsed again; read only where a pass names the work
    let mut hand_ins = super::super::remember::HandIns::new(clone, reads.hand_ins(), reads.lane());
    // a pass's state with the owed repairs and the held pool trees its line names
    let mut waits = super::super::remember::Waits::new(&common, held);
    // the reviewer notes' holds, read once a ranking (a ticked task is offered no more anyway)
    let reviewer = l7r_lane::pool_hold::reviewer::read(clone);
    out.retain(|w| {
        if matches!(w.source, super::Source::Repair(_)) {
            return true;
        }
        // a hold is `make pool-hold`'s alone, never a `SCHED_OK`'s pass
        let found = w
            .tasks
            .iter()
            .find_map(|t| l7r_lane::pool_hold::holding(&holds, &format!("{} {t}", w.key)));
        // a task a process reviewer's note holds, passed over as a pool hold is, with its note
        let noted = || {
            w.tasks
                .iter()
                .find_map(|t| l7r_lane::pool_hold::holding(&reviewer, &format!("{} {t}", w.key)))
        };
        let why = if let Some(h) = found {
            h.said("held for the GM's go", "")
        } else if let Some(h) = noted() {
            h.reason.clone()
        } else {
            let pass = w.tasks.iter().find_map(|t| {
                let name = format!("{} {t}", w.key);
                // the state read with the owed repairs and the held trees the pass's own line names
                let p = sched.iter().find(|p| p.name == name)?;
                let state = hand_ins.state(&w.key, t, &w.command) + &waits.on(&p.line);
                crate::sched_pass::standing(&sched, &name, &state)
            });
            let Some(p) = pass else {
                return true;
            };
            p.said()
        };
        passed.push(Passed {
            name: w.name(),
            why,
        });
        false
    });
}

// The holds `make pool-hold` set under `common` that still stand, one on conditions while any is unmet in the clone at `clone`
// ([`crate::builder_queue::hold_on`]), each one until a time telling the kept ranking when it lifts itself
// ([`super::kept::lapses_at`]): every reader of the hold in the queue asks this.
pub(in crate::builder_queue) fn holds(
    clone: &std::path::Path,
    common: &std::path::Path,
) -> Vec<l7r_lane::pool_hold::Held> {
    // read once a ranking, whose steps ask it five times; the lapses are told at each ask, since each walk under way keeps its own
    let held = crate::builder_queue::memo::kept("standing holds", clone, || {
        let mut held = l7r_lane::pool_hold::read(common);
        held.retain(|h| crate::builder_queue::hold_on::stands(clone, common, h));
        held
    });
    for at in held.iter().filter_map(|h| h.until) {
        super::kept::lapses_at(at);
    }
    held
}

// How the reason of a piece `make pool-hold` holds for the GM's go opens ([`l7r_lane::pool_hold::Held::said`]), which [`gm_held`] reads it by.
const GM_HELD: &str = "held for the GM's go, make pool-hold";

// How many pieces of `passed` the GM's go holds (`make pool-hold`, a question of his among its conditions too; a reviewer's note, a `SCHED_OK`'s pass or a hold until a time is none of his). A
// piece that overlaps a held tree is not among them, since the overlap is asked first, except an unlisted blocking or detection
// task, which no overlap holds back.
#[must_use]
pub fn gm_held(passed: &[Passed]) -> usize {
    let his = |p: &&Passed| p.why.starts_with(GM_HELD) || p.why.starts_with("held on GM:");
    passed.iter().filter(his).count()
}

// Whether the task a hold names (`468 T149`) is ticked in its feature under `clone`: its box `[x]` in `tasks.md` (as the ranking
// reads it) or archived in `tasks-done.md`. A lane repair's id, or a feature the clone lacks, is never ticked.
fn ticked(clone: &std::path::Path, reads: &super::super::Reads, name: &str) -> bool {
    let Some((key, task)) = name.split_once(' ') else {
        return false;
    };
    let Some(dir) = super::dir_of(clone, key) else {
        return false;
    };
    // tasks-done.md is read where tasks.md is (staging's at `staged`), and a rolled-over tasks.md whole, as the board reads them
    let open =
        l7r_records::features::archive::tasks_parts::full_with(&|n| Some(reads.spec(&dir, n)));
    let text = open + "\n" + &reads.done(&dir);
    text.lines().map(str::trim_start).any(|l| {
        l.strip_prefix("- [x] ")
            .or_else(|| l.strip_prefix("- [X] "))
            .and_then(|l| l.split_whitespace().next())
            == Some(task)
    })
}

// The most tasks [`summary`] names under one reason before it counts the rest (a CONVENTION: a line a reader takes in at once).
pub const NAMED: usize = 8;

// `passed` grouped by reason, a line each under `pad`: its count, its first [`NAMED`] tasks and how many more.
#[must_use]
pub fn summary(passed: &[Passed], pad: &str) -> String {
    let mut by: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for p in passed {
        by.entry(&p.why).or_default().push(&p.name);
    }
    let mut out = String::new();
    for (why, names) in by {
        let more = names.len().saturating_sub(NAMED);
        let tail = if more > 0 {
            format!(" and {more} more")
        } else {
            String::new()
        };
        let shown = names
            .iter()
            .take(NAMED)
            .copied()
            .collect::<Vec<_>>()
            .join(", ");
        let _ = writeln!(
            out,
            "{pad}{} passed over - {why}: {shown}{tail}",
            names.len()
        );
    }
    out
}

// A piece of work the ranking sets aside, a READY entry or an unlisted task: its own command is one `make builder-brief`'s sizing
// refuses, so naming it the pick would only send every brief past it on `SCHED_OK`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Unsized {
    // As a reader names it: `462 T533`.
    pub name: String,
    // The command that would hand it out, which the brief refuses.
    pub command: String,
    // The sizing refusal's reason, in one clause.
    pub why: String,
}

// The sizing refusal `e`'s own command earns of the brief: [`l7r_lane_facts::builder_brief::oversize`] of its kind, jobs and measures;
// none where the brief takes it. NOT a `fix` whose line names a new mechanism: that test misreads lines (a quoted phrase, `make
// -C`), so such an entry stays READY and named, FLAGGED with its build-half command and its `SIZING_OK` escape.
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.sized_first
pub(super) fn refusal(e: &Entry, facts: &crate::builder_queue::Facts) -> Option<String> {
    let jobs = if e.jobs.is_empty() {
        1
    } else {
        e.jobs.parse().unwrap_or(0)
    };
    let most = facts
        .jobs_max
        .unwrap_or(l7r_lane_facts::builder_brief::JOBS_MAX);
    l7r_lane_facts::builder_brief::oversize(&e.kind, jobs, &e.measures, most)
        .map(l7r_lane_facts::builder_brief::Oversize::said)
}

// THE READY ENTRIES SET ASIDE: each board's free entry whose own command the brief's sizing refuses, with why, in the boards'
// order - named by every reader beside the ranking, so the session mends the line (`make queue-add`) or splits it.
// PROCESS: `POOL_TREES_KEPT_BUSY.oversized_set_aside`
#[must_use]
pub fn set_aside(boards: &[Board]) -> Vec<Unsized> {
    let mut out = Vec::new();
    for b in boards {
        for &i in &b.next.free {
            let e = &b.entries[i];
            if let Some(why) = refusal(e, &b.facts) {
                out.push(Unsized {
                    name: format!("{} {}", b.key, e.name()),
                    command: e.command(&b.key),
                    why,
                });
            }
        }
    }
    out
}

// THE UNLISTED TASKS SET ASIDE THE SAME WAY: each unlisted piece of `work` whose own command the brief's sizing refuses, taken
// out of it, with why. Left in as the pick, such a task is refused at every brief, and each task below it is refused as a
// departure from it, while a tree stands free.
// PROCESS: `POOL_TREES_KEPT_BUSY.oversized_set_aside`
pub(super) fn unlisted_aside(work: &mut Vec<super::Work>) -> Vec<Unsized> {
    let mut out = Vec::new();
    work.retain(|w| {
        let why = match w.source {
            super::Source::Unlisted(_) => command_refusal(&w.command),
            _ => None,
        };
        let kept = why.is_none();
        out.extend(why.map(|why| Unsized {
            name: w.name(),
            command: w.command.clone(),
            why,
        }));
        kept
    });
    out
}

// The sizing refusal an unlisted task's `command` earns of its `KIND=` and `MEASURES=` (its brief names no `JOBS=`); none where the
// brief takes it, or it is no brief (a tick-only task's `make tick`).
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.sized_first
fn command_refusal(command: &str) -> Option<String> {
    let words = command.strip_prefix("make builder-brief ")?;
    let of = |name: &str| {
        words
            .split_whitespace()
            .find_map(|w| w.strip_prefix(name))
            .unwrap_or_default()
    };
    l7r_lane_facts::builder_brief::oversize(of("KIND="), 1, of("MEASURES="), 1)
        .map(l7r_lane_facts::builder_brief::Oversize::said)
}
