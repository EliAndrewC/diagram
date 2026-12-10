//! THE POOL'S RUN LIST (477 T344; the GM 2026-12-10: "does it make sense for the scheduler to be updated to be able to be handed a
//! set of tasks to schedule without just turning back on and scheduling every open task"): an ALLOW-LIST beside the hold's two
//! deny-lists (the pause, the hold), in the hold's own file as `"run": {"tasks": [...], "reason", "utc", ...}`. While it stands the
//! scheduling policy offers only the tasks it names, in the order given (`builder_queue::policy::run`): a listed task's own lane
//! repairs stay offered, every other piece of work is passed over said as off the list, and a task filed meanwhile is held as it is
//! filed, as under the pause ([`super::hold_filed`]). When every listed task is ticked or handed in the run is DONE: nothing else is
//! offered, and `make builder-next` and the pool-idle Stop say so, until a new list (`make pool-run TASKS=`), `make pool-run
//! CLEAR=1` or `make pool-resume` ends it. WHY: before it only deny-lists existed, so working a chosen set meant pausing the pool
//! and briefing each task by hand.
//!
//! FOLLOW-UPS (the GM's two additions of 2026-12-10, `make pool-run FOLLOW=1`): with it on, a task filed during the run by a
//! listed task's builder (its tree held for that task) JOINS the end of the list in place of being held ([`joined`]). Each listed
//! task carries a DEPTH - its own suffix in the list, `TASKS="477 T343:3 477 T151:0"`, else the [`crate::tiers::RUN_FOLLOW_DEPTH`]
//! knob's - and a follow-up joins only where its parent's depth is above zero, inheriting that depth less one, so `:0` takes none
//! and the default 2 takes two levels. Past [`crate::tiers::RUN_FOLLOW_CAP`] follow-ups joined, the next one is HELD as any filing
//! is, said as past the cap, and the run goes on with its list (a plan review of 477 T344: the GM's cap limits which follow-ups
//! are worked, never the list he named). With FOLLOW off a follow-up is held as any filing is.
//!
//! A FILE THAT DOES NOT PARSE STANDS NO RUN ([`read`]), as it holds no task and no pause: the pool falls back to the policy.
// GUARD_EDIT_OK: feature 477 T344 - adding an operation, the pool's run list (make pool-run) beside the pause and the hold

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{json, Value};

/// The run's key in the hold's file.
pub(super) const KEY: &str = "run";

/// The reason a task filed under the run is held for, the run's reason after it.
pub const FILED: &str = "filed under make pool-run";

/// The run list as recorded.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Run {
    /// The tasks in the GM's order, the follow-ups that joined after them, as [`super::parse`] names them: `477 T344`, or a lane
    /// repair's id, `r224`.
    pub tasks: Vec<String>,
    /// Why, in the session's words.
    pub reason: String,
    /// When it was set.
    pub utc: String,
    /// Whether a listed task's follow-ups join the list (`FOLLOW=1`).
    pub follow: bool,
    /// Each task's depth left for its follow-ups to join, by name.
    pub depth: BTreeMap<String, u64>,
    /// The follow-ups that joined, in their order.
    pub joined: Vec<String>,
    /// How many follow-ups may join before the next one stops the run.
    pub cap: u64,
    /// The pause setting the run lifted, put back when `make pool-run CLEAR=1` ends it (a plan review of 477 T344: a run set over a
    /// pause and cleared would else leave the pool handing out every open task); none where no pause stood.
    #[serde(default)]
    pub lifted: Option<super::Pause>,
}

impl Run {
    /// Where `name` (`477 T344`, `r224`) stands in the list, from 0; none where it is not listed.
    #[must_use]
    pub fn place(&self, name: &str) -> Option<usize> {
        self.tasks.iter().position(|t| t == name)
    }
}

/// The run as the hold's file `v` holds it, none where it holds none or no task.
pub(super) fn of(v: &Value) -> Option<Run> {
    let r = &v[KEY];
    let words = |k: &str| -> Vec<String> {
        r[k].as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|t| t.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    };
    let tasks = words("tasks");
    let text = |k: &str| r[k].as_str().unwrap_or_default().to_owned();
    (!tasks.is_empty()).then(|| Run {
        tasks,
        reason: text("reason"),
        utc: text("utc"),
        follow: r["follow"].as_bool().unwrap_or(false),
        depth: r["depth"]
            .as_object()
            .map(|o| {
                o.iter()
                    .filter_map(|(k, n)| Some((k.clone(), n.as_u64()?)))
                    .collect()
            })
            .unwrap_or_default(),
        joined: words("joined"),
        cap: r["cap"].as_u64().unwrap_or_default(),
        lifted: r["lifted"]["reason"].as_str().map(|reason| super::Pause {
            reason: reason.to_owned(),
            utc: r["lifted"]["utc"].as_str().unwrap_or_default().to_owned(),
        }),
    })
}

/// The run as the hold's file stores it.
pub(super) fn value(r: &Run) -> Value {
    json!({"tasks": r.tasks, "reason": r.reason, "utc": r.utc, "follow": r.follow, "depth": r.depth, "joined": r.joined,
        "cap": r.cap,
        "lifted": r.lifted.as_ref().map(|z| json!({"reason": z.reason, "utc": z.utc}))})
}

