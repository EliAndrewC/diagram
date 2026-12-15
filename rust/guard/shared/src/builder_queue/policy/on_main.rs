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
//! [`DEVELOP`] (by ancestry, less the ejected, as for main) is passed over too ([`At`]). Each branch's walk is asked only of the
//! hand-ins the branches before it lack, so a log all on main walks once.
//!
//! ON DEVELOP, OWED ITS TICK (477 T203; `TASK_TICK_BRANCH`): since 486 T05 (plan D2) a box ticks inside the hand-in that carries
//! its work, onto `staging`, and reaches `develop` with it; since 486 T06 and T07 (plan D3) neither the correctness tier's promotion
//! nor a lane batch's landing ticks anything. So a box still open under its hand-in is one handed in before 486 T05 (made by
//! `make tick`, 486 T13): one [`DEVELOP`] holds is owed its TICK, as one on [`MAIN`] is; one on [`STAGING`] alone is owed its
//! PROMOTION ([`Owed::promotion`]), as `waits=` reads a box on `develop` (486 T04). `develop` is asked before `staging`, which holds it: asked
//! after, every hand-in on `develop` read as on `staging`, and `make builder-next` said a refused tick's task waited on its landing.
//!
//! ONLY WHAT THAT HAND-IN COMPLETES (477 T27): a task whose last hand-in's message does not complete it - a measurement's task on a
//! `Leaves open:` line, or on no `Completes:` line where the message has one ([`super::completes::ticked`], 461 T247) - is owed
//! nothing and offered as before: no landing ticks it, and the lane's owed tick (477 T24, removed by 486 T06) read it by the same
//! function, so `make builder-next` no longer names it owed its tick with a `make tick` line the lane never makes.
//!
//! UNTIL ITS REST CLOSES (477 T298): a task left open by `Leaves open: X -> Y` is owed as a completed one is once every rest `Y` is
//! closed - ticked, or withdrawn (its box ticked) - so `make tick` makes it ([`super::completes::closed_rests`]). Found
//! 2026-12-09: 477 T01 (33f5675903, on main) left open to T270; T270 was withdrawn moot and T01 stayed open, offered by the pool,
//! until the session ticked it by hand. A rest left open in turn holds its task until the rest itself ticks, one step later.
// PROCESS: TASK_TICK_BRANCH.done_on_develop
// GUARD_EDIT_OK: feature 477 T298 - a left-open task owed its tick once its rests are closed; no guard loosened
// GUARD_EDIT_OK: feature 477 T27 - builder-next's owed reading narrowed by the hand-in message's Completes:/Leaves open: lines
// GUARD_EDIT_OK: feature 464 T37 - a new operation: the ranking passes over work whose hand-in is on origin/main
// GUARD_EDIT_OK: feature 464 T80 - fixing the policy offering tasks already handed in onto staging or develop
// GUARD_EDIT_OK: feature 468 T121 - prose quoting "closes ..." no longer reads as a task built inside a hand-in
// GUARD_EDIT_OK: feature 477 T203 - a hand-in on develop is owed its tick (477 T198 ticks there), one on staging alone its promotion

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::lane_log::HandIn;

/// The ref a hand-in is read against: the clone's origin/main as last fetched.
pub const MAIN: &str = "refs/remotes/origin/main";
/// The tools' branch a hand-in lands on at `hand-in-base` `staged` (461 plan D17), promoted to [`DEVELOP`] by the correctness tier.
pub const STAGING: &str = "refs/heads/staging";
/// The branch the correctness tier moves to `staging`'s snapshot, ticking nothing since 486 T06 (each hand-in carries its own tick,
/// 486 T05); the lane lands its batch on main.
pub const DEVELOP: &str = "refs/heads/develop";

/// Where a task's last hand-in stands (464 T80): on [`MAIN`] or [`DEVELOP`], owed its tick; or on [`STAGING`] only, owed its
/// promotion (477 T203).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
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

/// A task passed over, its box open: owed its tick (its hand-in on [`MAIN`] or [`DEVELOP`]) or its promotion (on [`STAGING`] only).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Owed {
    pub key: String,
    pub task: String,
    /// The hand-in's commit.
    pub commit: String,
    /// Where another hand-in built it: that hand-in's name (`464 T24`) and the form its message names it by (`Built here: T23`).
    pub inside: Inside,
    /// Where the hand-in stands.
    pub at: At,
    // GUARD_EDIT_OK: feature 477 T298 - a left-open task owed its tick once its rest is closed, the rest named in its why
    /// The rests its hand-in left it open to, every one closed (477 T298; `461:T13` where another feature's), or none where its
    /// message completes it.
    pub rest: Vec<String>,
}

