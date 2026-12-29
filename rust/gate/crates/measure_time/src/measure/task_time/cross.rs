// A task's wait on a landing. The report's window has two sides, the tasks' and the landings' (the second tier), each with its
// own total. A landing's blocking is mostly the session's own clock, and only part of it holds a task back; under one total it
// would make every task's share look small. This is the one figure that crosses between them: the minutes a task's work waited
// because a landing held the session, booked into the tasks' side's blocking.
//
// It has two sources, each read from a record:
// - A FREE POOL TREE NOT HANDED OUT WHILE A LANDING RAN, from the pool's log (`builder-pool.log`, [`super::held::holds`]) and
//   the landings' spans (each attempt's `land` `end` line, `t0` to `t1`, or its run's span where it wrote none). In each
//   second of a landing's span it counts the trees standing free, but no more than the builder places still open: the number
//   of places less the trees held then.
//   - A tree is free from its holder's release to its next handout, or, with none logged, to the window's end. Were a span to
//     count only once its next handout is logged, the figure of a closed window would grow as later handouts reached the log.
//   - The number of places is the one that the pool's latest handout line at or before that second names (its `builders`).
//     Before any line names one it is the count recorded in the clone, else the pool's own ([`cap_of`]).
//     So a stretch keeps the count it ran at after the setting is changed, and the row names the counts.
// - A HANDOUT REFUSED WHILE ITS TASK'S DONE COMMIT WAS NOT CARRIED. `make builder-tree` refuses it and writes nothing to the
//   pool's log. So it is read from a main session's `make builder-tree` or `make builder-brief` that failed (its
//   `PostToolUseFailure` line) and whose task (the command's `T=`) has a `done` row in the pool's log before it and no carry
//   since, the task read with its feature's key, since two features can each have a `T18`. It lasts from the refusal to the task's next handout or carry, else to the window's end.
//
// A clone's worktrees share its git directory and so its pool log, so its holds and its landings are one pool's. A second
// clone's log, read beside it, is counted the same way.
//
// In each second the larger of the two counts is taken, not their sum: a refused handout and the free tree it would take are
// one wait.
//
// A second inside any main session's soft-cap window (`book/capped.rs`, from its stop to its raise) counts in neither source,
// since the cap held the handouts and not the landing. What it would have counted is said apart ([`Cross::capped`]). Any
// session's window does, since the pool is the clone's and the cap the account's.
//
// What the records do not hold is said on the report's line:
// - whether the queue held a READY entry while a tree stood free. Its states are worked out when asked and never logged, so a
//   free tree is taken to have had work waiting, and the first source is an upper bound.
// - a refusal's reason, which only the transcript's tool result gives.
// - a builder's resume held by a gate: no record ties a message's delivery to a landing.
//
// A builder's wait on a build slot that a gate held is already on the tasks' side as `waiting on a build slot`, and is not
// counted again.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_text::names::{key_of, own};
use serde_json::Value;

use super::super::events::{is, or_s, re, ts, Lines, Word};
use super::super::where_time::columns::Runs;
use super::book::Batch;
use super::held::{holder, Hold};
use super::tiers::{Carry, Take};

static TASK: LazyLock<Regex> = LazyLock::new(|| re(r#"\sT=["']?([^\s"',]+)"#));
static FEATURE: LazyLock<Regex> = LazyLock::new(|| re(r#"\sF=["']?([^\s"',]+)"#));

// The builder places when the clone records none: the pool's own constant. A copy of the number
// here would go wrong when the pool's changes.
pub const CAP: usize = karo_lane::builder_auto::BUILDERS;

// The figure and its sources, in seconds.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Cross {
    pub idle: f64,
    // A handout refused while its task's done commit was not carried.
    pub refused: f64,
    pub n_refused: usize,
    // The row's figure: in each second the larger of the two counts.
    pub both: f64,
    // The builder places used where no handout line names a count ([`cap_of`]).
    pub cap: usize,
    // The window's seconds at each count of builder places: the count, whether a handout line logged it, the seconds.
    pub ran: Vec<(usize, bool, f64)>,
    // The window's tree-seconds: each second once for each pool tree held.
    pub held: f64,
    // What [`Cross::both`] would have counted inside a soft-cap window, cut out of it.
    pub capped: f64,
}

impl Cross {
    // `other`'s figures added to these (a column of `make tier-counts` summing its pieces), its counts' seconds with them.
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

// The counts the window ran at, as the row and the tier-counts cell name them: `4 for 120.0 min, 3 unlogged for 60.0 min`.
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

// The counts of builder places the window ran at, for the table's row: `4`, or `3, 4 unlogged`; [`Cross::cap`] where none was read.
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

// Each handout line of the pool logs `texts` that names its builder count (`builders`): when, and the count, in time order.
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

// A task under its feature's key: (`451`, `T1`), (`standalone`, `S7`).
pub type Owned = (String, String);

// The tasks a pool row's detail names, each under its own feature: `451 T1,464:T2`.
fn owned(detail: &str) -> Vec<Owned> {
    let (feature, tasks) = holder(detail);
    tasks.iter().map(|t| keyed(&feature, t)).collect()
}

// `task` under its feature: the one it names itself, else `feature`, given as a number, a key or a directory's name.
fn keyed(feature: &str, task: &str) -> Owned {
    let (f, t) = own(feature, task);
    (key_of(f), t.to_owned())
}

// One task's done commits: when, and the tasks the `done` row names.
pub type Done = (f64, Vec<Owned>);

// Every `done` row of the pool logs of `bases`, each log read once.
#[must_use]
pub fn dones(bases: &[PathBuf]) -> Vec<Done> {
    dones_in(&super::held::logs(bases))
}

// Every `done` row of the pool logs `texts`.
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
                out.push((at, owned(&field("detail"))));
            }
        }
    }
    out
}

