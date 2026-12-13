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
//! EACH TASK'S KIND SETS ITS LIMITS (477 T360, wiring 477 T348's [`crate::change_kind::follow`]): a listed task with a kind tag
//! takes its kind's depth (the gate's `make pool-run` reads its line, [`kinds`] records the kind), and the follow-ups joined are
//! counted under the kind of the task that shook them out, against that kind's [`crate::change_kind::Kind::follow_cap`]
//! ([`joined`]); a follow-up's own kind, given as it is filed, counts its own follow-ups in turn. The system-wide pair (the knobs
//! above) is for a task with no kind alone, the follow-ups of every such task counted together against its cap.
//!
//! A FILE THAT DOES NOT PARSE STANDS NO RUN ([`read`]), as it holds no task and no pause: the pool falls back to the policy.
// GUARD_EDIT_OK: feature 477 T344 - adding an operation, the pool's run list (make pool-run) beside the pause and the hold
// GUARD_EDIT_OK: feature 477 T360 - adding an operation, each task's kind sets its follow limits in the run list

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
    /// Each task's kind of change, its tag's word (`structural`), by name; a task with no kind is not named (477 T360).
    #[serde(default)]
    pub kind: BTreeMap<String, String>,
    /// Each follow-up joined, by name: the kind it is counted under - its parent's, empty for a parent with no kind (477 T360).
    #[serde(default)]
    pub counted: BTreeMap<String, String>,
}

impl Run {
    /// Where `name` (`477 T344`, `r224`) stands in the list, from 0; none where it is not listed.
    #[must_use]
    pub fn place(&self, name: &str) -> Option<usize> {
        self.tasks.iter().position(|t| t == name)
    }

    /// The kind `name`'s follow-ups are counted under and that kind's cap: its own kind's [`crate::change_kind::Kind::follow_cap`],
    /// else none and the run's system-wide cap (a task with no kind, or a word no kind is).
    #[must_use]
    pub fn cap_of(&self, name: &str) -> (Option<&'static str>, u64) {
        self.kind
            .get(name)
            .and_then(|w| crate::change_kind::KINDS.iter().find(|k| k.word == w))
            .map_or((None, self.cap), |k| (Some(k.word), k.follow_cap))
    }
}

/// A map of names to words as the hold's file `v` holds it under `k`.
fn words_by(v: &Value, k: &str) -> BTreeMap<String, String> {
    v[k].as_object()
        .map(|o| {
            o.iter()
                .filter_map(|(n, w)| Some((n.clone(), w.as_str()?.to_owned())))
                .collect()
        })
        .unwrap_or_default()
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
        // 477 T401: the pause kept whole, a soft cap's record with it
        lifted: super::pause_of(&r["lifted"]),
        kind: words_by(r, "kind"),
        counted: words_by(r, "counted"),
    })
}

/// The run as the hold's file stores it.
pub(super) fn value(r: &Run) -> Value {
    json!({"tasks": r.tasks, "reason": r.reason, "utc": r.utc, "follow": r.follow, "depth": r.depth, "joined": r.joined,
        "cap": r.cap, "kind": r.kind, "counted": r.counted,
        "lifted": r.lifted.as_ref().map(super::pause_value)})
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
/// and `cap` as given; the pause, the hold on filing and the tasks held kept, and of the run that stood, each follow-up joined that
/// `names` lists again kept joined and counted where it was (477 T424: a re-set naming the run's own follow-ups reset the count of
/// those joined, and their mark). The caller lifts what the list overrides (the gate's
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
    let was = read(common).unwrap_or_default();
    // GUARD_EDIT_OK: feature 477 T424 - a re-set keeps the follow-ups joined that it names joined, counted as they were
    let listed = |n: &&String| names.iter().any(|(m, _)| m == *n);
    let r = Run {
        tasks: names.iter().map(|(n, _)| n.clone()).collect(),
        reason: reason.to_owned(),
        utc: utc.to_owned(),
        follow,
        depth: names
            .iter()
            .map(|(n, d)| (n.clone(), d.unwrap_or(depth)))
            .collect(),
        // GUARD_EDIT_OK: feature 477 T424 - adding an operation, the joined follow-ups a re-set names carried
        joined: was.joined.iter().filter(listed).cloned().collect(),
        cap,
        // a run set over a run keeps the pause the first one lifted, put back when the list is cleared
        lifted: was.lifted,
        // the kinds the caller records after ([`kinds`])
        kind: BTreeMap::new(),
        counted: was
            .counted
            .into_iter()
            .filter(|(n, _)| listed(&n))
            .collect(),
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

/// Each listed task's kind of change recorded on the standing run, by name (477 T360: the gate's `make pool-run` reads each task's
/// line); nothing where no run stands.
///
/// # Errors
/// The hold file's path and the write's error, where it cannot be written.
pub fn kinds(common: &Path, kinds: &BTreeMap<String, String>) -> Result<(), String> {
    let Some(mut r) = read(common) else {
        return Ok(());
    };
    r.kind.clone_from(kinds);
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

/// A task `name` of the kind `kind` (its tag's word, none for no tag) filed under the run `r` by the builder of `parents` (the
/// tasks its tree holds, `477 T343`): joined to the end of the list where `FOLLOW=1` stands and a parent on the list has depth
/// left, held where the cap of the parent's kind is reached - the follow-ups counted under that kind, or under no kind against the
/// run's cap (477 T360) - the run going on; `r` written back by the caller.
pub(super) fn joined(r: &mut Run, name: &str, parents: &[String], kind: Option<&str>) -> Follow {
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
    let (under, cap) = r.cap_of(&parent);
    let under = under.unwrap_or_default();
    let counted = r
        .joined
        .iter()
        .filter(|j| r.counted.get(*j).map_or("", String::as_str) == under)
        .count();
    if counted as u64 >= cap {
        let whose = if under.is_empty() {
            format!("the run's cap of {cap} follow-ups joined under no kind (make tiers: run-follow-cap)")
        } else {
            format!("{under}'s cap of {cap} follow-ups joined under it")
        };
        return Follow::Capped(format!(
            "{name}, a follow-up of {parent}, is past {whose} - held as it is filed, the run goes on with its list"
        ));
    }
    r.tasks.push(name.to_owned());
    r.joined.push(name.to_owned());
    r.counted.insert(name.to_owned(), under.to_owned());
    if let Some(k) = kind.filter(|k| !k.is_empty()) {
        r.kind.insert(name.to_owned(), k.to_owned());
    }
    r.depth.insert(name.to_owned(), left - 1);
    Follow::Joined {
        parent,
        depth: left - 1,
    }
}

#[cfg(test)]
mod tests;
