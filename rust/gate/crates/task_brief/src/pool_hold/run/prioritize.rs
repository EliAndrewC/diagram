// `l7r-gate prioritize`: a priority the tools carry, so that nobody has to remember it, look up what the task waits on, or set the run
// list again by hand to keep it first.
//
// `make prioritize T=<task> F=<feature>` puts the task first with what it waits on pulled ahead of it ([`Reader::block`]), each of
// those with its own waits ahead of it in turn. A wait is read from:
//
// - its line's `(waits: ...)` clause, `after T<n>` and `once T<n> lands`, each naming a task of its own feature or, written `<feature>
//   T<n>`, of another;
// - its queue entry's `waits=` (ids of the same feature);
// - an open line that says it `lands before` it, in its own feature, or naming it `<feature> T<n>` in a feature the run list or
//   the priority holds (for a follow-up's own waits, in one the block holds too).
//
// Its open follow-ups (a line naming itself `<task>'s follow-up`, in its own feature or one the run list, the priority or the block
// holds) go beside it, behind. A wait that has no open box is said and not pulled, so none is left to memory.
//
// With a run list standing (`make pool-run`) the block goes to the list's head, the rest kept in order and every record of the run kept
// (depths, follow-ups joined, kinds). The block's names are recorded as prioritized (`l7r_lane::pool_hold::run::Run::priority`): under
// `FOLLOW=1` a follow-up filed later by a prioritized task's builder joins beside it and not at the end, and `make pool-run TASKS=`
// keeps the prioritized names it lists at its head, saying any it drops ([`kept_first`]).
//
// With none standing the block is written as the pool's priority (`l7r_lane::pool_hold::run::PRIORITY_FILE`), ahead of any earlier
// priority still open. The scheduling policy ranks it first after an owed repair and everything else behind in its own order, passing
// nothing over (`policy::run::prioritized`), and a run list set later takes the names it lists as its own prioritized head. `CLEAR=1`
// ends this priority.
//
// `NAMED="<the GM's words>"` marks a task the GM called a priority in words (`l7r_lane::pool_hold::named`), and moves nothing: the
// coordinator's watchdog says a marked task that stands still an hour, on the list or off it. `T=` and `F=` with `CLEAR=1` take the
// mark off, and the task off the priority's list; a run list keeps it, no longer prioritized.
//
// A task may be put first, or last, as it is filed ([`filed`], `make task-add PRIORITY=`), before any branch read here holds its box.
//
// Either way the priority is the go on its block ([`lift`]): each name `make pool-hold` holds is lifted, said.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_core::Reply;
use l7r_lane::pool_hold::{self, named, run::Run};
use l7r_lane::tiers;
use l7r_queue::builder_queue::policy::run::{feature, mark, Mark};
use l7r_records::features::lookup::task_file;
use l7r_records::features::task_view::waits_outside;
use l7r_records::features::tasks::id_key;
use l7r_text::names::{own, STANDALONE};
use l7r_text::py_text::is_task;

use crate::builder_tree::{feature_key, pool, refused, Pool};
use crate::reply;

