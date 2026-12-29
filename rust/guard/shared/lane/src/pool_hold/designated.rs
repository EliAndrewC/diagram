// PROCESS: `POOL_TREES_KEPT_BUSY.designated_only`
// THE DESIGNATED WORK (`make designate`): the tasks and features the GM names while usage is short. While it stands the scheduler works
// only those, what they wait on, the repairs, the new showstoppers, the new bugs of the status line and what comes of any of them; the ranking orders them as ever. This
// is the record; which tasks are in is worked out from it at each ranking (`karo_queue::builder_queue::policy::designated`), never stored.
//
// It stands in a file of its own beside the hold's: a tree built before it writes `pool-hold.json` whole and drops what it does not
// know, so one hold from such a tree would end the mode. Each change is made under a lock, since two filings at once each add to it.
// The lock is held for the write alone: what a change is worked out from is read before it ([`change_from`]).
//
// It ends by the clock: every reader takes a record past its week's reset as none ([`read`]), so it ends with no runner alive.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};

// The record, in the git common directory.
pub const FILE: &str = "pool-designated.json";

// Why a task is in on a mark's account.
pub const OF_REPAIR: &str = "come of a repair";
pub const SHOWSTOPPER: &str = "a new showstopper";
pub const STATUS_LINE: &str = "a new bug of the status line";

// What the work is designated for, in words (`make designate GOAL=`), and what the session made of the open tasks that serve it.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Goal {
    pub words: String,
    // Each task that serves it and was left out, with the session's reason.
    #[serde(default)]
    pub left: BTreeMap<String, String>,
    // Each task that serves it and was named to the session.
    #[serde(default)]
    pub said: BTreeSet<String>,
}

// The designated work as recorded.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Designated {
    // What was named: a task (`530 T09`, `standalone S2117`), or a feature whole (`530`).
    pub names: Vec<String>,
    // What `LAST=` named, handed out once no other member is open.
    #[serde(default)]
    pub last: Vec<String>,
    // When it was set, and when it was last set or added to.
    pub utc: String,
    #[serde(default)]
    pub changed: String,
    // The reset of the account's week that ends it, epoch seconds; none until a usage reading gives it.
    #[serde(default)]
    pub reset: Option<u64>,
    // Each task filed meanwhile that came of others, with those.
    #[serde(default)]
    pub parents: BTreeMap<String, Vec<String>>,
    // The tasks in by a mark made as they were filed or tagged ([`OF_REPAIR`], [`SHOWSTOPPER`], [`STATUS_LINE`]).
    #[serde(default)]
    pub marks: BTreeMap<String, String>,
    // The tasks a builder was at when what had them in was taken off: they finish.
    #[serde(default)]
    pub finishing: Vec<String>,
    #[serde(default)]
    pub goal: Option<Goal>,
}

// The record under `common` as written, one past its reset too.
#[must_use]
pub fn recorded(common: &Path) -> Option<Designated> {
    let text = std::fs::read_to_string(common.join(FILE)).ok()?;
    serde_json::from_str(&text).ok()
}

// The designated work standing under `common`; none where the record is absent, unreadable or past its reset.
#[must_use]
pub fn read(common: &Path) -> Option<Designated> {
    recorded(common).filter(|d| !over(d, karo_os::iso::now()))
}

// Whether the week of `d` has reset by `now`.
#[must_use]
#[expect(clippy::cast_precision_loss, reason = "epoch seconds")]
pub fn over(d: &Designated, now: f64) -> bool {
    d.reset.is_some_and(|r| now >= r as f64)
}

// How long a change waits for the lock another holds, in seconds. A GUESS, a knob: a holder writes one small file, so only a stopped one
// is met for longer, and a tree built before the lock was held for the write alone held it for a reading of tens of seconds.
// PROCESS: GUESS
const WAIT_S: f64 = 60.0;

// The record changed by `turn` under its lock, what `turn` leaves written, or removed where it leaves none; what `turn` returned. Every
// other write waits while `turn` runs, so what takes long to work out is read before it, by [`change_from`].
//
// # Errors
// The file's path and the error, where the lock is not had in [`WAIT_S`] or the record cannot be written.
pub fn change<T>(
    common: &Path,
    turn: impl FnOnce(&mut Option<Designated>) -> T,
) -> Result<T, String> {
    let p = common.join(FILE);
    let said = |e: std::io::Error| format!("{}: {e}", p.display());
    let held = || std::io::Error::other("its lock is held");
    let lock = karo_os::tool::flock_within(&common.join(format!("{FILE}.lock")), WAIT_S)
        .and_then(|l| l.ok_or_else(held))
        .map_err(said)?;
    let was = recorded(common);
    let mut d = was.clone();
    let out = turn(&mut d);
    let done = match &d {
        _ if d == was => Ok(()),
        Some(d) => {
            let scratch = common.join(format!("{FILE}.{}.tmp", std::process::id()));
            std::fs::write(&scratch, serde_json::json!(d).to_string() + "\n")
                .and_then(|()| std::fs::rename(&scratch, &p))
        }
        None => std::fs::remove_file(&p),
    };
    karo_os::tool::flock_released(&lock);
    done.map_err(said)?;
    Ok(out)
}

