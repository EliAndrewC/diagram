// THE WORK PASSED OVER (470 T68, found 2026-12-02): `make builder-next` printed a free slot, the stepped count and its queues'
// lines, and named no pick and no reason, while 467 T25 and some 80 other open tasks stood. Every place the ranking drops an open
// task it would else offer now says so here, one [`Passed`] each - its feature not put forward, a ruling, a parked stage or a wait
// holding it, a held tree it overlaps - and a reader that names no pick lists them by reason ([`summary`]). Beside them the READY
// entries set aside by the sizing rule (461 T200), moved here from `policy.rs` for its size.
// GUARD_EDIT_OK: feature 470 T68 - the work passed over, with why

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

// GUARD_EDIT_OK: feature 468 T130 - a task the session holds for the GM's go (make pool-hold) is passed over, said with its reason
// THE GM'S GO NOT YET GIVEN (468 T130): each piece of `out` with a task the clone at `clone` holds by `make pool-hold`
// ([`l7r_lane::pool_hold`]) dropped, said in `passed` with its reason; a lane repair stays, held by its id alone in the repairs' offer
// (`repairs::set_aside`). A held task whose box is ticked is lifted from the hold first (470 T151, [`ticked`]): its go is moot.
// Beside the hold, a piece a `SCHED_OK` passed over is dropped while its command and hand-ins read as the pass kept them
// (`crate::sched_pass`, 470 T158; its own record, said as set aside, never as held for the GM's go) - its state read with the
// owed repairs the pass's line names (477 T18, `remember::Waits`, over the pool's trees `held`), so a pick set aside for a repair
// holding no tree is offered again once that repair holds its tree. A task a process reviewer's note holds is passed over as a
// hold too, said with its note (477 T283, [`l7r_lane::pool_hold::reviewer`]).
// GUARD_EDIT_OK: feature 477 T18 - the pool's trees taken in, so a pass's state reads the owed repairs its line names
// PROCESS: BUILDER_SCHEDULING_POLICY.pass_kept
pub(super) fn held_over(
    out: &mut Vec<super::Work>,
    clone: &std::path::Path,
    reads: &super::super::Reads,
    held: &[l7r_base::builder_pool::Tree],
    passed: &mut Vec<Passed>,
) {
    let common = super::super::common_of(clone);
    let mut holds = l7r_lane::pool_hold::read(&common);
    // GUARD_EDIT_OK: feature 470 T151 - a ticked task's hold lifted (468 T149 and 470 T104 held from 2026-12-04 though done)
    let done: Vec<String> = holds
        .iter()
        .filter(|h| ticked(clone, reads, &h.name))
        .map(|h| h.name.clone())
        .collect();
    if !done.is_empty() {
        let _ = l7r_lane::pool_hold::clear(&common, &done);
        holds.retain(|h| !done.contains(&h.name));
    }
    // GUARD_EDIT_OK: feature 470 T158 - a SCHED_OK's pass, kept in sched-pass.json, stands while its pick reads the same; a ticked
    // task's pass ended as its hold is
    let mut sched = crate::sched_pass::read(&common);
    // 477 T240: and a lapsed pass ended too, so make pool-hold lists none that stands no more
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds"
    )]
    let now = l7r_base::iso::now() as u64;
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
    // 470 T145: the hand-ins' states over the ranking's logs, never parsed again; read only where a pass names the work
    let mut hand_ins =
        super::super::remember::HandIns::new(&common, reads.hand_ins(), reads.lane()); // GUARD_EDIT_OK: 477 T377
                                                                                       // GUARD_EDIT_OK: feature 477 T18 - a pass's state with the owed repairs its line names (read only where a line names an r<n>)
    let mut waits = super::super::remember::Waits::new(&common, held);
    // GUARD_EDIT_OK: feature 477 T283 - the reviewer notes' holds, read once a ranking (a ticked task is offered no more anyway)
    let reviewer = l7r_lane::pool_hold::reviewer::read(clone);
    out.retain(|w| {
        if matches!(w.source, super::Source::Repair(_)) {
            return true;
        }
        // GUARD_EDIT_OK: feature 470 T151 - a hold is make pool-hold's alone, no SCHED_OK's remembered state (468 T163 retired)
        let found = w
            .tasks
            .iter()
            .find_map(|t| l7r_lane::pool_hold::holding(&holds, &format!("{} {t}", w.key)));
        // GUARD_EDIT_OK: feature 477 T283 - a task a process reviewer's note holds, passed over as a pool hold, with its note
        let noted = || {
            w.tasks
                .iter()
                .find_map(|t| l7r_lane::pool_hold::holding(&reviewer, &format!("{} {t}", w.key)))
        };
        let why = if let Some(h) = found {
            format!("{GM_HELD} ({}; make pool-hold CLEAR=1 lifts it)", h.reason)
        } else if let Some(h) = noted() {
            h.reason.clone()
        } else {
            let pass = w.tasks.iter().find_map(|t| {
                let name = format!("{} {t}", w.key);
                // GUARD_EDIT_OK: feature 477 T18 - the state read with the owed repairs the pass's own line names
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

// How the reason of a piece `make pool-hold` holds opens ([`held_over`]), which [`gm_held`] reads it by.
const GM_HELD: &str = "held for the GM's go, make pool-hold";

// GUARD_EDIT_OK: feature 489 T73 - adding an operation, the work held for the GM's go counted for the runner's line on a list running dry
// How many pieces of `passed` the GM's go holds (`make pool-hold`; a reviewer's note or a `SCHED_OK`'s pass is none of his): each
// overlaps no held tree, since the overlap is asked before the hold.
#[must_use]
pub fn gm_held(passed: &[Passed]) -> usize {
    passed.iter().filter(|p| p.why.starts_with(GM_HELD)).count()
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
    // GUARD_EDIT_OK: feature 477 T22 - tasks-done.md read where tasks.md is (staging's at staged), as the board reads them
    // GUARD_EDIT_OK: 477 T330 a rolled-over tasks.md read whole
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

// A READY entry the ranking sets aside (461 T200): its own command is one `make builder-brief`'s sizing refuses, so naming it the
// pick would only send every brief past it on `SCHED_OK`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Unsized {
    // As a reader names it: `462 T533`.
    pub name: String,
    // The command its queue line gives, which the brief refuses.
    pub command: String,
    // The sizing refusal's reason, in one clause.
    pub why: String,
}

// The sizing refusal `e`'s own command earns of the brief (461 T200): [`l7r_lane::builder_brief::oversize`] of its kind, jobs and
// measures; none where the brief takes it. NOT a `fix` whose line names a new mechanism: that test misreads lines (a quoted phrase,
// `make -C`), so such an entry stays READY and named, FLAGGED with its build-half command and its `SIZING_OK` escape (451 T412).
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.sized_first
pub(super) fn refusal(e: &Entry) -> Option<String> {
    let jobs = if e.jobs.is_empty() {
        1
    } else {
        e.jobs.parse().unwrap_or(0)
    };
    l7r_lane::builder_brief::oversize(&e.kind, jobs, &e.measures)
        .map(l7r_lane::builder_brief::Oversize::said)
}

// THE READY ENTRIES SET ASIDE (461 T200): each board's free entry whose own command the brief's sizing refuses, with why, in the
// boards' order - named by every reader beside the ranking, so the session mends the line (`make queue-add`) or splits it.
#[must_use]
pub fn set_aside(boards: &[Board]) -> Vec<Unsized> {
    let mut out = Vec::new();
    for b in boards {
        for &i in &b.next.free {
            let e = &b.entries[i];
            if let Some(why) = refusal(e) {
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

// GUARD_EDIT_OK: feature 499 T17 - adding an operation, an unlisted task whose own brief the sizing refuses set aside
// THE UNLISTED TASKS SET ASIDE THE SAME WAY (499 T17): each unlisted piece of `work` whose own command the brief's sizing refuses,
// taken out of it, with why. WHY: on 2026-12-20 from 15:36Z the run list's 494 T98, its line read as seven things measured, was
// refused about once a minute, and each task below it as a departure from that pick, a tree standing free.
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
    l7r_lane::builder_brief::oversize(of("KIND="), 1, of("MEASURES="))
        .map(l7r_lane::builder_brief::Oversize::said)
}
