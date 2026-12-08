//! WORK WHOSE HAND-IN IS ALREADY ON ORIGIN/MAIN, ITS BOX STILL OPEN (464 T37): passed over by the ranking and named as owed its tick.
//! Found 2026-11-29: the session's hand merges of staging into main left 34 tasks built and open, and `make builder-next` handed out
//! 462 T594 - built at c6f5301017, on main since about 03:49Z, its done ref deleted by the carry - to a builder who found it done
//! after 3 minutes. The done refs ([`super::Ground::uncarried`]) quiet a task only until its carry; nothing read main after that.
//!
//! A TASK'S HAND-IN, read from the pool's log ([`crate::lane_log::hand_ins`]), is the LAST of:
//! 1. a `done` line naming it (`"detail": "462 T594"`) - its own;
//! 2. a `done` line of another task whose commit's message names it as BUILT INSIDE that hand-in ([`inside`]): a line opening
//!    `Built here: T23` (451 T307's form, the one the tools define and the tick reads; 464 T24's commit). Only that form: prose
//!    names nothing built - neither a mention (`T39/T40 placed after T38`) nor a `closes 464 T38` or `(and T32's fix)` (468 T121:
//!    468 T112's hand-in c8542339d0 quoted "the fix-up's 'closes 472 T36's warning'" and the queue listed 472 T36 built inside it).
//!    A batch fix-up's `done` line, no hand-in, is read for these lines alone (477 T161, [`crate::lane_log::hand_ins_and_fix_ups`]).
//!
//! It is OWED ITS TICK where that commit is an ancestor of [`MAIN`], the lane's log has not ejected it
//! ([`crate::lane_log::ejected`]: an eject by revert leaves it in main's ancestry, reverted - 462 T570, review f25 of lane-21), and
//! the task's box is open. The LAST, not any: a task handed in
//! again after a hand-in that reached main (a closing half after its build half, a repair after an ejection) waits on the newer one.
//! Git calls for the whole log, not a task (one `git log --no-walk` for the messages, one `git rev-list` for what main lacks, and
//! 464 T80's for staging and develop, asked only of what main lacks), so the Stop guard's reading stays a few walks; where [`MAIN`]
//! cannot be read nothing is owed (the safe side: the task is offered, as before).
//!
//! HANDED IN, OWED ITS LANDING (464 T80): under the staged tiers a box stays open on `develop` until its batch reaches main, and
//! the carry deletes its done ref when `staging` takes it, so on 2026-11-30 ~00:50Z `make builder-next` ranked 461 T207, T210 and
//! 462 T582, T588, T604, T608, T611 first, all handed in. A task whose last hand-in is not on [`MAIN`] but on [`STAGING`] or
//! [`DEVELOP`] (by ancestry, less the ejected, as for main) is passed over too and listed apart, owed its landing, not its tick
//! ([`At`]). Each branch's walk is asked only of the hand-ins the branches before it lack, so a log all on main walks once.
//!
//! ONLY WHAT THAT HAND-IN COMPLETES (477 T27): a task whose last hand-in's message does not complete it - a measurement's task on a
//! `Leaves open:` line, or on no `Completes:` line where the message has one ([`super::completes::ticked`], 461 T247) - is owed
//! nothing and offered as before: no landing ticks it, and the lane's owed tick (477 T24) reads it by the same function, so
//! `make builder-next` no longer names it owed its tick with a `make tick` line the lane never makes.
// GUARD_EDIT_OK: feature 477 T27 - builder-next's owed reading narrowed by the hand-in message's Completes:/Leaves open: lines
// GUARD_EDIT_OK: feature 464 T37 - a new operation: the ranking passes over work whose hand-in is on origin/main
// GUARD_EDIT_OK: feature 464 T80 - fixing the policy offering tasks already handed in onto staging or develop
// GUARD_EDIT_OK: feature 468 T121 - prose quoting "closes ..." no longer reads as a task built inside a hand-in

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::lane_log::HandIn;

/// The ref a hand-in is read against: the clone's origin/main as last fetched.
pub const MAIN: &str = "refs/remotes/origin/main";
/// The tools' branch a hand-in lands on at `hand-in-base` `staged` (461 plan D17).
pub const STAGING: &str = "refs/heads/staging";
/// The branch the correctness tier moves to `staging`'s snapshot, whose batch the lane lands on main.
pub const DEVELOP: &str = "refs/heads/develop";

