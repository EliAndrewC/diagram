// The second tier, booked apart: the time a batch of tasks spends landing is counted against the batch, never against one of
// its tasks.
//
// A BATCH is one `make land` over its tasks, with every attempt at it (a red gate, its re-run) until one lands. Its key is
// `(feature, "second tier: <tasks>")`, which is no task's. Booked to it:
// - each attempt's own run - the cheap refusals, the gate, the claims round, the ticks and the push - whatever task the
//   session's mark named and whatever else its command line ran. Otherwise a `make format && make land` is read as tests, and a
//   `make task-start && make land` as the batch's first task.
// - everything one of its tasks is named on from the task's carry into the clone to the landing: the repairs between a red gate
//   and its re-run, the session's `make quick` before the push. A task's own table ends at its carry. With no carry found (a
//   task built in the clone itself, a carry no transcript holds) it ends where the batch's first attempt starts - a GUESS, said
//   on the batch's line.
// - a carry held behind a running gate, a build slot the gate holds, and the time from its carry on of a task no landing names
//   yet (`gates.rs`).
//
// Its BLOCKING stands on its own line and is expected near zero, since no new task waits on the gate: a rise is the signal that
// something has begun to. It is counted on the landings' side, which has its own total, and never as a share of the tasks'; a
// task's wait on a landing is a row of the tasks' side (`task_time/cross.rs`).
// - A gate in flight blocks nothing while a task's own work in flight blocks that task: the session is waiting on its builders,
//   with the gate beside them. Nor is it booked beside the session's own turn.
// - It blocks the batch, and no task, where the session waits on it alone, where it ran in the foreground, and through a repair
//   (the session's own turns from the carry on, and what they wait on).
// - While the batch's own landing run is in flight, the wait is booked to it, whatever else in flight ends later (`each_task`):
//   another task's leftover background loop is not what the session waited on.
// - The session stopped, waiting on the GM, inside a batch's span is the GM's row, booked to the session's own key (`-`).
//
// AFTER ITS LANDING a task is done. A main session's line that still carries it only because the mark was never moved
// (`fallback`) is the session's, under no task (`-`); otherwise a landed task goes on taking the session's turns until the next
// mark.

use std::collections::HashMap;

use super::{is_wait, ran, Cand, Ix, Key, SESSION_CHECKS};

// The prefix of a batch's task name: a key so named is a batch's, no task's.
pub const TIER: &str = "second tier: ";

// One `make land` run over a batch.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Attempt {
    // Its start: the landing's own, after whatever its command line ran first.
    pub t0: f64,
    // Its end; the window's end while it is in flight.
    pub t1: f64,
    pub landed: bool,
    pub gate: f64,
    // Whether it wrote no end line: in flight at the window's end, or killed.
    pub open: bool,
    // Its gates in flight: each `gate` step's span, or, for an attempt with neither an end line nor a gate line, its own span
    // ([`super::gates`]).
    pub gates: Vec<(f64, f64)>,
    // The directory name of the tree its gate held, from the `clone` of its landing's end line; empty for an attempt with no
    // end line (in flight, or killed).
    pub tree: String,
}

// A batch: the tasks one `make land` named, and each attempt at landing them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Batch {
    // Its feature (its log's).
    pub feature: String,
    // Its tasks, as the landing listed them.
    pub tasks: Vec<String>,
    // Its attempts, in time order, the last the one that landed (if any did).
    pub attempts: Vec<Attempt>,
    // (task, when its `make carry` ended), for each task a carry was found for.
    pub carried: Vec<(String, f64)>,
}

impl Batch {
    // Its key: under its feature, a task name no task has.
    #[must_use]
    pub fn key(&self) -> Key {
        (
            self.feature.clone(),
            format!("{TIER}{}", self.tasks.join(" ")),
        )
    }

    // How it lists `task` of the feature numbered `number`, where it does: by the plain id under its own feature, or as
    // `<number>:T<n>`. A batch that lands several features' tasks under one feature's log names each task by its own feature.
    #[must_use]
    pub fn listed(&self, number: &str, task: &str) -> Option<&str> {
        let own = self.feature.split('-').next() == Some(number);
        self.tasks
            .iter()
            .find(|t| (own && *t == task) || split_own(t) == Some((number, task)))
            .map(String::as_str)
    }

    // When it landed.
    #[must_use]
    pub fn landed(&self) -> Option<f64> {
        self.attempts.iter().find(|a| a.landed).map(|a| a.t1)
    }

    // Where `task`'s own table ends and the batch's begins: its carry, else the first attempt's start.
    #[must_use]
    pub fn from(&self, task: &str) -> f64 {
        self.carried
            .iter()
            .find(|(t, _)| t == task)
            .map_or_else(|| self.attempts.first().map_or(f64::MAX, |a| a.t0), |c| c.1)
    }

