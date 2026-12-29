// PROCESS: `POOL_TREES_KEPT_BUSY.designated_only`
// THE DESIGNATED WORK'S SET ([`karo_lane::pool_hold::designated`]): which open tasks are in it, and why each is. It is worked out at each
// ranking and never stored, since a wait changes and `make designate DROP=` takes a cause away. The ranking, `make designate`'s listing,
// the research places and the briefs all ask this one reading.
//
// WHAT IS IN: what was named, a feature with each of its open tasks; what the record marks as come of a repair, a new showstopper or a new bug of the status line;
// whatever an open member waits on ([`Walk::on`]); and each task the record says came of a member, open or done. An owed repair is work
// of the ranking's own and always offered. A task met twice is walked once, so a ring of waits ends.
//
// A TASK UNDER WAY AS ITS WORK IS TAKEN OFF ([`cut_off`]) stays in until it is done ([`FINISHING`]), so that its builder is started again
// where it stops short. What it waits on is in with it, and what comes of it is not.
//
// THE LAST ONES: what `LAST=` named is walked after all the rest, so what only that walk finds is last. It is handed out once no other
// member is left but those that are held and those that wait on a held one ([`super::queued::going`]).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use karo_lane::pool_hold::designated::Designated;
use karo_records::features::lookup::is_feature_id;
use karo_records::features::lookup::task_file;
use karo_records::features::task_view::waits_outside;
use karo_text::builder_pool::Tree;
use karo_text::names::{own, STANDALONE};
use karo_text::py_text::{is_standalone, is_task};

use super::ahead::Lines;
use super::awaits::{awaits, Awaits};
use super::on_main::{self, Left};
use super::{blocked, early, open_boxes, queued, run, Ground};
use crate::builder_queue::repairs::Aside;
use crate::builder_queue::{common_of, memo, Reads};

// Why a piece of work outside the set is passed over.
pub const OFF: &str =
    "not designated work, make designate (ADD= takes it in, CLEAR=1 ends the designation)";
// Why a last one is not handed out yet.
pub const LAST: &str =
    "designated with LAST=, handed out once no other designated task is open but a held one and what waits on it";
// What a brief of a task outside the set is marked with in the pool's log.
pub const OUTSIDE: &str = "outside";
// What a brief of an owed repair is marked with.
pub const REPAIR: &str = "an owed repair";

// Why a task is in that a builder was at when its work was taken off.
pub const FINISHING: &str = "under way as its work was taken off, it finishes";

// An open task in the set.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Member {
    // `530 T09`.
    pub name: String,
    pub why: String,
    pub last: bool,
}

// The set as one reading finds it.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Set {
    // The open tasks in it, by name.
    pub members: Vec<Member>,
    // Those whose work is not handed in.
    pub left: Vec<String>,
    // Whether the last ones wait yet: another member will still be done.
    pub waits: bool,
    // Every task in it, open or done.
    pub inside: BTreeSet<String>,
    // The features in it whole.
    pub whole: BTreeSet<String>,
    // Those in as [`FINISHING`] alone: what comes of one is not in.
    #[serde(default)]
    pub finishing: BTreeSet<String>,
}

impl Set {
    // The open member `name`, if it is one.
    #[must_use]
    pub fn member(&self, name: &str) -> Option<&Member> {
        self.members.iter().find(|m| m.name == name)
    }

    // Why the work of `names` is passed over; none where it is handed out.
    #[must_use]
    pub fn passed(&self, names: &[String]) -> Option<&'static str> {
        match names.iter().find_map(|n| self.member(n)) {
            None => Some(OFF),
            Some(m) if m.last && self.waits => Some(LAST),
            Some(_) => None,
        }
    }

    // Whether the task `name`, just filed as come of `parents`, is in: its box may be on no branch read yet.
    #[must_use]
    pub fn takes(&self, name: &str, parents: &[String]) -> bool {
        let key = name.split(' ').next().unwrap_or_default();
        self.whole.contains(key)
            || self.inside.contains(name)
            || parents
                .iter()
                .any(|p| self.inside.contains(p) && !self.finishing.contains(p))
    }

    // Whether the task `name` standing still is worth saying: it is in, open or done, and no last one that waits for the rest.
    #[must_use]
    pub fn told(&self, name: &str) -> bool {
        self.takes(name, &[]) && self.passed(&[name.to_owned()]) != Some(LAST)
    }

    // Whether no task that holds the tree `t` was ever in, open or done, so that nobody need be told the tree stands empty.
    #[must_use]
    pub fn untold(&self, t: &Tree) -> bool {
        !t.reserved()
            && !t
                .tasks
                .iter()
                .any(|x| self.takes(&whole(&t.feature, x), &[]))
    }

    // Whether every task that holds the tree `t` is outside.
    #[must_use]
    pub fn outside(&self, t: &Tree) -> bool {
        !t.tasks
            .iter()
            .any(|x| self.member(&whole(&t.feature, x)).is_some())
    }
}

