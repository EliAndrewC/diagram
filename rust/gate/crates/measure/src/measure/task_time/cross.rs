//! A TASK'S WAIT ON A LANDING (feature 451 T510; the GM 2026-11-27: "the denominators should just be totally separate except to the
//! degree that things in one category actually are blocking things in the other category"): the report's window is two sides, the
//! tasks' and the landings' (the second tier), each its own denominator, and this is the one figure that crosses - the minutes a
//! task's work waited because a landing held the session - booked into the tasks' side's blocking.
//!
//! WHY. Over 2026-11-27T02:00Z to 14:29Z the window's one table put the second tier at 568.3 of 680.0 working blocking minutes
//! (83.6%), every other row a percentage of the same total, while the pool trees were busy 93%, 98% and 83% of the window: the
//! landings' blocking is the session's own clock, and only part of it held a task back.
//!
//! THE SOURCES, each read from a record:
//! - A FREE POOL TREE NOT HANDED OUT WHILE A LANDING RAN (the pool's log, `builder-pool.log`, every clone's, [`super::held::holds`];
//!   the landings' spans, each attempt's `land` `end` line, `t0` to `t1`): each second of a landing's span, the trees standing free
//!   from a holder's release to the tree's next handout or, with none logged, the window's end, at most the open builder places
//!   (each second the count the pool's latest handout line at or before it names - its `builders`, written since 461 T189 - and
//!   before any line names one `L7R_BUILDERS`, by default the pool's own settled count `l7r_shared::builder_queue::BUILDERS`; less
//!   the trees held then. 461 T189: read from the knob at report time alone, the stretch at three builders of 2026-11-27 10:00Z to
//!   13:00Z read 81.6 min at the new default 4 against 16.9 at 3; the row names the counts it ran at - 461 T167: a copy of 3 here read 0.0 min at 3.95 trees held by construction, the night of
//!   2026-11-27 02:00Z to 07:00Z, so the row could not compare three builders with four). A span with no later handout counts to the window's end (461 T33): ended
//!   at the next handout alone, a closed window's figure grew as later handouts reached the log (2026-11-27T02:00Z to 14:29Z read
//!   32.3 min at 14:40Z and 53.7 at 17:55Z), so a tree freed and never retaken counts too, held under the places left open.
//! - A HANDOUT REFUSED WHILE ITS TASK'S DONE COMMIT WAS NOT CARRIED (451 T398: `make builder-tree` refuses it and writes nothing to the
//!   pool's log): a main session's `make builder-tree` or `make builder-brief` that failed (its `PostToolUseFailure` line), its
//!   task (the command's `T=`) with a `done` row in the pool's log before it and no carry of it since, from the refusal to the task's
//!   next handout or carry, else the window's end.
//!
//! The pool's log is one a clone (its worktrees share the clone's git directory), so its holds and the clone's landings are one
//! pool's; a second clone's log, read beside it, is counted the same way.
//!
//! Counted once a second, the larger of the two there (a refused closing half and the tree it would take are one wait).
//!
//! NOT INSIDE A SOFT-CAP WINDOW (471 T20): a second inside any main session's soft-cap window (471 T15, `book/capped.rs`, from its stop
//! to its raise) counts in neither source - the cap held the handouts, not the landing - and what the figure would have counted
//! there is said apart ([`Cross::capped`]). Any session's window, since the pool is the clone's and the cap the account's.
//!
//! NOT IN THE RECORDS, said on the report's line: whether the queue held a READY entry while a tree stood free (its states are computed
//! when asked and never logged, so the first source is an upper bound: a free tree is taken to have had work waiting); a
//! refusal's reason (only the transcript's tool result says it); a builder's resume held by a gate (no record ties a message's
//! delivery to a landing); and a builder's wait on a build slot a gate held, booked on the tasks' side already as `waiting on a build
//! slot`, so not counted again.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use super::super::events::{is, or_s, re, ts, Event};
use super::super::where_time::columns::Runs;
use super::book::Batch;
use super::held::{holder, Hold};
use super::tiers::{Carry, Take};