/// The run standing under `common`, if any.
#[must_use]
pub fn read(common: &Path) -> Option<Run> {
    of(&super::raw(common))
}

/// `TASKS="477 T343:3, 477 T151:0 451 T3"` as names, each with the depth its own suffix gives (none where it gives none): the
/// words [`super::parse`] reads, a task's word ending `:<n>`.
///
/// # Errors
/// [`super::parse`]'s, and a depth that is no whole number.
pub fn parse(words: &str) -> Result<Vec<(String, Option<u64>)>, String> {
    let (mut plain, mut depths) = (Vec::new(), Vec::new());
    for word in words
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|w| !w.is_empty())
    {
        let (head, depth) = match word.rsplit_once(':') {
            Some((head, n))
                if head
                    .rsplit(':')
                    .next()
                    .is_some_and(|t| t.starts_with(['T', 'r'])) =>
            {
                let n = n.parse::<u64>().map_err(|_| {
                    format!("{word}: a task's depth is a whole number after it, as 477 T343:3")
                })?;
                (head, Some(n))
            }
            _ => (word, None),
        };
        // a word that names a task (its last part a task or a repair) takes one depth, a feature's none
        if head
            .rsplit(':')
            .next()
            .is_some_and(|t| t.starts_with(['T', 'r']))
        {
            depths.push(depth);
        }
        plain.push(head);
    }
    let names = super::parse(&plain.join(" "))?;
    Ok(names.into_iter().zip(depths).collect())
}

/// The run list set to `names` for `reason` at `utc`, in place of any that stood, each name's depth its own or `depth`, `follow`
/// and `cap` as given; the pause, the hold on filing and the tasks held kept. The caller lifts what the list overrides (the gate's
/// `make pool-run`: the pause, the listed tasks' holds).
///
/// # Errors
/// The hold file's path and the write's error, where it cannot be written.
pub fn set(
    common: &Path,
    names: &[(String, Option<u64>)],
    (reason, utc): (&str, &str),
    (follow, depth, cap): (bool, u64, u64),
) -> Result<(), String> {
    let r = Run {
        tasks: names.iter().map(|(n, _)| n.clone()).collect(),
        reason: reason.to_owned(),
        utc: utc.to_owned(),
        follow,
        depth: names
            .iter()
            .map(|(n, d)| (n.clone(), d.unwrap_or(depth)))
            .collect(),
        joined: Vec::new(),
        cap,
        // a run set over a run keeps the pause the first one lifted, put back when the list is cleared
        lifted: read(common).and_then(|was| was.lifted),
    };
    super::write_run(common, Some(&r))
}

/// The pause `z` recorded as the one the standing run lifted, put back when `make pool-run CLEAR=1` ends it; nothing where no run
/// stands.
///
/// # Errors
/// The hold file's path and the write's error, where it cannot be written.
pub fn lifted(common: &Path, z: &super::Pause) -> Result<(), String> {
    let Some(mut r) = read(common) else {
        return Ok(());
    };
    r.lifted = Some(z.clone());
    super::write_run(common, Some(&r))
}

/// The run ended, the pause, the hold on filing and the tasks held kept: the run that stood, none where none did.
///
/// # Errors
/// The hold file's path and the write's error, where it cannot be written.
pub fn clear(common: &Path) -> Result<Option<Run>, String> {
    let Some(r) = read(common) else {
        return Ok(None);
    };
    super::write_run(common, None)?;
    Ok(Some(r))
}

/// What became of a task filed under a run with `FOLLOW=1` ([`joined`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Follow {
    /// It joined the list, a follow-up of the parent named, its own depth left.
    Joined { parent: String, depth: u64 },
    /// It would have joined, but the cap is reached: held as any filing is, the run going on; its line.
    Capped(String),
    /// It is no follow-up the run takes: held as any filing is.
    Held,
}

/// A task `name` filed under the run `r` by the builder of `parents` (the tasks its tree holds, `477 T343`): joined to the end of
/// the list where `FOLLOW=1` stands and a parent on the list has depth left, held where the cap is reached, the run going on; `r`
/// written back by the caller.
pub(super) fn joined(r: &mut Run, name: &str, parents: &[String]) -> Follow {
    if !r.follow {
        return Follow::Held;
    }
    let Some((parent, left)) = parents
        .iter()
        .filter(|p| r.place(p).is_some())
        .filter_map(|p| Some((p.clone(), *r.depth.get(p)?)))
        .find(|(_, d)| *d > 0)
    else {
        return Follow::Held;
    };
    if r.joined.len() as u64 >= r.cap {
        return Follow::Capped(format!(
            "{name}, a follow-up of {parent}, is past the run's cap of {} follow-ups joined - held as it is filed, the run goes on with its list",
            r.cap
        ));
    }
    r.tasks.push(name.to_owned());
    r.joined.push(name.to_owned());
    r.depth.insert(name.to_owned(), left - 1);
    Follow::Joined {
        parent,
        depth: left - 1,
    }
}

#[cfg(test)]
mod tests;
