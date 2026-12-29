// PROCESS: `POOL_TREES_KEPT_BUSY.too_early_held_off`
// A TASK WHOSE BUILDER STOPPED BEFORE BUILDING, TOO EARLY: the lane's runner logs an [`EARLY`] move where a run-list builder's
// report says `stopped before building` for any reason but `already built` (the lane crate's `dispatch::run::early`), and the
// ranking passes that task over, said with the report's reason and what lifts it ([`held_back`]), until the reason can have
// changed: the time its STATE names (`not before <utc>`) has passed, the task it names (`until <feature> T<n> lands`) is ticked on
// `develop`, the lane repair it names (`until r<n> lands`) is no longer open and its commit on `develop` ([`Landings`]), or, where it names none of these, [`EARLY_S`] since the move.
// The hold ends before that once the task itself reads differently than it did at the move ([`READS`]: its line, and its own file's
// text, the notes folded into it aside), since whoever changed it may have mended the reason, once a later builder of it is briefed, by hand or by the runner
// ([`briefed_since`]), whose own end says what holds it then, and once `make pool-hold CLEAR=1` lifts it ([`clear`]).
// So is one whose builder built it and waits on others ([`BUILT`]), whose report names what it waits for; its tree still holds it, so once
// its hold ends it is a stopped builder's task ([`waited`], `crate::handout::idle::stopped`).
// The last move of a task stands. A lane repair is never held so. Without this the runner briefs the same task again within
// minutes, and each builder stops for the same reason.

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::path::Path;

use karo_records::features::tasks::{all_ticked, TextsAt};
use serde_json::{json, Value};

use super::passed::Passed;
use super::run::{mark, said_of, Mark};
use crate::builder_queue::branches::DEVELOP;

// The `move` the lane's runner logs for a run-list builder that stopped before building (the module's doc).
pub const EARLY: &str = "run-early";

// How long a task whose builder stopped before building, naming no time and no task, is held off. A GUESS, a knob: four hours is
// long beside the few minutes between two briefs of such a task, and short beside the day such a task may have to wait.
// PROCESS: `POOL_TREES_KEPT_BUSY.too_early_held_off`
pub const EARLY_S: f64 = 4.0 * 3600.0;

// The field of an [`EARLY`] move that keeps how the task read then ([`reads`]).
pub const READS: &str = "reads";

// The field of an [`EARLY`] move whose builder built the task and stopped to wait for others.
pub const BUILT: &str = "built";

// What stands between the names of an [`EARLY`] move's `after`, where it waits for several.
pub const AND: &str = ", ";

// How the task `name` reads now, as [`READS`] keeps it: a hash of its line and its own file's text, its folded notes aside. None where it is not read, by a
// failed read too. It is read through the coordinator's tree of `clone`'s repository, whichever checkout asks: another's switch record may
// send the read elsewhere than the move's, and the task would seem changed.
#[must_use]
pub fn reads(clone: &Path, name: &str) -> Option<String> {
    let home = karo_lane_facts::knobs::clone_of(&super::super::common_of(clone));
    said_of(&home, name).map(|t| format!("{:016x}", karo_base::kept_file::fnv(t.as_bytes())))
}

// A task held off ([`standing`]): its name, and why, said as the ranking passes it over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Early {
    // `499 T63`.
    pub name: String,
    // The reason and what lifts it.
    pub why: String,
    // Whether it names what it waits for, a time or a landing, and is not held for the bound alone.
    pub named: bool,
}

// The [`EARLY`] moves among the lane log's `lines`, the last of each task.
fn moves(lines: &[Value]) -> Vec<&Value> {
    let mut last: Vec<&Value> = Vec::new();
    for l in lines
        .iter()
        .filter(|l| l["event"] == "move" && l["move"] == EARLY)
    {
        last.retain(|o| o["task"] != l["task"]);
        last.push(l);
    }
    last
}

// WHAT A HOLD NAMES HAS LANDED once `develop` holds it, where a builder's tree starts and the shared tools are built from. A hand-in
// ticks its task's box, and answers its repair, on `staging` already, so a box or an open repair alone would end the hold before the work
// can be used (S1956, briefed for tools that lacked S1924). Each thing is read once and only where a hold asks it.
struct Landings<'a> {
    clone: &'a Path,
    open: OnceCell<Vec<String>>,
    pool: OnceCell<Vec<Value>>,
    develop: RefCell<TextsAt>,
}

impl<'a> Landings<'a> {
    fn new(clone: &'a Path) -> Self {
        Self {
            clone,
            open: OnceCell::new(),
            pool: OnceCell::new(),
            develop: RefCell::new(TextsAt::new(clone, DEVELOP)),
        }
    }