static TASK: LazyLock<Regex> = LazyLock::new(|| re(r#"\sT=["']?([^\s"',]+)"#));

/// The open builder places when `L7R_BUILDERS` names none: the pool's own settled count, read from it, never a copy (461 T167).
pub const CAP: usize = l7r_shared::builder_queue::BUILDERS;

/// The figure and its sources, in seconds.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Cross {
    /// A free pool tree not handed out while a landing ran.
    pub idle: f64,
    /// A handout refused while its task's done commit was not carried.
    pub refused: f64,
    /// How many handouts were refused so.
    pub n_refused: usize,
    /// The row's figure: each second once, the larger source there.
    pub both: f64,
    /// The builder places read where no handout line names a count (`L7R_BUILDERS` or the settled count).
    pub cap: usize,
    /// The window's seconds at each count of builder places: the count, whether a handout line logged it, the seconds (461 T189).
    pub ran: Vec<(usize, bool, f64)>,
    /// Pool trees held, each second once a tree: the window's tree-seconds (451 T532).
    pub held: f64,
    /// What [`Cross::both`] would have counted inside a soft-cap window, cut out of it (471 T20).
    pub capped: f64,
}

impl Cross {
    /// `other`'s figures added to these (a column of `make tier-counts` summing its pieces), its counts' seconds with them.
    pub fn add(&mut self, other: &Self) {
        self.both += other.both;
        self.idle += other.idle;
        self.refused += other.refused;
        self.n_refused += other.n_refused;
        self.held += other.held;
        self.capped += other.capped;
        for &(n, logged, secs) in &other.ran {
            self.count(n, logged, secs);
        }
    }

    /// `secs` more at `n` places, `logged` or not.
    fn count(&mut self, n: usize, logged: bool, secs: f64) {
        match self
            .ran
            .iter_mut()
            .find(|(m, l, _)| (*m, *l) == (n, logged))
        {
            Some(r) => r.2 += secs,
            None => self.ran.push((n, logged, secs)),
        }
    }
}

/// The counts the window ran at, as the row and the tier-counts cell name them: `4 for 120.0 min, 3 unlogged for 60.0 min`.
#[must_use]
pub fn ran_said(ran: &[(usize, bool, f64)]) -> String {
    if ran.is_empty() {
        return "none read".to_owned();
    }
    ran.iter()
        .map(|(n, logged, secs)| {
            let how = if *logged { "" } else { " unlogged" };
            format!("{n}{how} for {} min", super::m(*secs))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The counts of builder places the window ran at, for the table's row: `4`, or `3, 4 unlogged`; [`Cross::cap`] where none was read.
#[must_use]
pub fn places(c: &Cross) -> String {
    if c.ran.is_empty() {
        return c.cap.to_string();
    }
    c.ran
        .iter()
        .map(|(n, logged, _)| {
            if *logged {
                n.to_string()
            } else {
                format!("{n} unlogged")
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Each handout line of the pool logs `texts` that names its builder count (`builders`, 461 T189): when, and the count, in time
/// order.
#[must_use]
pub fn places_in(texts: &[String]) -> Vec<(f64, usize)> {
    let mut out = Vec::new();
    for text in texts {
        for v in text
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        {
            let field = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
            let n = v.get("builders").and_then(Value::as_u64);
            let opens = super::held::opens(&field("event"), &holder(&field("detail")).1);
            if let (true, Some(n), Ok(at)) = (opens, n, ts(&field("utc"))) {
                out.push((at, usize::try_from(n).unwrap_or(usize::MAX)));
            }
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

/// One task's done commits: when, and the tasks the `done` row names.
pub type Done = (f64, Vec<String>);

/// Every `done` row of the pool logs of `bases`, each log read once.
#[must_use]
pub fn dones(bases: &[PathBuf]) -> Vec<Done> {
    dones_in(&super::held::logs(bases))
}

/// Every `done` row of the pool logs `texts` ([`super::held::logs`]).
#[must_use]
pub fn dones_in(texts: &[String]) -> Vec<Done> {
    let mut out = Vec::new();
    for text in texts {
        for v in text
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        {
            let field = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
            if let (true, Ok(at)) = (field("event") == "done", ts(&field("utc"))) {
                out.push((at, holder(&field("detail")).1));
            }
        }
    }
    out
}

/// What the refusals are read from.
pub struct Records<'a> {
    /// The window's runs.
    pub runs: &'a Runs,
    /// The stream's lines (a failed call's `PostToolUseFailure`).
    pub stream: &'a [Event],
    /// Each call's command.
    pub commands: &'a std::collections::HashMap<String, String>,
    /// The pool's `done` rows.
    pub dones: &'a [Done],
    /// The pool's handouts.
    pub takes: &'a [Take],
    /// The carries found.
    pub carried: &'a [Carry],
}

/// Each refused handout's wait, `(from, to)` (the module's doc, its second source), `hi` the window's end.
#[must_use]
pub fn refusals(r: &Records, hi: f64) -> Vec<(f64, f64)> {
    let failed: HashSet<String> = r
        .stream
        .iter()
        .filter(|e| is(e, "ev", "PostToolUseFailure"))
        .map(|e| or_s(e, "id"))
        .collect();
    let mut out = Vec::new();
    for run in r.runs.runs.iter().filter(|x| {
        x.by.is_empty()
            && failed.contains(&x.id)
            && x.makes
                .iter()
                .any(|m| m == "builder-tree" || m == "builder-brief")
    }) {
        let command = r.commands.get(&run.id).map_or("", String::as_str);
        let Ok(Some(c)) = TASK.captures(command) else {
            continue;
        };
        let task = c[1].to_owned();
        let names = |d: &str| holder(d).1.contains(&task);
        let carried = |from: f64, to: f64| {
            r.carried
                .iter()
                .any(|(_, t, d)| names(d) && from <= *t && *t <= to)
        };
        let Some(done) = r
            .dones
            .iter()
            .filter(|(t, tasks)| *t <= run.t0 && tasks.contains(&task))
            .map(|(t, _)| *t)
            .reduce(f64::max)
        else {
            continue;
        };
        if carried(done, run.t0) {
            continue;
        }
        let next = r
            .takes
            .iter()
            .filter(|(t, _, d)| *t > run.t0 && names(d))
            .map(|(t, _, _)| *t)
            .chain(
                r.carried
                    .iter()
                    .filter(|(_, t, d)| *t > run.t0 && names(d))
                    .map(|(_, t, _)| *t),
            )
            .fold(hi, f64::min);
        out.push((run.t0, next));
    }
    out
}

/// Each tree's free spans, `(from, to)`: from a release to the tree's next handout, or open (`to` infinite, clipped at the window's
/// end by [`measure`]) where none follows (461 T33).
fn gaps(holds: &[Hold]) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    let mut trees: Vec<&str> = holds.iter().map(|h| h.tree.as_str()).collect();
    trees.sort_unstable();
    trees.dedup();
    for tree in trees {
        let mut mine: Vec<&Hold> = holds.iter().filter(|h| h.tree == tree).collect();
        mine.sort_by(|a, b| a.from.total_cmp(&b.from));
        for (i, h) in mine.iter().enumerate() {
            let next = mine.get(i + 1).map_or(f64::INFINITY, |n| n.from);
            if h.until.is_finite() && h.until < next {
                out.push((h.until, next));
            }
        }
    }
    out
}

/// The figure (the module's doc) over the window `(lo, hi)`, `cap` the builder places throughout.
#[must_use]
pub fn measure(
    holds: &[Hold],
    batches: &[Batch],
    refused: &[(f64, f64)],
    window: (f64, f64),
    cap: usize,
) -> Cross {
    measure_at(holds, batches, (refused, &[]), window, (cap, &[]))
}

/// Spans of time `(from, until)`, seconds.
type Spans<'a> = &'a [(f64, f64)];

/// The figure over the window `(lo, hi)`, the builder places each second the count of the latest of `logged` ([`places_in`]) at or
/// before it, else `cap` (461 T189); a second inside one of `capped`, the soft cap's windows, counted in neither source (471 T20).
#[must_use]
pub fn measure_at(
    holds: &[Hold],
    batches: &[Batch],
    (refused, capped): (Spans<'_>, Spans<'_>),
    (lo, hi): (f64, f64),
    (cap, logged): (usize, &[(f64, usize)]),
) -> Cross {
    let free = gaps(holds);
    let landings: Vec<(f64, f64)> = batches
        .iter()
        .flat_map(|b| b.attempts.iter().map(|a| (a.t0, a.t1)))
        .collect();
    let mut cuts: Vec<f64> = vec![lo, hi];
    for (x, y) in free.iter().chain(&landings).chain(refused).chain(capped) {
        cuts.extend([*x, *y]);
    }
    cuts.extend(holds.iter().flat_map(|h| [h.from, h.until]));
    cuts.extend(logged.iter().map(|(t, _)| *t));
    cuts.retain(|t| t.is_finite() && lo <= *t && *t <= hi);
    cuts.sort_by(f64::total_cmp);
    cuts.dedup();
    let inside = |s: &[(f64, f64)], t: f64| s.iter().filter(|(x, y)| *x <= t && t < *y).count();
    let mut out = Cross {
        n_refused: refused.len(),
        cap,
        ..Cross::default()
    };
    for w in cuts.windows(2) {
        let (mid, span) = (f64::midpoint(w[0], w[1]), w[1] - w[0]);
        let (places, was_logged) = logged
            .iter()
            .rfind(|(t, _)| *t <= mid)
            .map_or((cap, false), |(_, n)| (*n, true));
        out.count(places, was_logged, span);
        let held = holds
            .iter()
            .filter(|h| h.from <= mid && mid < h.until)
            .count();
        let idle = if inside(&landings, mid) > 0 {
            inside(&free, mid).min(places.saturating_sub(held))
        } else {
            0
        };
        let refusing = inside(refused, mid);
        #[expect(clippy::cast_precision_loss, reason = "a count of trees or tasks")]
        let (trees, tasks, most) = (idle as f64, refusing as f64, idle.max(refusing) as f64);
        if inside(capped, mid) > 0 {
            out.capped += most * span;
        } else {
            out.idle += trees * span;
            out.refused += tasks * span;
            out.both += most * span;
        }
        #[expect(clippy::cast_precision_loss, reason = "a count of trees")]
        let trees = held as f64;
        out.held += trees * span;
    }
    out
}

/// The builder places: `L7R_BUILDERS` where it names a number, else the count recorded in the clone holding `at` (`make
/// builders-set`, 461 T161), else [`CAP`].
#[must_use]
pub fn cap_of(env: Option<&str>, at: Option<&std::path::Path>) -> usize {
    env.and_then(|v| v.trim().parse().ok())
        .unwrap_or_else(|| l7r_shared::builder_queue::recorded(at, CAP))
}

/// The report's paragraph under the tasks' side.
#[must_use]
pub fn said(c: &Cross) -> String {
    let m = super::m;
    format!(
        "A task waited on a landing (cross-blocking): {} min, in the tasks' side's blocking. Counted once a second, the larger of its \
         two sources there: a free pool tree not handed out while a landing ran: {} min (a tree free from a release to its next \
         handout or the window's end, during a landing's span - its `land` end line's start to its end - while fewer than the builder places were held - \
         {} - each second the count the pool's latest handout line names, before any names one `L7R_BUILDERS` or the pool's settled \
         count, {}, said unlogged; the pool's log `builder-pool.log` and the event log); a handout refused while its task's done commit was not \
         carried: {} min ({} refused) (a main session's failed `make builder-tree` or `make builder-brief` whose task has a `done` \
         row in the pool's log and no carry since, to its next handout or carry). Cut out of both, inside a soft-cap window (a main \
         session's soft cap's stop to its raise - the cap held the handouts, not the landing; 471 T20): {} min. Not in the records: whether the queue held a READY \
         entry while a tree stood free (its states are never logged, so the first source is an upper bound: a free tree is taken to \
         have had work waiting); a refusal's reason (only the transcript's tool result says it); a builder's resume held by a \
         gate; and a builder's wait on a build slot a gate held, booked on the tasks' side already as `waiting on a build slot`, so \
         not counted again (451 T510).\n",
        m(c.both),
        m(c.idle),
        ran_said(&c.ran),
        c.cap,
        m(c.refused),
        c.n_refused,
        m(c.capped)
    )
}

#[cfg(test)]
#[path = "cross_unit_tests.rs"]
mod tests;
