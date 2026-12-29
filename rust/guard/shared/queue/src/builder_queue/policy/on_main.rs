// WORK ALREADY HANDED IN, ITS BOX STILL OPEN: passed over by the ranking and named as owed its tick or its promotion. The done
// refs ([`super::Ground::uncarried`]) quiet a task only until the carry deletes them; past that, without this reading, a task
// already built is handed to a builder again.
//
// A TASK'S HAND-IN, read from the pool's log ([`karo_lane::lane_log::hand_ins`]), is the LAST of:
// 1. a `done` line naming it (`"detail": "462 T594"`) - its own;
// 2. a `done` line of another task whose commit's message names it as BUILT INSIDE that hand-in ([`inside`]): a line opening
//    `Built here: T23`, the form the tools define and the tick reads. Only that form: prose names nothing built - neither a
//    mention (`T39/T40 placed after T38`) nor a `closes 464 T38`, which a message may only be quoting. A batch fix-up's `done`
//    line, no hand-in, is read for these lines alone ([`karo_lane::lane_log::hand_ins_and_fix_ups`]).
//
// It is OWED ITS TICK where that commit is an ancestor of [`MAIN`], the lane's log has not ejected it
// ([`karo_lane::lane_log::ejected`]: an eject by revert leaves it in main's ancestry, reverted), and the task's box is open. The
// LAST, not any: a task handed in again after a hand-in that reached main (a closing half after its build half, a repair after an
// ejection) waits on the newer one. The git calls are for the whole log, not one a task (a `git log --no-walk` for the messages,
// a `git rev-list` a branch), so the Stop guard's reading stays a few walks; where [`MAIN`] cannot be read nothing is owed (the
// safe side: the task is offered).
//
// ON DEVELOP OR STAGING: a task whose last hand-in is not on [`MAIN`] but on [`DEVELOP`] or [`STAGING`] (by ancestry, less the
// ejected, as for main) is passed over too ([`At`]). Each branch's walk is asked only of the hand-ins the branches before it
// lack, so a log all on main walks once. A box ticks inside the hand-in that carries its work, and neither the promotion to
// `develop` nor a landing ticks anything, so a box still open under its hand-in needs `make tick`: one [`DEVELOP`] holds is owed
// its TICK, as one on [`MAIN`] is; one on [`STAGING`] alone is owed its PROMOTION ([`Owed::promotion`]), as `waits=` reads a box
// on `develop`. `develop` is asked before `staging`, which holds it: asked after, every hand-in on `develop` would read as on
// `staging`, and its task as waiting on a promotion already made.
//
// ONLY WHAT THAT HAND-IN COMPLETES: a task whose last hand-in's message does not complete it - a measurement's task on a `Leaves
// open:` line, or on no `Completes:` line where the message has one ([`super::completes::ticked`]) - is owed nothing, since no
// tick completes it. It is offered again, unless its rest is filed as a task still open: then it waits on that rest ([`left`]).
//
// UNTIL ITS REST CLOSES: a task left open by `Leaves open: X -> Y` is owed as a completed one is once every rest `Y` is closed -
// ticked, or withdrawn (its box ticked) - so `make tick` makes it ([`super::completes::closed_rests`]); else a task whose rest
// was withdrawn would be offered for good. A rest left open in turn holds its task until the rest itself ticks, one step later.
// PROCESS: TASK_TICK_BRANCH.done_on_develop

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

// the branch refs stand in `builder_queue::branches`, so the facts and repairs name no policy module
pub use crate::builder_queue::branches::{DEVELOP, MAIN};
use karo_lane::lane_log::HandIn;
use karo_text::names::{key_for, STAGING, STANDALONE};
use karo_text::py_text::is_standalone;

// Where a task's last hand-in stands: on [`MAIN`] or [`DEVELOP`], owed its tick; or on [`STAGING`] only, owed its promotion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum At {
    Main,
    Staging,
    Develop,
}

impl At {
    // The branch as a reader names it.
    // NAMES MAIN: reads main beside staging or develop
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            At::Main => "origin/main",
            At::Staging => "staging",
            At::Develop => "develop",
        }
    }
}