    // Whether the task or lane repair `name` has landed.
    fn holds(&self, name: &str) -> bool {
        if is_repair(name) {
            return self.repair(name);
        }
        // an open box here is open on `develop` too, and asks no git
        mark(self.clone, name) == Mark::Ticked
            && name.split_once(' ').is_some_and(|(key, id)| {
                all_ticked(&mut self.develop.borrow_mut(), &[id.to_owned()], key)
            })
    }

    // Whether the lane repair `id` is closed, and `develop` holds the last commit handed in for it; one closed with none, as moot, has
    // nothing to land.
    fn repair(&self, id: &str) -> bool {
        let common = super::super::common_of(self.clone);
        let open = self.open.get_or_init(|| {
            let open = super::super::repairs::open(&common).into_iter();
            open.map(|r| r.id).collect()
        });
        if open.iter().any(|o| o == id) {
            return false;
        }
        let read = || karo_lane::lane_log::kept::pool_lines(&common, &["\"repair_of\""]);
        let answers = karo_lane::lane_log::answers(self.pool.get_or_init(read));
        let last = answers.get(id).and_then(|commits| commits.last());
        last.is_none_or(|c| {
            let asked = ["merge-base", "--is-ancestor", c, DEVELOP];
            crate::builder_queue::facts::git_ok(self.clone, &asked).is_some()
        })
    }
}

// The tasks held off at `now` (epoch seconds) by the lane log's `lines`, `clone` reading what a hold names ([`Landings`]); each with the
// time it lapses by the clock, where a time bounds it.
fn standing_in(lines: &[Value], clone: &Path, now: f64) -> Vec<(Early, Option<f64>)> {
    let landings = Landings::new(clone);
    let landed = |t: &str| landings.holds(t);
    // the pool's briefs, read once and only where the log holds a move
    let briefs = OnceCell::new();
    let briefed = |m: &Value, name: &str| {
        let common = super::super::common_of(clone);
        let read = || {
            last_briefs(&karo_lane::lane_log::kept::pool_lines(
                &common,
                &["\"brief\""],
            ))
        };
        briefed_since(m, briefs.get_or_init(read), name)
    };
    moves(lines)
        .into_iter()
        // asked first: a move of long ago is over so, and `develop` is not asked for what it named
        .filter(|m| !briefed(m, m["task"].as_str().unwrap_or_default()))
        .filter_map(|m| held(m, now, &landed).filter(|(e, _)| !changed(m, clone, &e.name)))
        .collect()
}

// When each task was last briefed (epoch seconds), by its name, in the pool log's lines `briefs`. A lane repair's brief names the tasks it
// repairs, and is none of theirs. Gathered in one pass: asked move by move, each looked through every brief again (S2720).
fn last_briefs(briefs: &[Value]) -> HashMap<String, f64> {
    let mut last = HashMap::new();
    for l in briefs
        .iter()
        .filter(|l| l["event"] == "brief" && l["repair"].is_null())
    {
        let holder = l["detail"].as_str().and_then(|d| d.split_once(' '));
        if let (Some((key, ids)), Some(at)) = (holder, at(l)) {
            last.extend(ids.split(',').map(|id| (format!("{key} {id}"), at)));
        }
    }
    last
}

// Whether the task `name` was last briefed after move `m`: its hold was an earlier builder's.
fn briefed_since(m: &Value, last: &HashMap<String, f64>, name: &str) -> bool {
    let brief = last.get(name).copied();
    brief.zip(at(m)).is_some_and(|(brief, hold)| brief > hold)
}

// The time of the log line `l`, in epoch seconds.
fn at(l: &Value) -> Option<f64> {
    l["utc"].as_str().and_then(karo_os::iso::parse)
}

// Whether the task `name` reads differently under `clone` than move `m` kept; not where the move kept nothing or the task cannot be
// read now, so that a failed read lifts no hold.
fn changed(m: &Value, clone: &Path, name: &str) -> bool {
    m[READS]
        .as_str()
        .is_some_and(|was| reads(clone, name).is_some_and(|is| is != was))
}