// What the set is worked out from: the clone and its reads, the trees held, the tasks handed in with their boxes open, and those a
// hand-in left open to their rests.
pub struct From<'a> {
    pub clone: &'a Path,
    pub reads: &'a Reads,
    pub held: &'a [Tree],
    pub on_main: &'a BTreeSet<String>,
    pub uncarried: &'a BTreeSet<String>,
    pub left: &'a BTreeMap<String, Left>,
}

// The names `text` gives, spaces or commas between: a task (`530 T09`, `F530.T09`, `S2117`) as `<key> <task>`, a feature (`530`,
// `531-designated-work`) as its key.
//
// # Errors
// The word that names neither.
pub fn names(text: &str) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    let words = text.split([' ', ',', '\t', '\n']).filter(|w| !w.is_empty());
    for w in words {
        if is_standalone(w) {
            out.push(format!("{STANDALONE} {w}"));
        } else if let Some((key, id)) = task_file(w) {
            out.push(format!("{key} {id}"));
        } else if is_task(w) {
            // of the feature named just before it, or that of the task just before it (`530 T09 T10`)
            let key = match out.last().map(|k| k.split_once(' ')) {
                Some(None) => out.pop(),
                Some(Some((key, _))) if key != STANDALONE => Some(key.to_owned()),
                _ => None,
            };
            let key = key.ok_or_else(|| format!("{w} names no feature: give <feature> {w}"))?;
            out.push(format!("{key} {w}"));
        } else {
            let key = w.trim_start_matches('F').split('-').next();
            let key = key.filter(|k| !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()));
            let key = key.ok_or_else(|| format!("{w} is no task and no feature"))?;
            out.push(key.to_owned());
        }
    }
    out.dedup();
    Ok(out)
}

// The walk over what is in.
struct Walk<'a> {
    clone: &'a Path,
    reads: &'a Reads,
    left: &'a BTreeMap<String, Left>,
    d: &'a Designated,
    lines: Lines<'a>,
    fixes: Aside<'a>,
    early: BTreeMap<String, String>,
    // The features in whole.
    whole: BTreeSet<String>,
    // Each task in, open or done, with why and whether it is a last one.
    inside: BTreeMap<String, (String, bool)>,
    todo: Vec<String>,
    last: bool,
}

// The set of `d` over what `f` reads.
#[must_use]
pub fn set(f: &From, d: &Designated) -> Set {
    let From {
        clone, reads, left, ..
    } = *f;
    let load = |key: &str| run::feature_dir(clone, key).map(|dir| open_boxes(&dir, reads));
    #[expect(clippy::cast_precision_loss, reason = "epoch seconds")]
    let now = crate::builder_queue::readings::now() as f64;
    let early = early::standing(&reads.common, clone, now).into_iter();
    let mut w = Walk {
        clone,
        reads,
        left,
        d,
        lines: Lines::new(&load),
        fixes: Aside::new(&reads.common),
        early: early.map(|e| (e.name, e.why)).collect(),
        whole: BTreeSet::new(),
        inside: BTreeMap::new(),
        todo: Vec::new(),
        last: false,
    };
    w.named(&d.names);
    for (name, why) in &d.marks {
        w.put(name, why);
    }
    w.walked();
    for name in &d.finishing {
        w.put(name, FINISHING);
    }
    w.walked();
    w.last = true;
    w.named(&d.last);
    w.walked();
    let inside = std::mem::take(&mut w.inside);
    let mut out = Set {
        inside: inside.keys().cloned().collect(),
        whole: std::mem::take(&mut w.whole),
        finishing: inside
            .iter()
            .filter(|(_, (why, _))| why == FINISHING)
            .map(|(n, _)| n.clone())
            .collect(),
        ..Set::default()
    };
    for (name, (why, last)) in inside {
        if w.open(&name).is_some() {
            out.members.push(Member { name, why, last });
        }
    }
    let to_do = |m: &&Member| {
        !f.on_main.contains(&m.name) && !f.uncarried.contains(&m.name.replacen(' ', "-", 1))
    };
    let to_do: Vec<&Member> = out.members.iter().filter(to_do).collect();
    out.left = to_do.iter().map(|m| m.name.clone()).collect();
    if to_do.iter().any(|m| m.last) {
        let first = to_do.iter().filter(|m| !m.last).map(|m| m.name.clone());
        out.waits = !queued::going(f, &first.collect()).is_empty();
    }
    out
}