    // Its span: from its first task's hand-over to its landing (open-ended while nothing has landed).
    #[must_use]
    pub fn span(&self) -> (f64, f64) {
        let from = self
            .tasks
            .iter()
            .map(|t| self.from(t))
            .fold(f64::MAX, f64::min);
        (from, self.landed().unwrap_or(f64::MAX))
    }
}

// Every batch's listings by (feature number, task), read once: for each key its batches in their order, each with the name it
// lists the task by. This is [`Batch::listed`] for every key at once, since a scan of every batch's tasks for each run and
// agent took about a tenth of `make task-time`'s instructions.
pub type Listings<'a> = HashMap<(&'a str, &'a str), Vec<(usize, &'a str)>>;

// [`Listings`] of `batches`: a task `t` of a batch of feature number `n` is listed under `(n, t)` and, named `<m>:T<k>`, under
// `(m, T<k>)` - [`Batch::listed`]'s two matches - each batch once a key, by its first such task.
#[must_use]
pub fn listings(batches: &[Batch]) -> Listings<'_> {
    let mut out: Listings<'_> = HashMap::new();
    for (b, batch) in batches.iter().enumerate() {
        let own = batch.feature.split('-').next().unwrap_or_default();
        for t in &batch.tasks {
            for k in [Some((own, t.as_str())), split_own(t)]
                .into_iter()
                .flatten()
            {
                let v = out.entry(k).or_default();
                if v.last().is_none_or(|&(at, _)| at != b) {
                    v.push((b, t.as_str()));
                }
            }
        }
    }
    out
}

// A task listed as `<number>:T<n>`, split into (number, `T<n>`); none for a plain id.
#[must_use]
pub fn split_own(task: &str) -> Option<(&str, &str)> {
    let (number, id) = task.split_once(':')?;
    (!number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())).then_some((number, id))
}

// Whether a key is a batch's, or the correctness tier's ([`CHECK_TIER`]).
#[must_use]
pub fn is_tier(k: &Key) -> bool {
    k.1.starts_with(TIER) || k.1 == CHECK_TIER
}

// The task name of the correctness tier's key, and its category. The tier's runner makes its checks under the goal `make
// check-tier` (`GOAL` in `rust/gate/crates/lane_tier/src/snapshot.rs`), so their `Phase` lines carry `make=check-tier`. The
// tier holds no task, so its time is on the landings' side, as minutes and never as blocking: no session runs it, and what a
// task waited on a landing is a row of the tasks' side.
pub const CHECK_TIER: &str = "the correctness tier (make=check-tier)";

pub const CHECK_GOAL: &str = "check-tier";

// The correctness tier's `Phase` lines of `aside` booked into `l` over `(lo, hi)` under the key `("-", CHECK_TIER)`: the union
// of their spans as minutes, no blocking, with the union of its `slot-wait` lines apart ([`super::lane::book_split`]). A union,
// since the lines nest (a crate's build inside its test step) and run side by side, and a sum would count a second more than
// once.
pub fn check_tier(l: &mut super::Ledger, aside: &[super::Event], window: (f64, f64)) {
    use super::super::super::events::is;
    let lines: Vec<&super::Event> = aside
        .iter()
        .filter(|p| is(p, "ev", "Phase") && is(p, "make", CHECK_GOAL))
        .collect();
    super::lane::book_split(
        l,
        &("-".to_owned(), CHECK_TIER.to_owned()),
        CHECK_TIER,
        &lines,
        window,
    );
}

// What a run blocks when it is waited on with no clue of its own.
#[derive(Debug, Clone, PartialEq)]
pub enum Blocks {
    // Its waiter's task.
    Waiter,
    // No task: waited on, never blocking (a detached wait loop of the session's own).
    Nothing,
    // This key: a batch's, or the session's own (`-`).
    Task(Key),
}