// What the refusals are read from.
pub struct Records<'a> {
    // The window's runs.
    pub runs: &'a Runs,
    // The stream's lines (a failed call's `PostToolUseFailure`).
    pub stream: Lines<'a>,
    // Each call's command.
    pub commands: &'a std::collections::HashMap<Word, Word>,
    // The pool's `done` rows.
    pub dones: &'a [Done],
    // The pool's handouts.
    pub takes: &'a [Take],
    // The carries found.
    pub carried: &'a [Carry],
}

// Each refused handout's wait, `(from, to)` (the second source above), `hi` the window's end.
#[must_use]
pub fn refusals(r: &Records, hi: f64) -> Vec<(f64, f64)> {
    // each failed call, with the feature its line was filed under
    let failed: HashMap<Word, String> = r
        .stream
        .each()
        .filter(|e| is(e, "ev", "PostToolUseFailure"))
        .map(|e| (e.word("id"), or_s(&e, "feature")))
        .collect();
    let mut out = Vec::new();
    for run in r.runs.runs.iter().filter(|x| {
        x.by.is_empty()
            && failed.contains_key(&x.id)
            && x.makes
                .iter()
                .any(|m| m == "builder-tree" || m == "builder-brief")
    }) {
        let command = r.commands.get(&run.id).map_or("", |c| c.as_str());
        let Ok(Some(c)) = TASK.captures(command) else {
            continue;
        };
        // a command with no `F=` is of the feature its session worked on
        let feature = FEATURE
            .captures(command)
            .ok()
            .flatten()
            .map_or_else(|| failed[&run.id].clone(), |f| f[1].to_owned());
        let task = keyed(&feature, &c[1]);
        let names = |d: &str| owned(d).contains(&task);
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

// Each tree's free spans, `(from, to)`: from a release to the tree's next handout, or with no end (`to` infinite, clipped at
// the window's end by [`measure_at`]) where none follows.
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

// The figure over the window `(lo, hi)`, with `cap` builder places throughout and no soft-cap window.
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

// Spans of time `(from, until)`, seconds.
type Spans<'a> = &'a [(f64, f64)];

// The figure over the window `(lo, hi)`. The builder places in each second are the count of the latest of `logged`
// ([`places_in`]) at or before it, else `cap`. A second inside one of `capped`, the soft cap's windows, counts in neither
// source.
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

// The builder places: the count recorded in the clone holding `at` (`make
// builders-set`), else [`CAP`].
#[must_use]
pub fn cap_of(at: Option<&std::path::Path>) -> usize {
    karo_lane::builder_auto::recorded(at, CAP)
}

// The report's paragraph under the tasks' side.
#[must_use]
pub fn said(c: &Cross) -> String {
    let m = super::m;
    format!(
        "A task waited on a landing (cross-blocking): {} min, in the tasks' side's blocking. In each second the larger of its two \
         sources is counted, and two trees free in it, or two tasks refused, count twice: a free pool tree not handed out while a landing ran: {} min (a tree free from a release to its next \
         handout or the window's end, during a landing's span - its `land` end line's start to its end - while fewer than the builder places were held - \
         {} - each second the count the pool's latest handout line names, before any names one the clone's recorded \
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
