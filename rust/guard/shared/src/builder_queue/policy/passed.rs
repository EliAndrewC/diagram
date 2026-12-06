//! THE WORK PASSED OVER (470 T68, found 2026-12-02): `make builder-next` printed a free slot, the stepped count and its queues'
//! lines, and named no pick and no reason, while 467 T25 and some 80 other open tasks stood. Every place the ranking drops an open
//! task it would else offer now says so here, one [`Passed`] each - its feature not put forward, a ruling, a parked stage or a wait
//! holding it, a held tree it overlaps - and a reader that names no pick lists them by reason ([`summary`]). Beside them the READY
//! entries set aside by the sizing rule (461 T200), moved here from `policy.rs` for its size.
// GUARD_EDIT_OK: feature 470 T68 - the work passed over, with why

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::super::Entry;
use super::Board;

/// An open task the ranking would offer but for one reason (the module's doc).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passed {
    /// As a reader names it: `467 T25`.
    pub name: String,
    /// Why, in one clause.
    pub why: String,
}

// GUARD_EDIT_OK: feature 468 T130 - a task the session holds for the GM's go (make pool-hold) is passed over, said with its reason
/// THE GM'S GO NOT YET GIVEN (468 T130): each piece of `out` with a task the clone at `clone` holds by `make pool-hold`
/// ([`crate::pool_hold`]) dropped, said in `passed` with its reason - a `SCHED_OK` remembered there while the work's command reads the
/// same with its hand-ins (468 T163, T173); a lane repair stays, held by its id alone in the repairs' offer (`repairs::set_aside`).
pub(super) fn held_over(
    out: &mut Vec<super::Work>,
    clone: &std::path::Path,
    reads: &super::super::Reads,
    passed: &mut Vec<Passed>,
) {
    let common = super::super::common_of(clone);
    let hold = crate::pool_hold::read(&common);
    // GUARD_EDIT_OK: feature 468 T173 - the state read as remember wrote it, its hand-ins with its command (tier finding f238)
    // 470 T145: over the ranking's logs, never parsed again
    let mut hand_ins = super::super::remember::HandIns::new(&common, reads.pool(), reads.lane());
    out.retain(|w| {
        // GUARD_EDIT_OK: feature 468 T163 - a remembered SCHED_OK stands while the work's state reads the same
        let found = w.tasks.iter().find_map(|t| {
            crate::pool_hold::holding(&hold, &format!("{} {t}", w.key))
                .filter(|h| h.state.is_empty() || h.stands(&hand_ins.state(&w.key, t, &w.command)))
        });
        let Some(h) = found.filter(|_| !matches!(w.source, super::Source::Repair(_))) else {
            return true;
        };
        passed.push(Passed {
            name: w.name(),
            why: format!(
                "held for the GM's go, make pool-hold ({}; make pool-hold CLEAR=1 lifts it)",
                h.reason
            ),
        });
        false
    });
}

/// The most tasks [`summary`] names under one reason before it counts the rest (a CONVENTION: a line a reader takes in at once).
pub const NAMED: usize = 8;

/// `passed` grouped by reason, a line each under `pad`: its count, its first [`NAMED`] tasks and how many more.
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

/// A READY entry the ranking sets aside (461 T200): its own command is one `make builder-brief`'s sizing refuses, so naming it the
/// pick would only send every brief past it on `SCHED_OK`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unsized {
    /// As a reader names it: `462 T533`.
    pub name: String,
    /// The command its queue line gives, which the brief refuses.
    pub command: String,
    /// The sizing refusal's reason, in one clause.
    pub why: String,
}

/// The sizing refusal `e`'s own command earns of the brief (461 T200): [`crate::builder_brief::oversize`] of its kind, jobs and
/// measures; none where the brief takes it. NOT a `fix` whose line names a new mechanism: that test misreads lines (a quoted phrase,
/// `make -C`), so such an entry stays READY and named, FLAGGED with its build-half command and its `SIZING_OK` escape (451 T412).
pub(super) fn refusal(e: &Entry) -> Option<String> {
    let jobs = if e.jobs.is_empty() {
        1
    } else {
        e.jobs.parse().unwrap_or(0)
    };
    crate::builder_brief::oversize(&e.kind, jobs, &e.measures)
        .map(crate::builder_brief::Oversize::said)
}

/// THE READY ENTRIES SET ASIDE (461 T200): each board's free entry whose own command the brief's sizing refuses, with why, in the
/// boards' order - named by every reader beside the ranking, so the session mends the line (`make queue-add`) or splits it.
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