// Whether `name` is a lane repair's id, `r673`.
fn is_repair(name: &str) -> bool {
    name.strip_prefix('r')
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

// The tasks held off at `now` under the git common directory `common`, its lane's log read afresh (the module's doc).
#[must_use]
pub fn standing(common: &Path, clone: &Path, now: f64) -> Vec<Early> {
    let lane = karo_text::names::lane_dir(common).join(karo_text::names::LANE_LOG);
    let token = format!("\"{EARLY}\"");
    let lines = karo_lane::lane_log::kept::lines_kept(&lane, common, &[token.as_str()]);
    standing_in(&lines, clone, now)
        .into_iter()
        .map(|(e, _)| e)
        .collect()
}

// Whether the task `name` was held off at or after `since` (epoch seconds) and is no longer, its last move's hold ended.
#[must_use]
pub fn waited(common: &Path, name: &str, since: f64) -> bool {
    let lane = karo_text::names::lane_dir(common).join(karo_text::names::LANE_LOG);
    let token = format!("\"{EARLY}\"");
    let mut lines =
        karo_lane::lane_log::kept::lines_kept(&lane, common, &[token.as_str()]).to_vec();
    lines.retain(|l| l["task"] == name);
    let clone = karo_lane_facts::knobs::clone_of(common);
    moves(&lines)
        .first()
        .and_then(|m| at(m))
        .is_some_and(|t| t >= since)
        && standing_in(&lines, &clone, karo_os::iso::now()).is_empty()
}

// The holds of `names` lifted at `utc`, every one standing where `names` is empty; the names lifted. Each lift is an [`EARLY`] move of
// its own whose time has come, which stands as the task's last. A lift that cannot be written is not named.
#[must_use]
pub fn clear(common: &Path, clone: &Path, names: &[String], utc: &str) -> Vec<String> {
    let lift = |name: &String| {
        let mv = json!({"move": EARLY, "task": name, "why": "lifted by make pool-hold CLEAR=1", "until": utc});
        karo_lane::lane_log::write::append(common, utc, "move", &mv).is_ok()
    };
    standing(common, clone, karo_os::iso::now())
        .into_iter()
        .map(|e| e.name)
        .filter(|n| names.is_empty() || names.contains(n))
        .filter(lift)
        .collect()
}

// The hold move `m` makes at `now`, `landed` saying whether a task or a lane repair it names has landed; with the time it lapses by the clock (none where only a task or a repair bounds it); none once lifted.
fn held(m: &Value, now: f64, landed: &dyn Fn(&str) -> bool) -> Option<(Early, Option<f64>)> {
    let text = |k: &str| m[k].as_str().filter(|s| !s.is_empty());
    let name = text("task")?;
    let until = text("until");
    let after = text("after");
    let mut lifts = Vec::new();
    let mut stands = false;
    let mut lapses = None;
    if let Some(u) = until {
        lapses = karo_os::iso::parse(u);
        stands |= lapses.is_some_and(|t| now < t);
        lifts.push(format!("not before {u}"));
    }
    if let Some(a) = after {
        stands |= !a.split(AND).all(landed);
        let s = if a.contains(AND) { "" } else { "s" };
        lifts.push(format!("until {a} land{s}"));
    }
    let named = !lifts.is_empty();
    if !named {
        let end = karo_os::iso::parse(text("utc")?)? + EARLY_S;
        stands = now < end;
        lapses = Some(end);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a time past the epoch, in whole seconds"
        )]
        lifts.push(format!(
            "not before {} (no time or task named; 499 T73's GUESS bound)",
            karo_os::iso::utc(end as u64)
        ));
    }
    let stopped = if m[BUILT] == true {
        "with it built"
    } else {
        "before building"
    };
    let early = Early {
        name: name.to_owned(),
        why: format!(
            "its run-list builder stopped {stopped} ({}): held off {}",
            text("why").unwrap_or("no reason given"),
            lifts.join(" and ")
        ),
        named,
    };
    stands.then_some((early, lapses))
}

// Each piece of `out` but a lane repair with a task held off, read from the ranking's one reading of the lane's log, dropped and
// said in `passed`; the earliest time a hold lapses by the clock is told to the kept ranking (`super::kept::lapses_at`).
pub(super) fn held_back(out: &mut Vec<super::Work>, g: &super::Ground, passed: &mut Vec<Passed>) {
    let early = standing_in(g.reads.lane(), g.clone, karo_os::iso::now());
    for (_, t) in &early {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a time past the epoch, in whole seconds"
        )]
        t.inspect(|t| super::kept::lapses_at(t.ceil() as u64));
    }
    out.retain(|w| {
        if matches!(w.source, super::Source::Repair(_)) {
            return true;
        }
        let found = w.tasks.iter().find_map(|t| {
            let name = format!("{} {t}", w.key);
            early.iter().find(|(e, _)| e.name == name)
        });
        let Some((e, _)) = found else {
            return true;
        };
        passed.push(Passed {
            name: w.name(),
            why: e.why.clone(),
        });
        false
    });
}

#[cfg(test)]
mod tests;