// Where another hand-in built a task: that hand-in's name and the form read ([`Owed::inside`]).
type Inside = Option<(String, String)>;

// A task passed over, its box open: owed its tick (its hand-in on [`MAIN`] or [`DEVELOP`]) or its promotion (on [`STAGING`] only).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Owed {
    pub key: String,
    pub task: String,
    // The hand-in's commit.
    pub commit: String,
    // Where another hand-in built it: that hand-in's name (`464 T24`) and the form its message names it by (`Built here: T23`).
    pub inside: Inside,
    // Where the hand-in stands.
    pub at: At,
    // The rests its hand-in left it open to, every one closed (`461:T13` where another feature's), or none where its message
    // completes it.
    pub rest: Vec<String>,
}

impl Owed {
    // Handed in and owed its promotion to [`DEVELOP`] (on [`STAGING`] alone), not its tick, which it is owed once it stands on
    // [`DEVELOP`].
    #[must_use]
    pub fn promotion(&self) -> bool {
        self.at == At::Staging
    }

    // As a reader names it: `462 T594`.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{} {}", self.key, self.task)
    }

    // The form read, for a list: `its done line's c6f5301017 is on origin/main`, or `built inside 464 T24's hand-in 0e16c8857e
    // (Built here: T23), on origin/main`, or `... is on develop`; a hand-in owed its promotion ends `on staging, not yet on develop`.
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

// A task id at the head of `word` (`T32's`, `T38)`, `T23,`, a late note's `T07a`), and another feature's (`481:T22`, the form
// [`karo_text::names::own`] reads off a done line spanning features): its feature where it names one (digits, then a colon), and
// its alphanumeric head a task id ([`karo_text::py_text::is_task`]), then the word's end or a mark that is no letter or digit.
#[must_use]
pub fn task_at(word: &str) -> Option<(Option<String>, String)> {
    let (feature, rest) = match word.split_once(':') {
        Some((f, rest)) if karo_text::names::is_key(f) => (Some(f), rest),
        _ => (None, word),
    };
    let head = rest
        .find(|c: char| !c.is_alphanumeric())
        .map_or(rest, |n| &rest[..n]);
    karo_text::py_text::is_task(head).then(|| (feature.map(str::to_owned), head.to_owned()))
}

// A task as a `Built here:` line or `ALSO=` writes it: `T22`, or `481:T22` where it names its feature.
#[must_use]
pub fn written(feature: Option<&str>, task: &str) -> String {
    feature.map_or_else(|| task.to_owned(), |f| format!("{f}:{task}"))
}

// Each task a line opening `Built here:` names, in the message's order, with its feature where it names one ([`task_at`]).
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

// THE TASKS A HAND-IN'S MESSAGE NAMES AS BUILT INSIDE IT (the module's form 2), as `(key, task, form)`: each task a line opening
// `Built here:` names ([`built_here`]), its key the feature it names (`481:T22`), [`STANDALONE`] of a bare `S123`, which is no
// feature's (`karo_text::names::key_for`), or else the hand-in's own, `key`.
// PROCESS: TASK_TICK_BRANCH.tick_in_hand_in
#[must_use]
pub fn inside(key: &str, message: &str) -> Vec<(String, String, String)> {
    built_here(message)
        .into_iter()
        .map(|(f, t)| {
            let form = format!("Built here: {}", written(f.as_deref(), &t));
            let key = f.unwrap_or_else(|| key_for(key, &t).to_owned());
            (key, t, form)
        })
        .collect()
}

// The features of a FIX-UP's `done` line where it spans more than one (`spans`, its features by commit); none for any other line.
fn spanned<'a>(
    h: &HandIn,
    spans: &'a BTreeMap<String, BTreeSet<String>>,
) -> Option<&'a BTreeSet<String>> {
    spans
        .get(&h.commit)
        .filter(|s| h.repair_of.is_some() && h.tasks.is_empty() && s.len() > 1)
}