fn re(pattern: &str) -> Regex {
    l7r_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// A line's wait clause, right after its id's bracketed tags.
static WAITS: LazyLock<Regex> = LazyLock::new(|| re(r"^(?:\[[^\]\n]*\] +)*(\(waits: ([^)\n]+)\))"));
// A task or a range of them inside a wait clause (`T07`, `T02-T21`, `470 T59`), its feature's number or none.
static NAMED: LazyLock<Regex> =
    LazyLock::new(|| re(r"\b(?:(\d{3,4}) )?T(\d+)([a-z]?)(?:-T(\d+))?\b"));
// A task the line comes after, a feature's number allowed before it.
static AFTER: LazyLock<Regex> = LazyLock::new(|| re(r"\bafter (?:(\d{3,4}) )?([ST]\d+[a-z]?)\b"));
// A task whose landing the line waits for (`once T05 lands`, `once 470 T59 lands`).
static ONCE: LazyLock<Regex> =
    LazyLock::new(|| re(r"\bonce (?:(\d{3,4}) )?([ST]\d+[a-z]?) lands?\b"));
// An open line saying it lands before another.
static BEFORE: LazyLock<Regex> =
    LazyLock::new(|| re(r"\blands before (?:(\d{3,4}) )?([ST]\d+[a-z]?)\b"));
// A line naming itself a task's follow-up (`(477 T416's follow-up)`), its feature's number or none.
static FOLLOW_UP: LazyLock<Regex> =
    LazyLock::new(|| re(r"\b(?:(\d+) )?([ST]\d+[a-z]?)'s follow-up"));

// `l7r-gate prioritize` from `cwd`, its words read from `PRIORITIZE_T`, `PRIORITIZE_F` and `PRIORITIZE_CLEAR` (the Makefile's `T=`,
// `F=` and `CLEAR=`), and `PRIORITIZE_NAMED` (its `NAMED=`).
#[must_use]
pub fn cli(cwd: &Path) -> Reply {
    let var = |k: &str| std::env::var(format!("PRIORITIZE_{k}")).unwrap_or_default();
    asked(
        cwd,
        (&var("T"), &var("F"), !var("CLEAR").is_empty()),
        &var("NAMED"),
        &l7r_gate_core::record::repo::utc_now(),
    )
}

// The mark ([`marked`]) where the GM's `words` are given, or a task beside `clear`; the priority ([`run`]) otherwise.
pub(super) fn asked(cwd: &Path, given: (&str, &str, bool), words: &str, utc: &str) -> Reply {
    if !words.trim().is_empty() || (given.2 && !given.0.trim().is_empty()) {
        return marked(cwd, given, words, utc);
    }
    run(cwd, given, utc)
}

// The mark of `task` of `feature` made with the GM's `words` at `utc`, or with `clear` taken off, its place on the priority's list with it (the module's doc).
fn marked(
    cwd: &Path,
    (task, feature_word, clear): (&str, &str, bool),
    words: &str,
    utc: &str,
) -> Reply {
    let (task, feature_word, words) = (task.trim(), feature_word.trim(), words.trim());
    let p = match pool(cwd) {
        Ok(p) => p,
        Err(no) => return refused(format!("prioritize: {no}\n")),
    };
    if task.is_empty() || feature_word.is_empty() {
        return refused("prioritize: usage: make prioritize T=<task> F=<feature> NAMED=\"<the GM's words>\" | T=<task> F=<feature> CLEAR=1\n".to_owned());
    }
    let name = format!("{} {task}", feature_key(feature_word));
    let unwritten = |e: String| reply(String::new(), format!("prioritize: not written - {e}\n"), 1);
    if clear {
        let left = |n: &str| (n != name).then(|| n.to_owned());
        let off = named::clear(&p.common, &name)
            .and_then(|mark| Ok((mark, pool_hold::run::turned(&p.common, &left, utc)?)));
        let what = match off {
            Ok((true, true)) => "is off the priority's list and no longer marked as named by the GM",
            Ok((true, false)) => "is no longer marked as named by the GM",
            Ok((false, true)) => "is off the priority's list",
            Ok((false, false)) => return refused(format!("prioritize: {name} is neither on the priority's list nor marked; nothing changed (CLEAR=1 with no T= ends the pool's priority)\n")),
            Err(e) => return unwritten(e),
        };
        return reply(format!("prioritize: {name} {what}\n"), String::new(), 0);
    }
    let unfiled = match mark(&p.clone, &name) {
        Mark::Ticked => {
            return refused(format!(
                "prioritize: {name} is ticked - nothing to mark; nothing set\n"
            ));
        }
        // marked all the same: a task just filed waits for its filing to reach staging, one of the waits the mark is for
        Mark::Absent => {
            " No open box of it is on the branch read yet: check the id if it was not just filed."
        }
        Mark::Open => "",
    };
    if let Err(e) = named::set(&p.common, &name, words, utc) {
        return unwritten(e);
    }
    let said = format!(
        "prioritize: {name} marked as named by the GM (\"{words}\"): the watchdog says it once it has stood still an hour.{unfiled} Its place is unchanged; make prioritize T={task} F={feature_word} puts it first\n"
    );
    reply(said, String::new(), 0)
}

// The verb over the clone of `cwd`: `task` of `feature` put first at `utc`, or with `clear` the priority with no run ended (the
// module's doc).
#[must_use]
pub fn run(cwd: &Path, (task, feature_word, clear): (&str, &str, bool), utc: &str) -> Reply {
    let (task, feature_word) = (task.trim(), feature_word.trim());
    let p = match pool(cwd) {
        Ok(p) => p,
        Err(no) => return refused(format!("prioritize: {no}\n")),
    };
    if clear {
        let was = pool_hold::run::standing_priority(&p.common);
        if let Err(e) = pool_hold::run::write_priority(&p.common, &[], utc) {
            return reply(String::new(), format!("prioritize: not written - {e}\n"), 1);
        }
        let said = if was.is_empty() {
            "prioritize: no priority stands with no run list - nothing to end (a run list's own ends with it)\n".to_owned()
        } else {
            format!("prioritize: the priority ended ({}) - the scheduling policy's order again; a run list's own priority ends with it\n", was.join(", "))
        };
        return reply(said, String::new(), 0);
    }
    if task.is_empty() || feature_word.is_empty() {
        return refused("prioritize: usage: make prioritize T=<task> F=<feature> - the task put first, what it waits on pulled ahead of it | CLEAR=1\n".to_owned());
    }
    let key = feature_key(feature_word);
    let name = format!("{key} {task}");
    let standing = pool_hold::run::read(&p.common);
    match mark(&p.clone, &name) {
        Mark::Ticked => {
            return refused(format!("prioritize: {name} is ticked - nothing to put first (a lane repair of it is offered by make builder-next); nothing set\n"));
        }
        Mark::Absent if standing.as_ref().is_none_or(|r| r.place(&name).is_none()) => {
            return refused(format!("prioritize: {name} - no open box in its feature's tasks and not on the run list (a wrong id or feature); nothing set\n"));
        }
        Mark::Open | Mark::Absent => {}
    }
    first(&p, &key, task, &|k| feature(&p.clone, k), utc)
}

// The task `task` of the feature keyed `key`, just filed from the tree at `cwd` with the box `line` (or folded into), given its place at
// `utc`: at the list's head as `make prioritize` gives it, or with `last` at its end, a name that stands on it already unmoved.
// Its box may stand in the filing tree alone, so `line` is read in its place where no box is.
#[must_use]
pub fn filed(cwd: &Path, (key, task, line): (&str, &str, &str), last: bool, utc: &str) -> Reply {
    let p = match pool(cwd) {
        Ok(p) => p,
        Err(no) => return refused(format!("prioritize: {no}\n")),
    };
    if last {
        return at_end(&p.common, format!("{key} {task}"), utc);
    }
    let load = |k: &str| {
        let read = feature(&p.clone, k);
        if k != key {
            return read;
        }
        let (mut open, queue) = read.unwrap_or_default();
        if !open.iter().any(|(id, _)| id_key(id) == id_key(task)) {
            open.push((task.to_owned(), line.to_owned()));
        }
        Some((open, queue))
    };
    first(&p, key, task, &load, utc)
}

// `name` put at the end of the list under `common`.
fn at_end(common: &Path, name: String, utc: &str) -> Reply {
    match pool_hold::run::last(common, &name, utc) {
        Ok(at) => {
            let mut out =
                format!("prioritize: {name} stands at place {at} of the priority's list\n");
            lift(common, &[name], &mut out);
            reply(out, String::new(), 0)
        }
        Err(e) => reply(String::new(), format!("prioritize: not written - {e}\n"), 1),
    }
}

// `task` of the feature keyed `key` put at the head of the list of `p`'s clone with its block, the features read through `load`.
fn first(p: &Pool, key: &str, task: &str, load: Load<'_>, utc: &str) -> Reply {
    let name = format!("{key} {task}");
    let standing = pool_hold::run::read(&p.common);
    // the features whose lines may name the task's follow-ups: its own, the run list's and the priority's
    let earlier = pool_hold::run::standing_priority(&p.common);
    let mut keys: BTreeSet<String> = standing
        .iter()
        .flat_map(|r| r.tasks.iter())
        .chain(&earlier)
        .filter_map(|n| n.split_once(' ').map(|(k, _)| k.to_owned()))
        .collect();
    keys.insert(key.to_owned());
    let mut reader = Reader::new(load);
    let mut out = String::new();
    let ids = reader.block(key, task, &keys, &mut out);
    let knob = |n: &str| tiers::whole(&p.common, n);
    let (depth, cap) = match (knob(tiers::RUN_FOLLOW_DEPTH), knob(tiers::RUN_FOLLOW_CAP)) {
        (Ok(d), Ok(c)) => (d, c),
        (Err(e), _) | (_, Err(e)) => return refused(format!("prioritize: {e}\n")),
    };
    let names: Vec<(String, Option<u64>)> = ids.iter().map(|n| (n.clone(), None)).collect();
    let all = ids.join(", ");
    let pulled = ids.len() - 1;
    if standing.is_none() {
        // with no run standing the block goes ahead of any earlier priority still open
        let list: Vec<String> = ids
            .iter()
            .cloned()
            .chain(
                earlier
                    .into_iter()
                    .filter(|n| !ids.contains(n) && mark(&p.clone, n) != Mark::Ticked),
            )
            .collect();
        if let Err(e) = pool_hold::run::write_priority(&p.common, &list, utc) {
            return reply(String::new(), format!("prioritize: not written - {e}\n"), 1);
        }
        let head = format!("prioritize: {name} put first in the scheduling policy's order, {pulled} pulled with it - {all}; no run list stands, so nothing is passed over: an owed repair first, then the priority ({}), then the policy's order (make builder-next names the pick); make prioritize CLEAR=1 ends it\n", list.join(", "));
        lift(&p.common, &ids, &mut out);
        return reply(format!("{head}{out}"), String::new(), 0);
    }
    let (given, kinds) = super::kinded(&p.clone, &names, (depth, cap));
    let given: Vec<(String, u64)> = given
        .into_iter()
        .map(|(n, d)| (n, d.unwrap_or(depth)))
        .collect();
    if let Err(e) = pool_hold::run::prioritize(&p.common, &given, &kinds) {
        return reply(String::new(), format!("prioritize: not written - {e}\n"), 1);
    }
    let head = format!(
        "prioritize: {name} put first on the run list, {pulled} pulled with it - {all}; the rest keep their order, its follow-ups filed under FOLLOW=1 join beside it and make pool-run TASKS= keeps it at the head (make pool-run lists it)\n"
    );
    lift(&p.common, &ids, &mut out);
    reply(format!("{head}{out}"), String::new(), 0)
}

// The priority is the go: each of `ids` that `make pool-hold`'s hold under `common` holds, whether held as it was filed under a run
// list or a pause or held by hand, is lifted, and said on `out` with the reason it was held for. A task put first but still held would
// be passed over as waiting for the GM's go, and sit first and unbuilt.
fn lift(common: &Path, ids: &[String], out: &mut String) {
    let held = pool_hold::read(common);
    for name in pool_hold::clear(common, ids) {
        let why = pool_hold::holding(&held, &name).map_or("", |h| h.reason.as_str());
        let _ = writeln!(
            out,
            "prioritize: {name} lifted from make pool-hold's hold ({why}) - prioritized, its go given"
        );
    }
}

// A feature's open boxes (id, the rest of the line) and its queue's entries (their tasks, the tasks their `waits=` names).
#[derive(Default)]
struct Feature {
    open: Vec<(String, String)>,
    queue: Vec<(Vec<String>, Vec<String>)>,
}

// A feature's open boxes and its queue's text, as [`Reader`]'s `load` gives them; `None` where no such feature is.
type Load<'a> = &'a dyn Fn(&str) -> Option<(Vec<(String, String)>, String)>;

// The waits and follow-ups of tasks read across features, each feature read once through `load` (its open boxes and queue text,
// none where no such feature is).
struct Reader<'a> {
    load: Load<'a>,
    read: BTreeMap<String, Feature>,
    // The id keys visited, `<feature> <id key>`.
    seen: BTreeSet<String>,
    ids: Vec<String>,
    // The features in play, whose lines are read for one that lands before a task or is its follow-up.
    keys: BTreeSet<String>,
}