/// Where a task's last hand-in stands (464 T80): on [`MAIN`], owed its tick; or on [`STAGING`] or [`DEVELOP`] only, owed its landing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum At {
    Main,
    Staging,
    Develop,
}

impl At {
    /// The branch as a reader names it.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            At::Main => "origin/main",
            At::Staging => "staging",
            At::Develop => "develop",
        }
    }
}

/// Where another hand-in built a task: that hand-in's name and the form read ([`Owed::inside`]).
type Inside = Option<(String, String)>;

/// A task passed over, its box open: owed its tick (its hand-in on [`MAIN`]) or its landing (on [`STAGING`] or [`DEVELOP`] only).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owed {
    pub key: String,
    pub task: String,
    /// The hand-in's commit.
    pub commit: String,
    /// Where another hand-in built it: that hand-in's name (`464 T24`) and the form its message names it by (`Built here: T23`).
    pub inside: Inside,
    /// Where the hand-in stands.
    pub at: At,
}

impl Owed {
    /// Handed in and owed its landing (not yet on [`MAIN`]), not its tick.
    #[must_use]
    pub fn landing(&self) -> bool {
        self.at != At::Main
    }

    /// As a reader names it: `462 T594`.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{} {}", self.key, self.task)
    }

    /// The form read, for a list: `its done line's c6f5301017 is on origin/main`, or `built inside 464 T24's hand-in 0e16c8857e
    /// (Built here: T23), on origin/main`; a hand-in owed its landing ends `on staging, not yet on origin/main`.
    #[must_use]
    pub fn why(&self) -> String {
        let short = self.commit.get(..10).unwrap_or(&self.commit);
        let on = match self.at {
            At::Main => At::Main.word().to_owned(),
            at => format!("{}, not yet on {}", at.word(), At::Main.word()),
        };
        match &self.inside {
            None => format!("its done line's {short} is on {on}"),
            Some((by, form)) => {
                format!("built inside {by}'s hand-in {short} ({form}), on {on}")
            }
        }
    }
}

// GUARD_EDIT_OK: feature 477 T161 - a late note's lettered box (T07a) named on a Built here: line is read
/// A task id at the head of `word` (`T32's`, `T38)`, `T23,`, a late note's `T07a`): its alphanumeric head a task id
/// ([`crate::builder_queue::is_task`]), then the word's end or a mark that is no letter or digit.
fn task_at(word: &str) -> Option<String> {
    let head = word
        .find(|c: char| !c.is_alphanumeric())
        .map_or(word, |n| &word[..n]);
    crate::builder_queue::is_task(head).then(|| head.to_owned())
}

/// THE TASKS A HAND-IN'S MESSAGE NAMES AS BUILT INSIDE IT (the module's form 2), as `(key, task, form)`, `key` the hand-in's own
/// feature's: each task a line opening `Built here:` names.
#[must_use]
pub fn inside(key: &str, message: &str) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for line in message.lines() {
        if let Some(rest) = line.trim().strip_prefix("Built here:") {
            let named = rest
                .split_whitespace()
                .take_while(|w| *w == "and" || task_at(w).is_some())
                .filter_map(task_at);
            out.extend(named.map(|t| (key.to_owned(), t.clone(), format!("Built here: {t}"))));
        }
    }
    out
}