impl Owed {
    /// Handed in and owed its promotion to [`DEVELOP`] (on [`STAGING`] alone), not its tick (477 T203; its tick owed there once it
    /// stands on [`DEVELOP`], 486 T13).
    #[must_use]
    pub fn promotion(&self) -> bool {
        self.at == At::Staging
    }

    /// As a reader names it: `462 T594`.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{} {}", self.key, self.task)
    }

    /// The form read, for a list: `its done line's c6f5301017 is on origin/main`, or `built inside 464 T24's hand-in 0e16c8857e
    /// (Built here: T23), on origin/main`, or `... is on develop`; a hand-in owed its promotion ends `on staging, not yet on develop`.
    #[must_use]
    pub fn why(&self) -> String {
        let short = self.commit.get(..10).unwrap_or(&self.commit);
        let on = match self.at {
            At::Staging => format!("{}, not yet on {}", At::Staging.word(), At::Develop.word()),
            at => at.word().to_owned(),
        };
        let base = match &self.inside {
            None => format!("its done line's {short} is on {on}"),
            Some((by, form)) => {
                format!("built inside {by}'s hand-in {short} ({form}), on {on}")
            }
        };
        // GUARD_EDIT_OK: feature 477 T298 - a left-open task's closed rests named in its why
        if self.rest.is_empty() {
            return base;
        }
        let rest = self.rest.join(", ");
        let (s, are) = if self.rest.len() == 1 {
            ("rest", "is")
        } else {
            ("rests", "are")
        };
        format!(
            "{base}, and its {s} {rest} {are} closed ({} {} -> {rest})",
            super::completes::LEAVES,
            self.task
        )
    }
}

// GUARD_EDIT_OK: feature 477 T161 - a late note's lettered box (T07a) named on a Built here: line is read
// GUARD_EDIT_OK: feature 477 T161 fix-up r353 (review f373) - another feature's task, `481:T22`, read under its own feature
/// A task id at the head of `word` (`T32's`, `T38)`, `T23,`, a late note's `T07a`), and another feature's (`481:T22`, the form
/// [`crate::lane_log::own`] reads off a done line spanning features): its feature where it names one (digits, then a colon), and
/// its alphanumeric head a task id ([`crate::builder_queue::is_task`]), then the word's end or a mark that is no letter or digit.
#[must_use]
pub fn task_at(word: &str) -> Option<(Option<String>, String)> {
    let (feature, rest) = match word.split_once(':') {
        Some((f, rest)) if !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()) => {
            (Some(f), rest)
        }
        _ => (None, word),
    };
    let head = rest
        .find(|c: char| !c.is_alphanumeric())
        .map_or(rest, |n| &rest[..n]);
    crate::builder_queue::is_task(head).then(|| (feature.map(str::to_owned), head.to_owned()))
}

/// A task as a `Built here:` line or `ALSO=` writes it: `T22`, or `481:T22` where it names its feature.
#[must_use]
pub fn written(feature: Option<&str>, task: &str) -> String {
    feature.map_or_else(|| task.to_owned(), |f| format!("{f}:{task}"))
}

/// Each task a line opening `Built here:` names, in the message's order, with its feature where it names one ([`task_at`]).
#[must_use]
pub fn built_here(message: &str) -> Vec<(Option<String>, String)> {
    let mut out = Vec::new();
    for line in message.lines() {
        if let Some(rest) = line.trim().strip_prefix("Built here:") {
            let named = rest
                .split_whitespace()
                .take_while(|w| *w == "and" || task_at(w).is_some())
                .filter_map(task_at);
            out.extend(named);
        }
    }
    out
}

/// THE TASKS A HAND-IN'S MESSAGE NAMES AS BUILT INSIDE IT (the module's form 2), as `(key, task, form)`: each task a line opening
/// `Built here:` names ([`built_here`]), `key` the feature it names (`481:T22`) or else the hand-in's own, `key`.
#[must_use]
pub fn inside(key: &str, message: &str) -> Vec<(String, String, String)> {
    built_here(message)
        .into_iter()
        .map(|(f, t)| {
            let form = format!("Built here: {}", written(f.as_deref(), &t));
            (f.unwrap_or_else(|| key.to_owned()), t, form)
        })
        .collect()
}

