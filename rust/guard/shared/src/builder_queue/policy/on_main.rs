//! WORK WHOSE HAND-IN IS ALREADY ON ORIGIN/MAIN, ITS BOX STILL OPEN (464 T37): passed over by the ranking and named as owed its tick.
//! Found 2026-11-29: the session's hand merges of staging into main left 34 tasks built and open, and `make builder-next` handed out
//! 462 T594 - built at c6f5301017, on main since about 03:49Z, its done ref deleted by the carry - to a builder who found it done
//! after 3 minutes. The done refs ([`super::Ground::uncarried`]) quiet a task only until its carry; nothing read main after that.
//!
//! A TASK'S HAND-IN, read from the pool's log ([`crate::lane_log::hand_ins`]), is the LAST of:
//! 1. a `done` line naming it (`"detail": "462 T594"`) - its own;
//! 2. a `done` line of another task whose commit's message names it as BUILT INSIDE that hand-in ([`inside`]): the line
//!    `Built here: T23` (451 T307's form, 464 T24's commit), `closes 464 T38` (464 T45's subject) or `(and T32's fix)` (464 T20's
//!    subject). Only those three forms: a message that merely mentions a task (`T39/T40 placed after T38`) names nothing built.
//!
//! It is OWED ITS TICK where that commit is an ancestor of [`MAIN`], the lane's log has not ejected it
//! ([`crate::lane_log::ejected`]: an eject by revert leaves it in main's ancestry, reverted - 462 T570, review f25 of lane-21), and
//! the task's box is open. The LAST, not any: a task handed in
//! again after a hand-in that reached main (a closing half after its build half, a repair after an ejection) waits on the newer one.
//! Two git calls for the whole log (one `git log --no-walk` for the messages, one `git rev-list` for what main lacks), so the Stop
//! guard's reading stays one walk; where [`MAIN`] cannot be read nothing is owed (the safe side: the task is offered, as before).
// GUARD_EDIT_OK: feature 464 T37 - a new operation: the ranking passes over work whose hand-in is on origin/main

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::lane_log::HandIn;

/// The ref a hand-in is read against: the clone's origin/main as last fetched.
pub const MAIN: &str = "refs/remotes/origin/main";

/// Where another hand-in built a task: that hand-in's name and the form read ([`Owed::inside`]).
type Inside = Option<(String, String)>;

/// A task owed its tick: its hand-in is on [`MAIN`] and its box is open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owed {
    pub key: String,
    pub task: String,
    /// The hand-in's commit.
    pub commit: String,
    /// Where another hand-in built it: that hand-in's name (`464 T24`) and the form its message names it by (`Built here: T23`).
    pub inside: Inside,
}

impl Owed {
    /// As a reader names it: `462 T594`.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{} {}", self.key, self.task)
    }

    /// The form read, for a list: `its done line's c6f5301017 is on origin/main`, or `built inside 464 T24's hand-in 0e16c8857e
    /// (Built here: T23), on origin/main`.
    #[must_use]
    pub fn why(&self) -> String {
        let short = self.commit.get(..10).unwrap_or(&self.commit);
        match &self.inside {
            None => format!("its done line's {short} is on origin/main"),
            Some((by, form)) => {
                format!("built inside {by}'s hand-in {short} ({form}), on origin/main")
            }
        }
    }
}

/// A task id at the head of `word` (`T32's`, `T38)`, `T23,`): `T` and digits, then the word's end or a mark that is no letter or digit.
fn task_at(word: &str) -> Option<String> {
    let digits = word.strip_prefix('T')?;
    let n = digits
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(digits.len());
    let after = digits[n..].chars().next();
    (n > 0 && !after.is_some_and(char::is_alphanumeric)).then(|| format!("T{}", &digits[..n]))
}

/// THE TASKS A HAND-IN'S MESSAGE NAMES AS BUILT INSIDE IT (the module's form 2), as `(key, task, form)`: `key` the hand-in's own
/// feature's unless `closes <key> T<n>` names another.
#[must_use]
pub fn inside(key: &str, message: &str) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for line in message.lines() {
        if let Some(rest) = line.trim().strip_prefix("Built here:") {
            let named = rest
                .split_whitespace()
                .take_while(|w| *w == "and" || task_at(w).is_some())
                .filter_map(task_at);
            out.extend(named.map(|t| (key.to_owned(), format!("Built here: {t}"), t)));
        }
    }
    for lead in ["closes ", "Closes "] {
        for (i, _) in message.match_indices(lead) {
            let mut words = message[i + lead.len()..].split_whitespace();
            let first = words.next().unwrap_or_default();
            let (k, word) = if !first.is_empty() && first.chars().all(|c| c.is_ascii_digit()) {
                (first, words.next().unwrap_or_default())
            } else {
                (key, first)
            };
            out.extend(task_at(word).map(|t| (k.to_owned(), format!("{lead}{k} {t}"), t)));
        }
    }
    for (i, _) in message.match_indices("(and ") {
        let word = message[i + 5..]
            .split_whitespace()
            .next()
            .unwrap_or_default();
        out.extend(task_at(word).map(|t| (key.to_owned(), format!("(and {word}"), t)));
    }
    out.into_iter().map(|(k, form, t)| (k, t, form)).collect()
}