/// THE RULE, pure: of `hand_ins` in the log's order, each task's last ([`inside`] reading `messages` by commit), owed where its box
/// is among `open` (each key's open ids, in `tasks.md`'s order), `at` places its commit ([`At`]) and its message completes it
/// ([`super::completes::ticked`], 477 T27) - in `open`'s order.
#[must_use]
pub fn owed(
    hand_ins: &[HandIn],
    open: &BTreeMap<String, Vec<String>>,
    messages: &BTreeMap<String, String>,
    at: &BTreeMap<String, At>,
) -> Vec<Owed> {
    // each (key, task)'s last hand-in: its commit, and where another built it (`Owed::inside`)
    let mut last: BTreeMap<(String, String), (String, Inside)> = BTreeMap::new();
    for h in hand_ins {
        // each task by its own feature (464 T129 f71): `462 T621,464:T82` is 464 T82's hand-in, not `(462, 464:T82)`'s
        let owned = h.owned();
        for p in &owned {
            last.insert(p.clone(), (h.commit.clone(), None));
        }
        let text = messages.get(&h.commit).map_or("", String::as_str);
        // GUARD_EDIT_OK: feature 477 T161 - a fix-up owns no task (`lane_log::hand_ins_and_fix_ups`): named by its repair
        let by = match &h.repair_of {
            Some(r) if h.tasks.is_empty() => format!("{} fix-up {r}", h.feature),
            _ => format!("{} {}", h.feature, h.tasks.join(",")),
        };
        for (k, t, form) in inside(&h.feature, text) {
            if !owned.contains(&(k.clone(), t.clone())) {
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
            let text = messages.get(commit).map_or("", String::as_str);
            let completed = !super::completes::ticked(std::slice::from_ref(id), text).is_empty();
            if let Some(at) = at.get(commit).filter(|_| completed) {
                out.push(Owed {
                    key: key.clone(),
                    task: id.clone(),
                    commit: commit.clone(),
                    inside: inside.clone(),
                    at: *at,
                });
            }
        }
    }
    out
}

/// A git call's stdout in `clone`, `commits` after `args`; none where it fails.
fn git(clone: &Path, args: &[&str], commits: &[&String]) -> Option<String> {
    // its start retried (462 T647)
    let o = crate::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(clone)
            .args(args)
            .args(commits),
    )
    .ok()?;
    o.status
        .success()
        .then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

/// THE ONE READER: the tasks of the clone at `clone` (its git common directory `common`) owed their tick, the hand-ins read from the
/// pool's log and each key's open boxes by `open_of` (in `tasks.md`'s order, none for a key with no directory).
pub fn read(clone: &Path, common: &Path, open_of: &dyn Fn(&str) -> Vec<String>) -> Vec<Owed> {
    let pool = crate::lane_log::lines_of(&common.join(super::super::LOG));
    let lane = crate::lane_log::lines_of(
        &common
            .join(crate::lane_wake::DIR)
            .join(crate::lane_wake::FILE),
    );
    read_from(clone, &pool, &lane, open_of)
}

// GUARD_EDIT_OK: feature 470 T135 - the ranking's own parsed logs, not a second parse of each
/// [`read`] over the pool's log `pool` and the lane's log `lane` as a ranking already parsed them ([`super::super::Reads`], 470
/// T135: this reader parsed both again, 0.2 of the ranking's 8.8 billion instructions on 2026-12-05).
pub(super) fn read_from(
    clone: &Path,
    pool: &[serde_json::Value],
    lane: &[serde_json::Value],
    open_of: &dyn Fn(&str) -> Vec<String>,
) -> Vec<Owed> {
    // GUARD_EDIT_OK: feature 477 T161 - a fix-up's message read for its Built here: lines
    let all = crate::lane_log::hand_ins_and_fix_ups(pool);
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
    // an EJECTED hand-in is on no branch (review f25 of lane-21): an eject by revert leaves the commit in the ancestry, reverted
    // GUARD_EDIT_OK: feature 470 T56 - a moot answers its repair's eject: the mooted hand-in on staging is owed its landing
    let lane = unmooted(lane, pool);
    owed(&ours, &open, &messages, &placed(clone, &messages, &lane))
}

/// THE LANE'S LOG LESS EACH `eject` LINE WHOSE REPAIR THE POOL'S LOG `pool` ANSWERS MOOT (470 T56, the 2026-12-02 case): 475 T02's
/// hand-in 7207d05bfe stood on staging, check-668's eject of it could not make its revert (integrate repair r142), and
/// `make repair-moot R=r142` answered the repair - its change stands (a moot needs the change's added lines standing on the
/// branch, the lane crate's `moot.rs`). Read as ejected still, the hand-in was placed on no branch and `make builder-next`
/// re-picked the built task.
///
/// AND THAT CHANGE OUT OF ITS BATCH'S `landed` LINE'S `ejected` LIST (468 T169, the 2026-12-05 case): lane-171 ejected 463
/// T149,T153,T155's 562ef8922f (repair r228) by an `eject` line and its `landed` line's list both, the revert never made; r228 was
/// answered moot, the list still read the hand-in ejected, and the pool-idle Stop offered the three as a fresh build. The list is
/// the landing's record of the same eject, so the moot answers it too - for that batch and change alone: a change ejected beside it,
/// or ejected again in a later batch, stays ejected.
///
/// ITS `eject` AND `landed` LINES ALONE (470 T135): all an ejection's reading ([`crate::lane_log::ejected`]) asks of it.
// GUARD_EDIT_OK: feature 468 T169 - a moot answers its batch's landed line's ejected list too
// GUARD_EDIT_OK: feature 470 T135 - the moots gathered in one pass of the pool's log, not one pass an eject line
fn unmooted(lane: &[serde_json::Value], pool: &[serde_json::Value]) -> Vec<serde_json::Value> {
    // the repairs some `moot` line answers, gathered once (470 T135)
    let moots = crate::lane_log::moots(pool);
    let answered = |l: &serde_json::Value| {
        l["event"] == "eject" && l["repair"].as_str().is_some_and(|r| moots.contains(r))
    };
    // (batch, change) of each eject a moot answers
    let mooted: Vec<(String, String)> = lane
        .iter()
        .filter(|l| answered(l))
        .filter_map(|l| {
            Some((
                l["batch"].as_str()?.to_owned(),
                l["change"].as_str()?.to_owned(),
            ))
        })
        .collect();
    // only the `eject` and `landed` lines, the ones [`crate::lane_log::ejected`] reads - the reading [`placed`] asks of it (470 T135:
    // the whole log was copied, some 10,000 lines, for the 1 in 10 it reads)
    lane.iter()
        .filter(|l| l["event"] == "eject" || l["event"] == "landed")
        .filter(|l| !answered(l))
        .cloned()
        .map(|mut l| {
            let batch = l["batch"].as_str().unwrap_or_default().to_owned();
            let landed = l["event"] == "landed";
            let list = l
                .get_mut("ejected")
                .and_then(serde_json::Value::as_array_mut);
            if let Some(list) = list.filter(|_| landed) {
                list.retain(|c| {
                    !c.as_str().is_some_and(|c| {
                        mooted
                            .iter()
                            .any(|(b, m)| *b == batch && crate::lane_log::names(m, c))
                    })
                });
            }
            l
        })
        .collect()
}

/// WHERE EACH HAND-IN STANDS (464 T80): the commits of `messages` (those the clone holds) on [`MAIN`], else [`STAGING`], else
/// [`DEVELOP`], by ancestry, less those the lane's log `lane` ejected. Each branch is asked only of the commits the branches before
/// it lack. Where [`MAIN`] cannot be read nothing is placed (the safe side: the task is offered, as before); a missing `staging` or
/// `develop` places nothing on it.
fn placed(
    clone: &Path,
    messages: &BTreeMap<String, String>,
    lane: &[serde_json::Value],
) -> BTreeMap<String, At> {
    let mut left: Vec<&String> = messages.keys().collect();
    let mut at = BTreeMap::new();
    // GUARD_EDIT_OK: feature 470 T135 - the lane's log indexed once, not once a branch
    let index = crate::lane_log::Mentions::new(lane);
    for (place, rev) in [
        (At::Main, MAIN),
        (At::Staging, STAGING),
        (At::Develop, DEVELOP),
    ] {
        if left.is_empty() {
            break;
        }
        // what `rev` lacks of them (`^rev` then the commits); `--ignore-missing` would read a missing `rev` as lacking all
        let lacks = git(clone, &["rev-parse", "--verify", "--quiet", rev], &[]).and_then(|_| {
            git(
                clone,
                &["rev-list", "--ignore-missing", "--not", rev, "--not"],
                &left,
            )
        });
        let Some(lacks) = lacks else {
            if place == At::Main {
                break;
            }
            continue;
        };
        let lacks: BTreeSet<&str> = lacks.lines().collect();
        let held: BTreeSet<String> = left
            .iter()
            .filter(|c| !lacks.contains(c.as_str()))
            .map(|c| (*c).clone())
            .collect();
        left.retain(|c| !held.contains(*c));
        // [`crate::lane_log::less_ejected`]'s reading
        for c in held.into_iter().filter(|c| !index.ejected(c, lane)) {
            at.insert(c, place);
        }
    }
    at
}