// The feature a bare id `task` of `h`'s `Built here:` lines is read under: the hand-in's own, but in a fix-up spanning features
// ([`spanned`]) the one of them that has that id at all - an open box (`open`) or any box, ticked too (`known`) - none where two
// or none do. A bare `S123` is the standalone tasks' whatever the hand-in's feature. Read under the leading feature alone, a bare
// `T05` built for a fix-up's second feature would leave that one's box unread and make the first's T05, unbuilt, owed a tick. AT
// ALL, NOT OPEN: read by open boxes alone the answer would move as boxes are ticked - a bare `T40` ambiguous while both features'
// T40s are open would become the first's once the second's was ticked, and the first's, unbuilt, would be owed its tick.
fn bare_key(
    h: &HandIn,
    task: &str,
    spans: &BTreeMap<String, BTreeSet<String>>,
    open: &BTreeMap<String, Vec<String>>,
    known: &BTreeMap<String, BTreeSet<String>>,
) -> Option<String> {
    if is_standalone(task) {
        return Some(STANDALONE.to_owned());
    }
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

// THE RULE, pure: of `hand_ins` in the log's order, each task's last ([`built_here`] reading `messages` by commit), owed where
// its box is among `open` (each key's open ids, in `tasks.md`'s order), `at` places its commit ([`At`]) and its message completes
// it ([`super::completes::ticked`]) or leaves it open only to rests `open` holds closed ([`super::completes::closed_rests`]) - in
// `open`'s order. A bare id of a fix-up spanning features (`spans`) is read by [`bare_key`], over `known`, each feature's every
// id, open or ticked.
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
    // a commit's message is read under its hand-in's feature, so a bare id is that feature's
    let mut feature_of: BTreeMap<&str, &str> = BTreeMap::new();
    for h in hand_ins {
        feature_of.insert(&h.commit, &h.feature);
        // each task by its own feature: `462 T621,464:T82` is 464 T82's hand-in, not `(462, 464:T82)`'s
        let owned = h.owned();
        for p in &owned {
            last.insert(p.clone(), (h.commit.clone(), None));
        }
        let text = messages.get(&h.commit).map_or("", String::as_str);
        // a fix-up owns no task (`lane_log::hand_ins_and_fix_ups`), so it is named by its repair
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
    // a rest's box is read open in its own feature, as [`left`] reads it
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
            // or left open to rests all closed since (ticked or withdrawn)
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

// A task its last hand-in leaves open with its rest filed as another task still open: the ranking passes it over as waiting on
// that rest, as a `waits=` would.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Left {
    pub key: String,
    pub task: String,
    // The hand-in's commit.
    pub commit: String,
    // Each task its rest was filed as, open still: what it waits on.
    pub rest: Vec<String>,
}

impl Left {
    // As a reader names it: `477 T250`.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{} {}", self.key, self.task)
    }

    // Why it is passed over: `its hand-in de0f03fcbc says Leaves open: T250 -> T254, so it waits on T254`.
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

// THE LEFT-OPEN RULE, pure: of `hand_ins` in the log's order, each open task (`open`, by key) whose LAST own hand-in `at` places
// on a branch (ejected or on none, it holds nothing: its work is to build again) says by `messages` that it leaves the task open
// and names the task its rest was filed as, still open ([`super::completes::rests`]). The rest is looked up in the feature its id
// names, or the hand-in's own where the id is bare, and is written `461:T206` where that is another feature. Offered instead, a
// brief for the task would build its rest's work again. Its rest ticked, it waits no more, as a `waits=` on it would not.
#[must_use]
pub fn left(
    hand_ins: &[HandIn],
    open: &BTreeMap<String, Vec<String>>,
    messages: &BTreeMap<String, String>,
    at: &BTreeMap<String, At>,
) -> Vec<Left> {
    // each side is matched as (feature, id), a rest in its own feature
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

// A git call's stdout in `clone`, `commits` after `args`; none where it fails.
fn git(clone: &Path, args: &[&str], commits: &[&String]) -> Option<String> {
    // its start is retried
    let o = karo_os::spawn::output(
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

// THE ONE READER: the tasks of the clone at `clone` (its git common directory `common`) owed their tick, the hand-ins read from the
// pool's log and each key's open boxes by `open_of` (in `tasks.md`'s order, none for a key with no directory).
pub fn read(clone: &Path, common: &Path, open_of: &dyn Fn(&str) -> Vec<String>) -> Vec<Owed> {
    let pool = karo_lane::lane_log::tail::rows(&common.join(karo_text::names::POOL_LOG));
    let lane = karo_lane::lane_log::tail::rows(
        &common
            .join(karo_text::names::LANE_DIR)
            .join(karo_text::names::LANE_LOG),
    );
    let all = karo_lane::lane_log::hand_ins_and_fix_ups(&pool);
    read_from(clone, all, &pool, &lane, open_of).0
}

// [`read`] over the pool's log `pool` and the lane's log `lane` as a ranking already parsed them ([`super::super::Reads`]), so
// neither is parsed twice. `all` is the pool's hand-ins and fix-ups ([`karo_lane::lane_log::hand_ins_and_fix_ups`]), which a
// ranking takes from its reading's fold of the done lines ([`karo_lane::lane_wake::Reading::done_lines`]) for the same reason.
pub(super) fn read_from(
    clone: &Path,
    all: Vec<karo_lane::lane_log::HandIn>,
    pool: &[serde_json::Value],
    lane: &[serde_json::Value],
    open_of: &dyn Fn(&str) -> Vec<String>,
) -> (Vec<Owed>, Vec<Left>) {
    // the features each done line spans, its tasks' and `ALSO=`'s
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
    // an EJECTED hand-in is on no branch, though an eject by revert leaves the commit in the ancestry; a moot answers its
    // repair's eject, so the mooted hand-in on staging is owed its promotion
    let lane = unmooted(lane, pool);
    // every id of a spanning fix-up's features, open or ticked
    let known = known(clone, &ours, &messages, &spans, &open);
    // both rules read a rest's box in its own feature, so both take the wide map
    let open = wide(open, &ours, &messages, open_of);
    let at = placed(clone, asked(&ours, &open, &messages), &lane);
    (
        owed(&ours, &open, &messages, &at, &spans, &known),
        left(&ours, &open, &messages, &at),
    )
}

// `open` with the open boxes (by `open_of`) of every other feature a task of `ours` or a `Leaves open:` line of its `messages`
// names (`464:T82`, `-> 461:T206`), for [`owed`] and [`left`], which look each up in its own feature. A feature none names is
// never read, so the usual hand-in, its rest in its own feature, asks no more of `open_of`.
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

// EVERY ID, OPEN OR TICKED, of the features a spanning fix-up's bare `Built here:` id is read among ([`bare_key`]): each task
// line's id in their tasks.md and tasks-done.md as [`MAIN`] and [`STAGING`] hold them (`karo_records::features::tasks::TextsAt`,
// both read: an id on either makes the reading safer, never riskier - ambiguous owes nothing). Read only for a fix-up whose bare
// id some one of its features has OPEN, the one case it can make a task owed, so a ranking pays no git call for a fix-up whose
// ids are all ticked.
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
        let mut texts = karo_records::features::tasks::TextsAt::new(clone, rev);
        texts.prefetch(&keys);
        for k in &keys {
            let ids = texts
                .get(k)
                .lines()
                .filter_map(karo_records::features::tasks::line_id);
            out.entry((*k).to_owned())
                .or_default()
                .extend(ids.map(str::to_owned));
        }
    }
    out
}

// EACH `done` LINE'S FEATURES by its commit: its own and each of its tasks' and its `also` list's ([`karo_text::names::own`]: `477
// 477:T121,481:T05` is 477 and 481) - which a fix-up's bare `Built here:` id is read among ([`bare_key`]), and the features whose
// open boxes a `481:T22` it names may be.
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
        let features = named.map(|t| karo_text::names::own(feature, t).0.to_owned());
        out.entry(commit.to_owned())
            .or_default()
            .extend(std::iter::once(feature.to_owned()).chain(features));
    }
    out
}