/// The features of a FIX-UP's `done` line where it spans more than one (`spans`, its features by commit: lane-283's r342 named
/// 477's tasks and 481:T05); none for any other line.
fn spanned<'a>(
    h: &HandIn,
    spans: &'a BTreeMap<String, BTreeSet<String>>,
) -> Option<&'a BTreeSet<String>> {
    spans
        .get(&h.commit)
        .filter(|s| h.repair_of.is_some() && h.tasks.is_empty() && s.len() > 1)
}

// GUARD_EDIT_OK: feature 477 T162 (review f374 of lane-300) - a spanning fix-up's bare id ambiguous where two features have it at all
/// The feature a bare id `task` of `h`'s `Built here:` lines is read under: the hand-in's own, but in a fix-up spanning features
/// ([`spanned`]) the one of them that has that id at all - an open box (`open`) or any box, ticked too (`known`) - none where two or
/// none do. WHY (review f373 of lane-300): read under the leading feature alone, a fix-up's bare `T05` built for 481 left 481's box
/// unread and made 477's T05, unbuilt, owed a tick the lane makes with no gate. AT ALL, NOT OPEN (477 T162, review f374): read by open
/// boxes alone, the answer moved as boxes were ticked - a bare `T40` built for 481, ambiguous while both T40s were open, became 477's
/// once 481's was ticked by hand, and 477's unbuilt T40 was owed its tick.
fn bare_key(
    h: &HandIn,
    task: &str,
    spans: &BTreeMap<String, BTreeSet<String>>,
    open: &BTreeMap<String, Vec<String>>,
    known: &BTreeMap<String, BTreeSet<String>>,
) -> Option<String> {
    let Some(span) = spanned(h, spans) else {
        return Some(h.feature.clone());
    };
    let mut has = span.iter().filter(|k| {
        open.get(*k)
            .is_some_and(|ids| ids.iter().any(|i| i == task))
            || known.get(*k).is_some_and(|ids| ids.contains(task))
    });
    match (has.next(), has.next()) {
        (Some(k), None) => Some(k.clone()),
        _ => None,
    }
}

/// THE RULE, pure: of `hand_ins` in the log's order, each task's last ([`inside`] reading `messages` by commit), owed where its box
/// is among `open` (each key's open ids, in `tasks.md`'s order), `at` places its commit ([`At`]) and its message completes it
/// ([`super::completes::ticked`], 477 T27) or leaves it open only to rests `open` holds closed ([`super::completes::closed_rests`],
/// 477 T298; `GUARD_EDIT_OK`: feature 477 T298 - the owed rule's doc) - in `open`'s order. A bare id of a fix-up spanning features (`spans`) is read by
/// [`bare_key`], over `known`, each feature's every id, open or ticked.
#[must_use]
pub fn owed(
    hand_ins: &[HandIn],
    open: &BTreeMap<String, Vec<String>>,
    messages: &BTreeMap<String, String>,
    at: &BTreeMap<String, At>,
    spans: &BTreeMap<String, BTreeSet<String>>,
    known: &BTreeMap<String, BTreeSet<String>>,
) -> Vec<Owed> {
    // each (key, task)'s last hand-in: its commit, and where another built it (`Owed::inside`)
    let mut last: BTreeMap<(String, String), (String, Inside)> = BTreeMap::new();
    // GUARD_EDIT_OK: feature 477 T275 - a commit's message read under its hand-in's feature, so a bare id is that feature's
    let mut feature_of: BTreeMap<&str, &str> = BTreeMap::new();
    for h in hand_ins {
        feature_of.insert(&h.commit, &h.feature);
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
        for (f, t) in built_here(text) {
            let form = format!("Built here: {}", written(f.as_deref(), &t));
            let Some(k) = f.or_else(|| bare_key(h, &t, spans, open, known)) else {
                continue;
            };
            if !owned.contains(&(k.clone(), t.clone())) {
                last.insert((k, t), (h.commit.clone(), Some((by.clone(), form))));
            }
        }
    }
    // GUARD_EDIT_OK: feature 477 T298 - a rest's box read open in its own feature, as [`left`] reads it
    let is_open = |(k, t): &super::completes::Task| open.get(k).is_some_and(|ids| ids.contains(t));
    let mut out = Vec::new();
    for (key, ids) in open {
        for id in ids {
            let Some((commit, inside)) = last.get(&(key.clone(), id.clone())) else {
                continue;
            };
            let text = messages.get(commit).map_or("", String::as_str);
            let feature = feature_of
                .get(commit.as_str())
                .copied()
                .unwrap_or(key.as_str());
            let task = [format!("{key}:{id}")];
            let completed = !super::completes::ticked(feature, &task, text).is_empty();
            // GUARD_EDIT_OK: feature 477 T298 - or left open to rests all closed since (ticked or withdrawn)
            let rest = if completed {
                Some(Vec::new())
            } else {
                let own = (key.clone(), id.clone());
                super::completes::closed_rests(feature, &own, text, &is_open)
            };
            if let (Some(at), Some(rest)) = (at.get(commit), rest) {
                out.push(Owed {
                    key: key.clone(),
                    task: id.clone(),
                    commit: commit.clone(),
                    inside: inside.clone(),
                    at: *at,
                    rest: rest
                        .into_iter()
                        .map(|(k, t)| if k == *key { t } else { format!("{k}:{t}") })
                        .collect(),
                });
            }
        }
    }
    out
}