// How many times a change is worked out anew because another write moved the record meanwhile. A GUESS, a knob: each takes seconds, and
// filings seldom come closer.
// PROCESS: GUESS
const AGAIN: usize = 3;

// [`change`] of what takes long to work out: `plan` reads what it needs of the record with no lock held, and `turn` writes what it made
// under the lock. Where another write moved the record meanwhile it is planned again, up to [`AGAIN`] times; the last plan is written
// over whatever stands then, `turn` being given the record as it stands, so that write is kept too.
//
// # Errors
// [`change`]'s.
pub fn change_from<P, T>(
    common: &Path,
    plan: impl Fn(Option<&Designated>) -> P,
    turn: impl Fn(&mut Option<Designated>, P) -> T,
) -> Result<T, String> {
    let mut left = AGAIN;
    loop {
        let seen = recorded(common);
        let made = plan(seen.as_ref());
        let done = change(common, |d| (*d == seen || left == 0).then(|| turn(d, made)))?;
        if let Some(done) = done {
            return Ok(done);
        }
        left -= 1;
    }
}

// The record removed where it is past its reset; it, where it was. A reading takes it as none already, so this only clears it away.
//
// # Errors
// [`change`]'s.
pub fn ended(common: &Path) -> Result<Option<Designated>, String> {
    if recorded(common).is_none_or(|d| !over(&d, karo_os::iso::now())) {
        return Ok(None);
    }
    change(common, |d| {
        let past = d.as_ref().is_some_and(|d| over(d, karo_os::iso::now()));
        past.then(|| d.take()).flatten()
    })
}

// The task `name` filed under a standing designation: its `parents` written down, and the mark `why` that puts it in by itself, if
// any. Whether a designation stands.
//
// # Errors
// [`change`]'s.
pub fn filed(
    common: &Path,
    name: &str,
    parents: &[String],
    why: Option<&str>,
) -> Result<bool, String> {
    if read(common).is_none() {
        return Ok(false);
    }
    change(common, |d| {
        let Some(d) = d else { return false };
        if !parents.is_empty() {
            let of = d.parents.entry(name.to_owned()).or_default();
            of.extend(parents.iter().cloned());
            of.sort();
            of.dedup();
        }
        if let Some(why) = why {
            d.marks.insert(name.to_owned(), why.to_owned());
        }
        true
    })
}

// The tasks `names`, which serve the goal, written down as named to the session.
//
// # Errors
// [`change`]'s.
pub fn said_of_goal(common: &Path, names: &[String]) -> Result<(), String> {
    // a listing that names nothing new waits for no lock
    let said = |g: &Goal| names.iter().all(|n| g.said.contains(n));
    if recorded(common).is_none_or(|d| d.goal.as_ref().is_none_or(said)) {
        return Ok(());
    }
    change(common, |d| {
        if let Some(g) = d.as_mut().and_then(|d| d.goal.as_mut()) {
            g.said.extend(names.iter().cloned());
        }
    })
}

// Each task the record names turned by `turn`, as [`super::run::turned`] turns the priority's: a moved task keeps its place.
//
// # Errors
// [`change`]'s.
pub fn turned(common: &Path, turn: &dyn Fn(&str) -> Option<String>) -> Result<(), String> {
    if recorded(common).is_none() {
        return Ok(());
    }
    let now = |n: &String| turn(n).unwrap_or_else(|| n.clone());
    change(common, |d| {
        for d in d.iter_mut() {
            d.names = d.names.iter().map(now).collect();
            d.last = d.last.iter().map(now).collect();
            d.finishing = d.finishing.iter().map(now).collect();
            if let Some(g) = &mut d.goal {
                let left = std::mem::take(&mut g.left).into_iter();
                g.left = left.map(|(n, why)| (now(&n), why)).collect();
                g.said = g.said.iter().map(now).collect();
            }
            let parents = std::mem::take(&mut d.parents).into_iter();
            d.parents = parents
                .map(|(n, of)| (now(&n), of.iter().map(now).collect()))
                .collect();
            let marks = std::mem::take(&mut d.marks).into_iter();
            d.marks = marks.map(|(n, why)| (now(&n), why)).collect();
        }
    })
}

#[cfg(test)]
mod tests;