/// THE RULE, pure: of `hand_ins` in the log's order, each task's last ([`inside`] reading `messages` by commit), owed where its box
/// is among `open` (each key's open ids, in `tasks.md`'s order) and `on_main` holds its commit - in `open`'s order.
#[must_use]
pub fn owed(
    hand_ins: &[HandIn],
    open: &BTreeMap<String, Vec<String>>,
    messages: &BTreeMap<String, String>,
    on_main: &BTreeSet<String>,
) -> Vec<Owed> {
    // each (key, task)'s last hand-in: its commit, and where another built it (`Owed::inside`)
    let mut last: BTreeMap<(String, String), (String, Inside)> = BTreeMap::new();
    for h in hand_ins {
        for t in &h.tasks {
            last.insert((h.feature.clone(), t.clone()), (h.commit.clone(), None));
        }
        let text = messages.get(&h.commit).map_or("", String::as_str);
        let by = format!("{} {}", h.feature, h.tasks.join(","));
        for (k, t, form) in inside(&h.feature, text) {
            if !(k == h.feature && h.tasks.contains(&t)) {
                last.insert((k, t), (h.commit.clone(), Some((by.clone(), form))));
            }
        }
    }
    let mut out = Vec::new();
    for (key, ids) in open {
        for id in ids {
            let Some((commit, inside)) = last.get(&(key.clone(), id.clone())) else {
                continue;
            };
            if on_main.contains(commit) {
                out.push(Owed {
                    key: key.clone(),
                    task: id.clone(),
                    commit: commit.clone(),
                    inside: inside.clone(),
                });
            }
        }
    }
    out
}

/// A git call's stdout in `clone`, `commits` after `args`; none where it fails.
fn git(clone: &Path, args: &[&str], commits: &[&String]) -> Option<String> {
    let o = std::process::Command::new("git")
        .arg("-C")
        .arg(clone)
        .args(args)
        .args(commits)
        .output()
        .ok()?;
    o.status
        .success()
        .then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

/// THE ONE READER: the tasks of the clone at `clone` (its git common directory `common`) owed their tick, the hand-ins read from the
/// pool's log and each key's open boxes by `open_of` (in `tasks.md`'s order, none for a key with no directory).
pub fn read(clone: &Path, common: &Path, open_of: &dyn Fn(&str) -> Vec<String>) -> Vec<Owed> {
    let all =
        crate::lane_log::hand_ins(&crate::lane_log::lines_of(&common.join(super::super::LOG)));
    let keys: BTreeSet<&str> = all.iter().map(|h| h.feature.as_str()).collect();
    let open: BTreeMap<String, Vec<String>> = keys
        .into_iter()
        .map(|k| (k.to_owned(), open_of(k)))
        .filter(|(_, ids)| !ids.is_empty())
        .collect();
    // only a feature with an open box can owe a tick, so only its hand-ins are read
    let ours: Vec<HandIn> = all
        .into_iter()
        .filter(|h| open.contains_key(&h.feature))
        .collect();
    let commits: Vec<&String> = ours.iter().map(|h| &h.commit).collect();
    let log = git(
        clone,
        &[
            "log",
            "--no-walk=unsorted",
            "--ignore-missing",
            "--format=%H%x00%B%x1e",
        ],
        &commits,
    )
    .unwrap_or_default();
    let messages: BTreeMap<String, String> = log
        .split('\x1e')
        .filter_map(|m| m.trim_start().split_once('\0'))
        .map(|(h, b)| (h.to_owned(), b.to_owned()))
        .collect();
    // what main lacks of them (`^MAIN` then the commits); a commit the clone lacks has no message read, so is never on main
    let lacks = git(
        clone,
        &["rev-list", "--ignore-missing", "--not", MAIN, "--not"],
        &commits,
    );
    let Some(lacks) = lacks.filter(|_| !commits.is_empty()) else {
        return Vec::new();
    };
    let lacks: BTreeSet<&str> = lacks.lines().collect();
    let held: BTreeSet<String> = messages
        .keys()
        .filter(|c| !lacks.contains(c.as_str()))
        .cloned()
        .collect();
    // an EJECTED hand-in is not on main (review f25 of lane-21): an eject by revert leaves the commit in main's ancestry, reverted
    let lane = crate::lane_log::lines_of(
        &common
            .join(crate::lane_wake::DIR)
            .join(crate::lane_wake::FILE),
    );
    let on_main = crate::lane_log::less_ejected(held, &lane);
    owed(&ours, &open, &messages, &on_main)
}