// GUARD_EDIT_OK: feature 477 T261 - a task its landed hand-in leaves open, its rest filed and open, waits on that rest
/// A task its last hand-in leaves open with its rest filed as another task still open (477 T261): the ranking passes it over as
/// waiting on that rest, as a `waits=` would.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Left {
    pub key: String,
    pub task: String,
    /// The hand-in's commit.
    pub commit: String,
    /// Each task its rest was filed as, open still: what it waits on.
    pub rest: Vec<String>,
}

impl Left {
    /// As a reader names it: `477 T250`.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{} {}", self.key, self.task)
    }

    /// Why it is passed over: `its hand-in de0f03fcbc says Leaves open: T250 -> T254, so it waits on T254`.
    #[must_use]
    pub fn why(&self) -> String {
        let short = self.commit.get(..10).unwrap_or(&self.commit);
        let rest = self.rest.join(", ");
        format!(
            "its hand-in {short} says {} {} -> {rest}, so it waits on {rest}",
            super::completes::LEAVES,
            self.task
        )
    }
}

/// THE LEFT-OPEN RULE, pure (477 T261; the 2026-12-09 case: de0f03fcbc's `Leaves open: T250 -> T254`, and T250 offered READY, a
/// brief that would build T254's work again): of `hand_ins` in the log's order, each open task (`open`, by key) whose LAST own
/// hand-in `at` places on a branch (ejected or on none, it holds nothing: its work is to build again) says by `messages` that it
/// leaves the task open, its rest filed as a task still open in its own feature, a bare id the hand-in's (477 T271;
/// [`super::completes::rests`]), named `461:T206` where it is another feature's. Its rest ticked, it
/// waits no more, as a `waits=` on it would not.
#[must_use]
pub fn left(
    hand_ins: &[HandIn],
    open: &BTreeMap<String, Vec<String>>,
    messages: &BTreeMap<String, String>,
    at: &BTreeMap<String, At>,
) -> Vec<Left> {
    // GUARD_EDIT_OK: feature 477 T271 (review f424 of lane-363) - each side matched as (feature, id), a rest in its own feature
    let mut last: BTreeMap<(String, String), &HandIn> = BTreeMap::new();
    for h in hand_ins {
        for p in h.owned() {
            last.insert(p, h);
        }
    }
    let is_open = |(k, t): &(String, String)| open.get(k).is_some_and(|ids| ids.contains(t));
    let mut out = Vec::new();
    for (key, ids) in open {
        for id in ids {
            let task = (key.clone(), id.clone());
            let Some(h) = last.get(&task) else {
                continue;
            };
            let commit = &h.commit;
            if !at.contains_key(commit) {
                continue;
            }
            let text = messages.get(commit).map_or("", String::as_str);
            let rest: Vec<String> = super::completes::rests(text, &h.feature)
                .into_iter()
                .filter(|(tasks, _)| tasks.contains(&task))
                .flat_map(|(_, filed)| filed)
                .filter(|f| *f != task && is_open(f))
                .map(|(k, t)| if k == *key { t } else { format!("{k}:{t}") })
                .collect();
            if !rest.is_empty() {
                out.push(Left {
                    key: key.clone(),
                    task: id.clone(),
                    commit: commit.clone(),
                    rest,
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
    let all = crate::lane_log::hand_ins_and_fix_ups(&pool); // GUARD_EDIT_OK: 477 T377 - the caller's hand-ins
    read_from(clone, all, &pool, &lane, open_of).0 // GUARD_EDIT_OK: feature 477 T261 - the owed half
}

// GUARD_EDIT_OK: feature 470 T135 - the ranking's own parsed logs, not a second parse of each
/// [`read`] over the pool's log `pool` and the lane's log `lane` as a ranking already parsed them ([`super::super::Reads`], 470
/// T135: this reader parsed both again, 0.2 of the ranking's 8.8 billion instructions on 2026-12-05).
// GUARD_EDIT_OK: 477 T377 - the hand-ins and fix-ups `all` the caller's, a ranking's from the pool's done lines folded by its growth
/// `all` is the pool's hand-ins and fix-ups ([`crate::lane_log::hand_ins_and_fix_ups`]), a ranking's read from its reading's fold
/// ([`crate::lane_wake::Reading::done_lines`], 477 T377: read here over the pool's lines, 28M of a 1.93G-instruction Stop).
pub(super) fn read_from(
    clone: &Path,
    all: Vec<crate::lane_log::HandIn>,
    pool: &[serde_json::Value],
    lane: &[serde_json::Value],
    open_of: &dyn Fn(&str) -> Vec<String>,
) -> (Vec<Owed>, Vec<Left>) {
    // GUARD_EDIT_OK: feature 477 T261 - and the tasks left open, their rest filed ([`left`]), read from the same messages
    // GUARD_EDIT_OK: feature 477 T161 - a fix-up's message read for its Built here: lines
    // GUARD_EDIT_OK: feature 477 T161 fix-up r353 (review f373) - each done line's features, its tasks' and ALSO='s
    let spans = spans(pool);
    let keys: BTreeSet<&str> = all
        .iter()
        .map(|h| h.feature.as_str())
        .chain(spans.values().flatten().map(String::as_str))
        .collect();
    let open: BTreeMap<String, Vec<String>> = keys
        .into_iter()
        .map(|k| (k.to_owned(), open_of(k)))
        .filter(|(_, ids)| !ids.is_empty())
        .collect();
    // only a feature with an open box can owe a tick, so only the hand-ins naming one are read
    let ours: Vec<HandIn> = all
        .into_iter()
        .filter(|h| {
            open.contains_key(&h.feature)
                || spans
                    .get(&h.commit)
                    .is_some_and(|s| s.iter().any(|k| open.contains_key(k)))
        })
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
    // GUARD_EDIT_OK: feature 470 T56 - a moot answers its repair's eject: the mooted hand-in on staging is owed its promotion
    let lane = unmooted(lane, pool);
    // GUARD_EDIT_OK: feature 477 T162 (review f374 of lane-300) - every id of a spanning fix-up's features, open or ticked
    let known = known(clone, &ours, &messages, &spans, &open);
    let at = placed(clone, &messages, &lane); // GUARD_EDIT_OK: feature 477 T261 - placed once for both rules
                                              // GUARD_EDIT_OK: feature 477 T298 - both rules read a rest's box in its own feature, so the owed rule too takes the wide map
    let open = wide(open, &ours, &messages, open_of);
    (
        owed(&ours, &open, &messages, &at, &spans, &known),
        left(&ours, &open, &messages, &at),
    )
}

// GUARD_EDIT_OK: feature 477 T271 (review f424 of lane-363) - a rest's own feature's open boxes read for the left-open rule
/// `open` with the open boxes (by `open_of`) of every other feature a task of `ours` or a `Leaves open:` line of its `messages`
/// names (`464:T82`, `-> 461:T206`), for [`left`], which looks each up in its own feature (477 T271). A feature none names is
/// never read, so the usual hand-in, its rest in its own feature, asks no more of `open_of`.
fn wide(
    mut open: BTreeMap<String, Vec<String>>,
    ours: &[HandIn],
    messages: &BTreeMap<String, String>,
    open_of: &dyn Fn(&str) -> Vec<String>,
) -> BTreeMap<String, Vec<String>> {
    for h in ours {
        let text = messages.get(&h.commit).map_or("", String::as_str);
        let named = super::completes::rests(text, &h.feature)
            .into_iter()
            .flat_map(|(tasks, filed)| tasks.into_iter().chain(filed))
            .chain(h.owned())
            .map(|(k, _)| k);
        for k in named {
            if let std::collections::btree_map::Entry::Vacant(slot) = open.entry(k) {
                let ids = open_of(slot.key());
                slot.insert(ids);
            }
        }
    }
    open
}

/// EVERY ID, OPEN OR TICKED, of the features a spanning fix-up's bare `Built here:` id is read among ([`bare_key`], 477 T162): each
/// task line's id in their tasks.md and tasks-done.md as [`MAIN`] and [`STAGING`] hold them (`crate::speckit::tasks::TextsAt`, both
/// read: an id on either makes the reading safer, never riskier - ambiguous owes nothing). Read only for a fix-up whose bare id
/// some one of its features has OPEN, the one case it can make a task owed: r229's 5405ca032a (bare `T115`, ticked in all its
/// three features) asks nothing, so a ranking pays no git call for it.
fn known(
    clone: &Path,
    ours: &[HandIn],
    messages: &BTreeMap<String, String>,
    spans: &BTreeMap<String, BTreeSet<String>>,
    open: &BTreeMap<String, Vec<String>>,
) -> BTreeMap<String, BTreeSet<String>> {
    let is_open = |k: &str, t: &str| open.get(k).is_some_and(|ids| ids.iter().any(|i| i == t));
    let mut asked: BTreeSet<&str> = BTreeSet::new();
    for h in ours {
        let Some(span) = spanned(h, spans) else {
            continue;
        };
        let text = messages.get(&h.commit).map_or("", String::as_str);
        let bare = built_here(text).into_iter().filter(|(f, _)| f.is_none());
        if bare
            .into_iter()
            .any(|(_, t)| span.iter().any(|k| is_open(k, &t)))
        {
            asked.extend(span.iter().map(String::as_str));
        }
    }
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    if asked.is_empty() {
        return out;
    }
    let keys: Vec<&str> = asked.into_iter().collect();
    for rev in [MAIN, STAGING] {
        let mut texts = crate::speckit::tasks::TextsAt::new(clone, rev);
        texts.prefetch(&keys);
        for k in &keys {
            let ids = texts
                .get(k)
                .lines()
                .filter_map(crate::speckit::tasks::line_id);
            out.entry((*k).to_owned())
                .or_default()
                .extend(ids.map(str::to_owned));
        }
    }
    out
}

/// EACH `done` LINE'S FEATURES by its commit (review f373 of lane-300): its own and each of its tasks' and its `also` list's
/// ([`crate::lane_log::own`]: `477 477:T121,481:T05` is 477 and 481) - which a fix-up's bare `Built here:` id is read among
/// ([`bare_key`]), and the features whose open boxes a `481:T22` it names may be.
fn spans(pool: &[serde_json::Value]) -> BTreeMap<String, BTreeSet<String>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for l in pool.iter().filter(|l| l["event"] == "done") {
        let (Some(commit), Some((feature, tasks))) = (
            l["commit"].as_str(),
            l["detail"].as_str().and_then(|d| d.split_once(' ')),
        ) else {
            continue;
        };
        let also = l["also"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(serde_json::Value::as_str);
        let named = tasks.split(',').chain(also);
        let features = named.map(|t| crate::lane_log::own(feature, t).0.to_owned());
        out.entry(commit.to_owned())
            .or_default()
            .extend(std::iter::once(feature.to_owned()).chain(features));
    }
    out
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

/// WHERE EACH HAND-IN STANDS (464 T80): the commits of `messages` (those the clone holds) on [`MAIN`], else [`DEVELOP`], else
/// [`STAGING`] (`develop` first since 477 T203: `staging` holds it, and a hand-in there is owed its tick), by ancestry, less those the lane's log `lane` ejected. Each branch is asked only of the commits the branches before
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
        (At::Develop, DEVELOP),
        (At::Staging, STAGING),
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