// [`set`] of the designated work standing over the clone `clone`, its files and logs read here; none where none stands.
#[must_use]
pub fn standing(clone: &Path) -> Option<Set> {
    let common = common_of(clone);
    let d = karo_lane::pool_hold::designated::read(&common)?;
    let _memo = memo::Scope::begin();
    Some(memo::kept("designated", clone, || set_over(clone, &d)))
}

// The tasks of the trees held under `clone` that the record `was` has in and `now` has not: a builder is at each, or its work stands in
// its tree.
#[must_use]
pub fn cut_off(clone: &Path, was: &Designated, now: &Designated) -> Vec<String> {
    let trees = karo_text::builder_pool::read(&common_of(clone));
    let at: BTreeSet<String> = trees
        .iter()
        .flat_map(|t| t.tasks.iter().map(|x| whole(&t.feature, x)))
        .collect();
    if at.is_empty() {
        return Vec::new();
    }
    let _memo = memo::Scope::begin();
    let (was, now) = (set_over(clone, was), set_over(clone, now));
    at.into_iter()
        .filter(|n| was.member(n).is_some() && now.member(n).is_none())
        .collect()
}

// [`set`] of the record `d` over the clone `clone`, its files and logs read here.
fn set_over(clone: &Path, d: &Designated) -> Set {
    let common = common_of(clone);
    let reads = Reads::of(clone, &common);
    // each hand-in's feature is asked below, for its open boxes alone: read in one git call, not one and more apiece
    let asked = reads.hand_in_keys().into_iter();
    reads.preload_open(
        &asked
            .filter_map(|k| run::feature_dir(clone, k))
            .collect::<Vec<_>>(),
    );
    let open_of = |k: &str| -> Vec<String> {
        let dir = run::feature_dir(clone, k);
        dir.map(|d| {
            open_boxes(&d, &reads)
                .into_iter()
                .map(|(id, _)| id)
                .collect()
        })
        .unwrap_or_default()
    };
    let (owed, left) =
        on_main::read_from(clone, reads.fix_ups(), reads.pool(), reads.lane(), &open_of);
    let held = karo_text::builder_pool::read(&common).into_iter();
    let from = From {
        clone,
        reads: &reads,
        held: &held.filter(|t| !t.free()).collect::<Vec<_>>(),
        on_main: &owed.iter().map(on_main::Owed::name).collect(),
        uncarried: &(&reads.refs - &super::half::kept(reads.hand_ins())),
        left: &left.into_iter().map(|l| (l.name(), l)).collect(),
    };
    set(&from, d)
}

// [`set`] over the ground `g`, read once a ranking; none where nothing is designated.
pub(super) fn of(g: &Ground) -> Option<Set> {
    let d = karo_lane::pool_hold::designated::read(&common_of(g.clone))?;
    // the set stands no longer than its week
    if let Some(at) = d.reset {
        super::kept::lapses_at(at);
    }
    Some(memo::kept("designated", g.clone, || {
        let from = From {
            clone: g.clone,
            reads: g.reads,
            held: g.held,
            on_main: &g.on_main,
            uncarried: &g.uncarried,
            left: &g.left,
        };
        set(&from, &d)
    }))
}

// Why the brief of `tasks` of the feature keyed `key` is of designated work, or [`OUTSIDE`]; none where nothing is designated. A lane
// repair's (`repair`) is always in.
#[must_use]
pub fn why(clone: &Path, key: &str, tasks: &[String], repair: bool) -> Option<String> {
    let all = standing(clone)?;
    if repair {
        return Some(REPAIR.to_owned());
    }
    let m = tasks.iter().find_map(|t| all.member(&whole(key, t)));
    Some(m.map_or_else(|| OUTSIDE.to_owned(), |m| m.why.clone()))
}

// The task `t` as a tree of the feature keyed `key` holds it (`T5`, another feature's `461:T82`), as `<key> <task>`.
fn whole(key: &str, t: &str) -> String {
    let (key, id) = own(key, t);
    format!("{key} {id}")
}