// THE LANE'S LOG LESS EACH `eject` LINE WHOSE REPAIR THE POOL'S LOG `pool` ANSWERS MOOT: where an eject could not make its
// revert, the change still stands on staging, and `make repair-moot` answers the repair (it needs the change's added lines
// standing on the branch, the lane crate's `moot.rs`). Read as ejected still, the hand-in would be placed on no branch and `make
// builder-next` would offer the built task again.
//
// AND THAT CHANGE OUT OF ITS BATCH'S `landed` LINE'S `ejected` LIST: the list is the landing's record of the same eject, so the
// moot answers it too - for that batch and change alone: a change ejected beside it, or ejected again in a later batch, stays
// ejected.
//
// ITS `eject` AND `landed` LINES ALONE: all an ejection's reading ([`karo_lane::lane_log::ejected`]) asks of it.
fn unmooted(lane: &[serde_json::Value], pool: &[serde_json::Value]) -> Vec<serde_json::Value> {
    // the repairs some `moot` line answers, gathered in one pass of the pool's log
    let moots = karo_lane::lane_log::moots(pool);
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
    // only the `eject` and `landed` lines, the ones [`karo_lane::lane_log::ejected`] reads: about 1 in 10 of a log of thousands of
    // lines, so the rest is not copied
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
                            .any(|(b, m)| *b == batch && karo_lane::lane_log::names(m, c))
                    })
                });
            }
            l
        })
        .collect()
}