impl<'a> Reader<'a> {
    fn new(load: Load<'a>) -> Self {
        Reader {
            load,
            read: BTreeMap::new(),
            seen: BTreeSet::new(),
            ids: Vec::new(),
            keys: BTreeSet::new(),
        }
    }

    // The feature `key` as read, read once.
    fn feature(&mut self, key: &str) -> &Feature {
        let load = self.load;
        self.read.entry(key.to_owned()).or_insert_with(|| {
            let Some((open, text)) = load(key) else {
                return Feature::default();
            };
            // a queue that does not parse names no wait
            let queue = l7r_queue::builder_queue::parse(&text)
                .unwrap_or_default()
                .into_iter()
                .map(|e| {
                    let waits = e
                        .waits
                        .into_iter()
                        .filter(|w| l7r_text::py_text::is_task(w))
                        .collect();
                    (e.tasks, waits)
                })
                .collect();
            Feature { open, queue }
        })
    }

    // The open box of `key` whose id is `id`'s, as its line writes the id, with the line's rest.
    fn boxed(&mut self, key: &str, id: &str) -> Option<(String, String)> {
        self.feature(key)
            .open
            .iter()
            .find(|(o, _)| id_key(o) == id_key(id))
            .cloned()
    }

    // THE BLOCK put first: what `key`'s `id` waits on, each with its own waits ahead of it ([`Self::visit`]), then itself, then its
    // open follow-ups in the features `keys` ([`Self::follow_ups`]) with their waits ahead of each; as `<feature> <id>` names. Each
    // name pulled, and each wait named with no open box, is said on `out`. Never loops: a name is visited once.
    fn block(
        &mut self,
        key: &str,
        id: &str,
        keys: &BTreeSet<String>,
        out: &mut String,
    ) -> Vec<String> {
        self.keys.clone_from(keys);
        self.visit(key, id, out);
        // and the features its waits were pulled from
        let mut keys = keys.clone();
        keys.extend(
            self.ids
                .iter()
                .filter_map(|n| n.split_once(' ').map(|(k, _)| k.to_owned())),
        );
        self.keys.clone_from(&keys);
        for (k, f) in self.follow_ups(key, id, &keys) {
            if !self.seen.contains(&format!("{k} {}", id_key(&f))) {
                let _ = writeln!(
                    out,
                    "prioritize: {k} {f} beside it - a follow-up of {key} {id}"
                );
            }
            self.visit(&k, &f, out);
        }
        std::mem::take(&mut self.ids)
    }