impl Ix<'_> {
    // Sets every run's and every agent's key ([`Ix::run_booking`]). `pre_key` is, for each call, its line's key and whether the
    // mark alone named it.
    pub(super) fn book_keys(&mut self, pre_key: &HashMap<&str, (Key, bool)>) {
        let run_pre: Vec<(Key, bool)> = self
            .w
            .runs
            .runs
            .iter()
            .map(|r| {
                let (k, fb) = pre_key.get(r.id.as_str()).cloned().unwrap_or_default();
                ((k.0, r.task.clone()), fb)
            })
            .collect();
        for (i, (key, fb)) in run_pre.into_iter().enumerate() {
            let (key, batch, blocks) = self.run_booking(i, key, fb);
            self.run_key.push(key);
            self.tier_run.push(batch);
            self.run_blocks.push(blocks);
        }
        // an agent started after its task's carry (a repair's builder, a late review) is its batch's
        self.agent_key = (0..self.w.agents.len())
            .map(|i| {
                self.tiered(
                    self.agent_own[i].clone(),
                    self.span(Cand::Agent(i)).0,
                    false,
                )
            })
            .collect();
    }

    // Where the run `i` is booked, its line naming `key` (`fb`: by the mark alone): its key, its batch where it is a batch's
    // landing, and what it blocks when waited on.
    // - A landing: its batch.
    // - A carry: the batch whose gate held it, else the task it carried.
    // - A main session's own check ([`SESSION_CHECKS`]) under the mark alone: the batch whose span holds it, else the session's
    //   own key (`-`).
    // - A main session's background command under the mark alone: no task. A wait loop of that kind blocks nothing.
    // - Any other: its line's key, or its batch's from the task's carry on.
    pub(super) fn run_booking(&self, i: usize, key: Key, fb: bool) -> (Key, Option<usize>, Blocks) {
        let r = &self.w.runs.runs[i];
        let makes = ran(r, self.w.commands);
        let has = |list: &[&str]| makes.iter().any(|m| list.contains(&m.as_str()));
        if let Some(b) = self.batch_of_run(i, &key.0, has(&["land"])) {
            let k = self.w.batches[b].key();
            return (k.clone(), Some(b), Blocks::Task(k));
        }
        // a carry held behind a running gate, or refused by it, is that gate's batch's (`gates.rs`)
        if let Some(k) = self.held_carry(i, &makes) {
            return (k.clone(), None, Blocks::Task(k));
        }
        if let Some(k) = self
            .w
            .carried
            .get(&r.id)
            // a bundle's carry is keyed to its first task, never to a task named `T324,T345`
            .and_then(|c| self.resolve(&super::super::held::first(c), None, &key.0))
        {
            return (k.clone(), None, Blocks::Task(k));
        }
        let own = r.by.is_empty() && fb;
        let none = (key.0.clone(), "-".to_owned());
        if own && has(&SESSION_CHECKS) {
            let k = self.batch_at(&key.0, r.t0).unwrap_or(none);
            return (k.clone(), None, Blocks::Task(k));
        }
        if own && r.bg {
            let blocks = if is_wait(&self.run_cats[i].0) {
                Blocks::Nothing
            } else {
                Blocks::Task(none.clone())
            };
            return (none, None, blocks);
        }
        (self.tiered(key, r.t0, fb), None, Blocks::Waiter)
    }

    // The batch whose attempt the run `i` is: a main session's `make land`, matched by its feature and by the attempt starting
    // inside it.
    pub(super) fn batch_of_run(&self, i: usize, feature: &str, lands: bool) -> Option<usize> {
        let r = &self.w.runs.runs[i];
        if !lands || !r.by.is_empty() {
            return None;
        }
        self.w.batches.iter().position(|b| {
            b.feature == feature
                && b.attempts
                    .iter()
                    .any(|a| r.t0 - 1.0 <= a.t0 && a.t0 <= r.t1)
        })
    }

    // The batch of `feature` whose span holds `t`.
    pub(super) fn batch_at(&self, feature: &str, t: f64) -> Option<Key> {
        self.w
            .batches
            .iter()
            .find(|b| {
                let (x, y) = b.span();
                b.feature == feature && x <= t && t <= y
            })
            .map(Batch::key)
    }

    // The key a line naming `key` at `t` is booked to: its batch's from the task's carry to the landing; the session's own
    // (`-`) for a `fallback` line after the landing; else its own.
    pub(super) fn tiered(&self, key: Key, t: f64, fallback: bool) -> Key {
        let (mut landed_before, mut named) = (false, false);
        let number = key.0.split('-').next().unwrap_or_default();
        let found = self.listings.get(&(number, key.1.as_str()));
        for &(b, listed) in found.into_iter().flatten() {
            let b = &self.w.batches[b];
            named = true;
            let until = b.landed().unwrap_or(f64::MAX);
            if b.from(listed) <= t && t <= until {
                return b.key();
            }
            landed_before |= until < t;
        }
        if fallback && landed_before {
            (key.0, "-".to_owned())
        } else if named {
            key
        } else {
            // carried, and named by no landing yet: the second tier's from its carry (`gates.rs`)
            self.pending(&key, number, t).unwrap_or(key)
        }
    }

    // Whether a candidate is a batch's own landing run.
    pub(super) fn is_landing(&self, c: Cand) -> bool {
        matches!(c, Cand::Run(i) if self.tier_run[i].is_some())
    }
}