impl Walk<'_> {
    // The line of the task `name` where its box is open.
    fn open(&mut self, name: &str) -> Option<String> {
        let (key, id) = name.split_once(' ')?;
        self.lines.boxed(key, id).map(|(_, line)| line)
    }

    // `name` in, for `why`, unless it is already.
    fn put(&mut self, name: &str, why: &str) {
        let (key, id) = name.split_once(' ').unwrap_or((name, ""));
        // as its box writes it
        let name = match self.lines.boxed(key, id) {
            Some((id, _)) => format!("{key} {id}"),
            None => name.to_owned(),
        };
        if self.inside.contains_key(&name) {
            return;
        }
        self.lines.keys.insert(key.to_owned());
        self.todo.push(name.clone());
        self.inside.insert(name, (why.to_owned(), self.last));
    }

    // What the GM named: a task, or a feature whole.
    fn named(&mut self, names: &[String]) {
        for n in names {
            if n.contains(' ') {
                self.put(n, "designated");
            } else {
                self.feature(n, &format!("of feature {n}, designated"));
            }
        }
    }

    // Each open task of the feature keyed `key` in, and its done ones, for what came of them.
    fn feature(&mut self, key: &str, why: &str) {
        if !self.whole.insert(key.to_owned()) {
            return;
        }
        self.lines.keys.insert(key.to_owned());
        let mut ids: Vec<String> = self
            .lines
            .open(key)
            .iter()
            .map(|(id, _)| id.clone())
            .collect();
        if !self.d.parents.is_empty() {
            let dir = run::feature_dir(self.clone, key);
            let facts = dir.map(|d| crate::builder_queue::facts::facts_in(&d, self.reads));
            ids.extend(facts.into_iter().flat_map(|f| f.ticked));
        }
        for id in ids {
            self.put(&format!("{key} {id}"), why);
        }
    }

    // Everything the tasks in bring in with them. A feature that comes into play late may hold a line that lands before a task walked
    // already, so the walk is made again until no feature comes.
    fn walked(&mut self) {
        loop {
            let keys = self.lines.keys.len();
            while let Some(name) = self.todo.pop() {
                self.brings(&name);
            }
            if self.lines.keys.len() == keys {
                return;
            }
            self.todo = self.inside.keys().cloned().collect();
        }
    }

    // What the task `name` brings in: what it waits on, and what came of it.
    fn brings(&mut self, name: &str) {
        for (on, why) in self.on(name) {
            if on.contains(' ') {
                self.put(&on, &why);
            } else {
                self.feature(&on, &why);
            }
        }
        if self
            .inside
            .get(name)
            .is_some_and(|(why, _)| why == FINISHING)
        {
            return;
        }
        for (child, of) in &self.d.parents {
            if of.iter().any(|p| p == name) {
                self.put(child, &format!("come of {name}"));
            }
        }
    }

    // What the task `name` waits on, a task or a whole feature by its key, each with why it is in. A done one waits on nothing: what it
    // waited on is given where that is done too, for what came of it.
    fn on(&mut self, name: &str) -> Vec<(String, String)> {
        let Some((key, id)) = name.split_once(' ') else {
            return Vec::new();
        };
        let why = format!("{name} waits on it");
        let Some(line) = self.open(name) else {
            let line = run::said_of(self.clone, name).filter(|_| !self.d.parents.is_empty());
            let said = self.lines.said(key, &line.unwrap_or_default());
            let done = said.into_iter().map(|(k, t, _)| format!("{k} {t}"));
            return done
                .filter(|n| run::mark(self.clone, n) == run::Mark::Ticked)
                .map(|n| (n, why.clone()))
                .collect();
        };
        let ahead = self.lines.ahead(key, id).into_iter();
        let mut on: Vec<String> = ahead.map(|(k, t, _)| format!("{k} {t}")).collect();
        let whole = waits_outside(&line).into_iter();
        on.extend(
            whole
                .filter(|w| is_feature_id(w))
                .map(|w| w.trim_start_matches('F').to_owned()),
        );
        if let Some(Awaits::Landing(names)) = self.early.get(name).map(|why| awaits(key, why)) {
            on.extend(names);
        }
        on.extend(blocked::rests(self.left, name));
        for (trigger, made) in self.fixes.gates(key, &[id.to_owned()], None, true) {
            match made {
                Some((k, t)) => on.push(format!("{k} {t}")),
                None => on.extend(self.citing(key, &trigger)),
            }
        }
        on.into_iter().map(|n| (n, why.clone())).collect()
    }

    // The open tasks of the feature keyed `key` whose lines cite the tooling fix `trigger`: those that build it.
    fn citing(&mut self, key: &str, trigger: &str) -> Vec<String> {
        let cites = |line: &str| {
            let cited = karo_check_rounds::checks::arbiter::cited(line);
            cited.iter().any(|c| c == trigger)
        };
        let open = self.lines.open(key).iter();
        open.filter(|(_, line)| cites(line))
            .map(|(id, _)| format!("{key} {id}"))
            .collect()
    }
}