    // `key`'s `id` pushed after what it waits on, each visited once.
    fn visit(&mut self, key: &str, id: &str, out: &mut String) {
        if !self.seen.insert(format!("{key} {}", id_key(id))) {
            return;
        }
        for (k, w, why) in self.ahead(key, id) {
            if self.seen.contains(&format!("{k} {}", id_key(&w))) {
                continue;
            }
            match self.boxed(&k, &w) {
                Some((open, _)) => {
                    let _ = writeln!(
                        out,
                        "prioritize: {k} {open} ahead - {key} {id} waits on it ({why})"
                    );
                    self.visit(&k, &open, out);
                }
                None => {
                    let _ = writeln!(out, "prioritize: {k} {w} named as a wait of {key} {id} ({why}) - no open box (ticked, or no such task), not pulled");
                }
            }
        }
        self.ids.push(format!("{key} {id}"));
    }

    // What `key`'s `id` waits on directly, in the order read, each as its feature, id and why: its line's wait clause, `after`,
    // `once ... lands` (each a task of `key` or of the feature it names), its queue entry's `waits=`, and an open line that `lands before`
    // it - of `key` naming it bare or by number, of a feature in play by number. Not itself.
    fn ahead(&mut self, key: &str, id: &str) -> Vec<(String, String, String)> {
        let title = self.boxed(key, id).map(|(_, t)| t).unwrap_or_default();
        let mut out: Vec<(String, String, String)> = Vec::new();
        let of = |f: Option<fancy_regex::Match<'_>>| {
            f.map_or_else(|| key.to_owned(), |m| m.as_str().to_owned())
        };
        if let Ok(Some(c)) = WAITS.captures(&title) {
            let clause = c[1].to_owned();
            for n in NAMED.captures_iter(&c[2]).map_while(Result::ok) {
                let k = of(n.get(1));
                let num = |s: &str| s.parse::<u64>().unwrap_or_default();
                match n.get(4) {
                    None => out.push((k, format!("T{}{}", &n[2], &n[3]), clause.clone())),
                    Some(hi) => {
                        let range = num(&n[2])..=num(hi.as_str());
                        let open: Vec<String> = self
                            .feature(&k)
                            .open
                            .iter()
                            .map(|(o, _)| o.clone())
                            .collect();
                        for o in open {
                            let digits: String =
                                o.chars().skip(1).take_while(char::is_ascii_digit).collect();
                            if range.contains(&num(&digits)) {
                                out.push((k.clone(), o, clause.clone()));
                            }
                        }
                    }
                }
            }
        }
        for rx in [&*AFTER, &*ONCE] {
            for c in rx.captures_iter(&title).map_while(Result::ok) {
                let k = own(&of(c.get(1)), &c[2]).0.to_owned();
                out.push((k, c[2].to_owned(), c[0].to_owned()));
            }
        }
        // a task that is a file of its own names what it waits on outside its feature by its whole id (498 T24)
        for w in waits_outside(&title) {
            let (k, t) = task_file(w).unwrap_or((STANDALONE, w));
            if is_task(t) {
                out.push((k.to_owned(), t.to_owned(), format!("its waits-on {w}")));
            }
        }
        for (tasks, waits) in &self.feature(key).queue {
            if tasks.iter().any(|t| id_key(t) == id_key(id)) {
                for w in waits {
                    out.push((
                        key.to_owned(),
                        w.clone(),
                        format!("its queue entry's waits={w}"),
                    ));
                }
            }
        }
        // a line that lands before it: in its own feature naming it bare or by its number, in a feature in play by its number
        let mut keys = self.keys.clone();
        keys.insert(key.to_owned());
        for k in &keys {
            for (o, t) in &self.feature(k).open {
                let before = BEFORE
                    .captures_iter(t)
                    .map_while(Result::ok)
                    .find(|c| names(c, (k, key, id)));
                if let Some(c) = before {
                    let whose = if k == key {
                        "its line".to_owned()
                    } else {
                        format!("{k} {o}'s line")
                    };
                    out.push((k.clone(), o.clone(), format!("{whose}: {}", &c[0])));
                }
            }
        }
        out.retain(|(k, w, _)| !(k == key && id_key(w) == id_key(id)));
        out
    }

    // The open tasks of the features `keys` whose line names itself `key`'s `id`'s follow-up: in `key` with or without its number,
    // elsewhere only with it.
    fn follow_ups(
        &mut self,
        key: &str,
        id: &str,
        keys: &BTreeSet<String>,
    ) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for k in keys {
            for (o, t) in &self.feature(k).open {
                let names = FOLLOW_UP
                    .captures_iter(t)
                    .map_while(Result::ok)
                    .any(|c| names(&c, (k, key, id)));
                if names && !(k == key && id_key(o) == id_key(id)) {
                    out.push((k.clone(), o.clone()));
                }
            }
        }
        out
    }
}