// THE HAND-INS WHOSE PLACE IS ASKED: the commits of `ours` that `messages` holds (those the clone has) and that own or name as built inside
// them a task with an open box, whatever feature a bare id is read under. [`owed`] and [`left`] look no other up, and the finished tasks'
// hand-ins, nearly all of them, made each branch's walk long (S2720).
fn asked<'a>(
    ours: &[HandIn],
    open: &BTreeMap<String, Vec<String>>,
    messages: &'a BTreeMap<String, String>,
) -> Vec<&'a String> {
    let ids: BTreeSet<&str> = open.values().flatten().map(String::as_str).collect();
    let wanted = ours.iter().filter_map(|h| {
        let (commit, text) = messages.get_key_value(&h.commit)?;
        let own = h.owned().into_iter().map(|(_, t)| t);
        let mut tasks = own.chain(built_here(text).into_iter().map(|(_, t)| t));
        tasks.any(|t| ids.contains(t.as_str())).then_some(commit)
    });
    wanted.collect::<BTreeSet<_>>().into_iter().collect()
}

// WHERE EACH HAND-IN STANDS: the commits `left` ([`asked`]) on [`MAIN`], else [`DEVELOP`], else [`STAGING`]
// (`develop` first, since `staging` holds it and a hand-in on `develop` is owed its tick), by ancestry, less those the lane's log
// `lane` ejected. Each branch is asked only of the commits the branches before it lack. Where [`MAIN`] cannot be read nothing is
// placed (the safe side: the task is offered); a missing `staging` or `develop` places nothing on it.
fn placed(
    clone: &Path,
    mut left: Vec<&String>,
    lane: &[serde_json::Value],
) -> BTreeMap<String, At> {
    let mut at = BTreeMap::new();
    // the lane's log indexed once, not once a branch
    let index = karo_lane::lane_log::Mentions::new(lane);
    for (place, rev) in [
        (At::Main, MAIN),
        (At::Develop, DEVELOP),
        (At::Staging, STAGING),
    ] {
        if left.is_empty() {
            break;
        }
        // what `rev` lacks of them (`^rev` then the commits); `--ignore-missing` would read a missing `rev` as lacking all, so its
        // commit is asked first, once a ranking (`karo_os::ref_tips`)
        let lacks = karo_os::ref_tips::id(clone, rev).and_then(|tip| {
            git(
                clone,
                &["rev-list", "--ignore-missing", "--not", &tip, "--not"],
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
        // [`karo_lane::lane_log::less_ejected`]'s reading
        for c in held.into_iter().filter(|c| !index.ejected(c, lane)) {
            at.insert(c, place);
        }
    }
    at
}