// Whether `c`, the task a line of the feature `k` names with its feature's number or none, is `key`'s `id`: bare, it is `k`'s own, or a
// standalone one.
fn names(c: &fancy_regex::Captures<'_>, (k, key, id): (&str, &str, &str)) -> bool {
    let whose = c.get(1).map_or(own(k, &c[2]).0, |f| f.as_str());
    whose == key && id_key(&c[2]) == id_key(id)
}

// A list set again keeps the priority: of `names`, those prioritized (by the standing run `was`, or with none by the priority
// `standing` set with no run) are moved to the head in that order, the rest kept in theirs. It is said on `out` where any is, and each
// name the run held prioritized that `names` leaves out is said as dropped.
pub(super) fn kept_first(
    names: Vec<(String, Option<u64>)>,
    was: Option<&Run>,
    standing: &[String],
    out: &mut String,
) -> Vec<(String, Option<u64>)> {
    let first = was.map_or(standing, |w| w.priority.as_slice());
    if let Some(w) = was {
        let dropped: Vec<&str> = w
            .priority
            .iter()
            .filter(|p| !names.iter().any(|(n, _)| n == *p))
            .map(String::as_str)
            .collect();
        if !dropped.is_empty() {
            let _ = writeln!(out, "pool-run: {} prioritized and left off the new list - their priority ends with this re-set (make prioritize puts one first again)", dropped.join(", "));
        }
    }
    let (mut ahead, rest): (Vec<_>, Vec<_>) =
        names.into_iter().partition(|(n, _)| first.contains(n));
    if ahead.is_empty() {
        return rest;
    }
    ahead.sort_by_key(|(n, _)| first.iter().position(|p| p == n));
    let said: Vec<&str> = ahead.iter().map(|(n, _)| n.as_str()).collect();
    let _ = writeln!(
        out,
        "pool-run: {} kept at the head - prioritized (make prioritize)",
        said.join(", ")
    );
    ahead.into_iter().chain(rest).collect()
}
