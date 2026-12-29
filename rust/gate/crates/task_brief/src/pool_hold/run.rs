// `karo-gate pool-run`: the pool's run list. `make pool-run TASKS="<F> T<n>[:<depth>] ..." [FOLLOW=1] [REASON=]` sets an allow-list over
// the guard's `karo_lane::pool_hold::run`: the scheduling policy offers only those tasks, in the order given, until every one is ticked
// or handed in, then nothing until a new list, `make pool-run CLEAR=1` or `make pool-resume`. A bare `make pool-run` lists it.
//
// Setting a list is the GM's go on what it names, so a pause that stands is lifted (and put back by `CLEAR=1`) and each listed task's
// `make pool-hold` hold with it. A new list is mostly the standing one edited, so its names are not all refused for want of an open box
// ([`sorted`]): one the standing run lists or a builder's tree holds is kept, and a ticked one is dropped, its open lane repair listed
// in its place. A task the lane's runner was refused under the standing list is carried onto the new one's end (`carried.rs`).
//
// `FOLLOW=1` lets a listed task's follow-ups join the list, to the depth and cap of its kind tag. A task with no kind takes the knobs
// `run-follow-depth` and `run-follow-cap` of `make tiers`, and a task's own `:<n>` goes over the depth.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::{change_kind, Reply};
use karo_lane::pool_hold::{self, run::Run};
use karo_lane::tiers;
use karo_records::features::tasks::id_key;

use crate::builder_tree::{pool, refused};
use crate::reply;

// The reason a run is recorded with where `REASON=` gives none: the list is the GM's own choice.
const REASON: &str = "the GM's run list";

// `karo-gate pool-run` from `cwd`, its words read from `POOL_RUN_TASKS`, `POOL_RUN_REASON`, `POOL_RUN_CLEAR` and `POOL_RUN_FOLLOW`
// (the Makefile's `TASKS=`, `REASON=`, `CLEAR=` and `FOLLOW=`).
#[must_use]
pub fn cli(cwd: &Path) -> Reply {
    let var = |k: &str| std::env::var(format!("POOL_RUN_{k}")).unwrap_or_default();
    run(
        cwd,
        &Words {
            tasks: var("TASKS"),
            reason: var("REASON"),
            clear: !var("CLEAR").is_empty(),
            follow: var("FOLLOW"),
        },
        &karo_gate_core::record::repo::utc_now(),
    )
}

// `make pool-run`'s words.
#[derive(Debug, Default)]
pub struct Words {
    pub tasks: String,
    pub reason: String,
    pub clear: bool,
    pub follow: String,
}

// The verb over the clone of `cwd`: a run set, ended or listed (the module's doc).
#[must_use]
pub fn run(cwd: &Path, w: &Words, utc: &str) -> Reply {
    let p = match pool(cwd) {
        Ok(p) => p,
        Err(no) => return refused(format!("pool-run: {no}\n")),
    };
    if w.clear {
        return clear(&p.common);
    }
    if w.tasks.trim().is_empty() {
        let out = pool_hold::run::list(&p.common).map_or_else(
            || "pool-run: no run list stands - the scheduling policy hands out (make pool-run TASKS=\"<F> T<n> ...\" sets one)\n".to_owned(),
            |r| listed(&r) + &over_lines("pool-run", &crate::builder_queue::passed_over(&p)),
        );
        return reply(out, String::new(), 0);
    }
    if pool_hold::designated::read(&p.common).is_some() {
        return refused("pool-run: designated work stands (make designate): end it first with make designate CLEAR=1; nothing set\n".to_owned());
    }
    let follow = match w.follow.trim() {
        "" | "0" | "off" => false,
        "1" | "on" => true,
        other => {
            return refused(format!(
                "pool-run: FOLLOW={other} - give FOLLOW=1 to let a listed task's follow-ups join, or leave it out\n"
            ))
        }
    };
    let names = match pool_hold::run::parse(&w.tasks) {
        Ok(n) => n,
        Err(why) => return refused(format!("pool-run: {why}\n")),
    };
    let was = pool_hold::run::list(&p.common);
    let mut out = String::new();
    let names = match sorted(&p.common, &p.clone, names, was.as_ref(), &mut out) {
        Ok(n) => n,
        Err(no) => return refused(no),
    };
    // the standing list's tasks the runner was refused, still open, carried onto the new one
    let names = carried::carried(&p.common, &p.clone, was.as_ref(), names, &mut out);
    // the names the standing run holds prioritized stay at its head, so that nobody has to put them there again
    let first = pool_hold::run::standing_priority(&p.common);
    let names = prioritize::kept_first(names, was.as_ref(), &first, &mut out);
    let knob = |name: &str| tiers::whole(&p.common, name);
    let (depth, cap) = match (knob(tiers::RUN_FOLLOW_DEPTH), knob(tiers::RUN_FOLLOW_CAP)) {
        (Ok(d), Ok(c)) => (d, c),
        (Err(e), _) | (_, Err(e)) => return refused(format!("pool-run: {e}\n")),
    };
    // each listed task's kind sets its depth where its own `:<n>` gives none, the knob's only for a task with no kind
    let (names, mut kinds) = kinded(&p.clone, &names, (depth, cap));
    // a follow-up joined, its line in no tasks.md yet, keeps the kind it joined with
    if let Some(was) = &was {
        for (n, _) in &names {
            if let (false, Some(k)) = (kinds.contains_key(n), was.kind.get(n)) {
                kinds.insert(n.clone(), k.clone());
            }
        }
    }
    let reason = match w.reason.trim() {
        "" => REASON,
        r => r,
    };
    let mut paused_was = None;
    // the list is the GM's go on what it names: a pause lifted, each listed task's hold lifted
    match pool_hold::resume(&p.common) {
        Err(e) => return reply(String::new(), format!("pool-run: not written - {e}\n"), 1),
        Ok(Some(z)) => {
            let _ = writeln!(
                out,
                "pool-run: the pause since {} lifted ({}) - the run list is the go; make pool-run CLEAR=1 puts it back",
                z.utc, z.reason
            );
            paused_was = Some(z);
        }
        Ok(None) => {}
    }
    let plain: Vec<String> = names.iter().map(|(n, _)| n.clone()).collect();
    let lifted = pool_hold::clear(&p.common, &plain);
    if !lifted.is_empty() {
        let _ = writeln!(
            out,
            "pool-run: {} lifted from make pool-hold's hold - listed, its go given",
            lifted.join(", ")
        );
    }
    // the pause lifted recorded with the run, put back when CLEAR=1 ends it
    let set = pool_hold::run::set(&p.common, &names, (reason, utc), (follow, depth, cap))
        .and_then(|()| pool_hold::run::kinds(&p.common, &kinds))
        .and_then(|()| paused_was.map_or(Ok(()), |z| pool_hold::run::lifted(&p.common, &z)));
    if let Err(e) = set {
        return reply(out, format!("pool-run: not written - {e}\n"), 1);
    }
    let follows = if follow {
        format!("FOLLOW=1: a listed task's follow-ups join its end, as many levels and at most as many joined as its kind takes (make pool-run lists each), a task with no kind {depth} level(s) and {cap} joined (make tiers: run-follow-depth, run-follow-cap), a task's own :<n> over its depth")
    } else {
        "each task filed meanwhile is held as it is filed (FOLLOW=1 lets a listed task's follow-ups join)".to_owned()
    };
    let _ = writeln!(out, "pool-run: the run list set - {} - make builder-next and the pool-idle Stop offer only these, in this order, a listed task's own lane repairs with them; {follows}; when every one is ticked or handed in nothing else is handed out until make pool-run CLEAR=1 or make pool-resume", plain.join(", "));
    out += &over_lines("pool-run", &crate::builder_queue::passed_over(&p));
    reply(out, String::new(), 0)
}

// `make pool-run CLEAR=1` under the git common directory `common`: the run list ended, and the pause it lifted put back - CLEAR=1
// ends the list, never gives the go the pause withheld.
fn clear(common: &Path) -> Reply {
    match pool_hold::run::clear(common) {
        Err(e) => reply(String::new(), format!("pool-run: not written - {e}\n"), 1),
        Ok(None) => reply(
            "pool-run: no run list stands - nothing to end\n".to_owned(),
            String::new(),
            0,
        ),
        Ok(Some(r)) => {
            let mut out = ended("pool-run", common, &r);
            if let Some(z) = &r.lifted {
                if let Err(e) = pool_hold::pause_as(common, z) {
                    return reply(out, format!("pool-run: the pause since {} not put back - {e}; make pool-pause REASON=\"{}\" puts it back\n", z.utc, z.reason), 1);
                }
                let _ = writeln!(out, "pool-run: the pause since {} the run lifted put back ({}) - make pool-resume gives the go", z.utc, z.reason);
            }
            reply(out, String::new(), 0)
        }
    }
}

// The names a new list keeps, of `names` read under `clone` and the git common directory `common` with the run `was` standing. A list
// is set again by naming its own entries, some of which have no open box by then, so each is sorted by what became of it:
//
// - a name with an open box is kept;
// - a name with no box read yet is kept where `was` lists it (a follow-up joined from its builder's tree) or a builder's tree holds
//   it, and said on `out`; a joined one keeps the depth it joined with where it gives none;
// - a ticked name is dropped, and each open lane repair of it is listed by its id in its place, said;
// - any other name is refused, and so is a list whose names are all ticked with no lane repair of one open.
//
// # Errors
// The refusal's line: a name with no box that is neither listed nor held (a wrong id or feature), or every name ticked and no lane
// repair of one open.
fn sorted(
    common: &Path,
    clone: &Path,
    names: Vec<(String, Option<u64>)>,
    was: Option<&Run>,
    out: &mut String,
) -> Result<Vec<(String, Option<u64>)>, String> {
    use karo_queue::builder_queue::policy::run::{mark, Mark};
    let held: Vec<String> = karo_text::builder_pool::read_all(common)
        .into_iter()
        .flat_map(|t| {
            t.tasks
                .iter()
                .map(|x| format!("{} {x}", t.feature))
                .collect::<Vec<_>>()
        })
        .collect();
    let (mut kept, mut ticked, mut early, mut shut) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut repairs = None;
    for (n, d) in names {
        match mark(clone, &n) {
            Mark::Open => kept.push((n, d)),
            Mark::Ticked => {
                ticked.push(n.clone());
                let (key, id) = n.split_once(' ').unwrap_or_default();
                let open =
                    repairs.get_or_insert_with(|| karo_queue::builder_queue::repairs::open(common));
                for r in open
                    .iter()
                    .filter(|r| r.key == key && r.tasks.iter().any(|t| t == id))
                {
                    let _ = writeln!(
                        out,
                        "pool-run: {} listed in place of {n}, ticked - its open lane repair",
                        r.id
                    );
                    kept.push((r.id.clone(), None));
                }
            }
            Mark::Absent if was.is_some_and(|w| w.place(&n).is_some()) || held.contains(&n) => {
                let joined = was
                    .filter(|w| w.joined.contains(&n))
                    .and_then(|w| w.depth.get(&n));
                early.push(n.clone());
                kept.push((n, d.or(joined.copied())));
            }
            Mark::Absent => shut.push(n),
        }
    }
    if !shut.is_empty() {
        return Err(format!(
            "pool-run: {} - no box in its feature's tasks (a wrong id or feature), on the standing run or held by a builder's tree; nothing set\n",
            shut.join(", ")
        ));
    }
    let mut seen = std::collections::BTreeSet::new();
    kept.retain(|(n, _)| seen.insert(n.clone()));
    if kept.is_empty() {
        return Err(format!(
            "pool-run: every name is ticked ({}) and no lane repair of one is open - nothing left to run; nothing set\n",
            ticked.join(", ")
        ));
    }
    if !early.is_empty() {
        let _ = writeln!(out, "pool-run: {} kept with no open box read yet - on the standing run or held by a builder's tree; briefed once its line reaches develop", early.join(", "));
    }
    Ok(kept)
}

// The names of a run list, each with its depth given, and each one's kind of change by name ([`kinded`]).
type Kinded = (Vec<(String, Option<u64>)>, BTreeMap<String, String>);

// `make builder-next`'s line of the run list the ranking `r` read: what is left of it, or that it is done and nothing else is
// handed out; empty where no run stands.
pub(crate) fn next_line(r: &karo_queue::builder_queue::policy::Ranking) -> String {
    r.run
        .as_ref()
        .and_then(|s| s.done().or_else(|| s.standing()))
        .map_or_else(String::new, |line| format!("builder-next: {line}\n"))
}

// `verb`'s lines for the run list's tasks `over` that were passed over above the pick: one line for each reason, in the list's order,
// naming every task with its place. Empty where there are none.
pub(crate) fn over_lines(
    verb: &str,
    over: &[(usize, karo_queue::builder_queue::policy::Passed)],
) -> String {
    by_reason(
        &format!("{verb}: passed over on the run list, above its pick"),
        over,
    )
}

// The same as [`over_lines`] for the priority's tasks `over` left out of its offers, where no run list stands.
pub(crate) fn first_lines(
    verb: &str,
    over: &[(usize, karo_queue::builder_queue::policy::Passed)],
) -> String {
    by_reason(
        &format!("{verb}: left out of the priority (make prioritize)"),
        over,
    )
}

// `over` as lines opening `lead`, one line for each reason, in order, naming every task with its place.
fn by_reason(lead: &str, over: &[(usize, karo_queue::builder_queue::policy::Passed)]) -> String {
    let mut by: Vec<(&str, Vec<String>)> = Vec::new();
    for (n, p) in over {
        let name = format!("{n}. {}", p.name);
        match by.iter_mut().find(|(why, _)| *why == p.why) {
            Some((_, names)) => names.push(name),
            None => by.push((&p.why, vec![name])),
        }
    }
    by.iter().fold(String::new(), |mut out, (why, names)| {
        let _ = writeln!(out, "{lead}: {} - {why}", names.join(", "));
        out
    })
}

// PROCESS: BUILDER_SCHEDULING_POLICY.follow_by_kind
// The names `names` of the list with each one's depth given - its own `:<n>`, else its kind's, else the system-wide `default`'s depth
// ([`change_kind::follow`]) - and each one's kind of change by name, as its task line under `clone` tags it. A lane repair's id, and a
// task with no line or no tag, takes the default and names no kind.
fn kinded(clone: &Path, names: &[(String, Option<u64>)], default: (u64, u64)) -> Kinded {
    let mut lines: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    let mut kinds = BTreeMap::new();
    let given = names
        .iter()
        .map(|(n, d)| {
            let line = n.split_once(' ').and_then(|(feature, id)| {
                lines
                    .entry(feature.to_owned())
                    .or_insert_with(|| change_kind::lines(clone, feature))
                    .get(&id_key(id))
                    .cloned()
            });
            if let Some(Ok(t)) = line.as_deref().and_then(change_kind::of) {
                kinds.insert(n.clone(), t.kind.word.to_owned());
            }
            let (depth, _) = change_kind::follow(line.as_deref(), default);
            (n.clone(), Some(d.unwrap_or(depth)))
        })
        .collect();
    (given, kinds)
}

// The run `r` listed, a line each: what it holds, and each task with its kind, depth and the cap its follow-ups count against.
fn listed(r: &Run) -> String {
    let mut out = format!(
        "pool-run: a run list stands since {} - {} (FOLLOW={}, cap {} for a task with no kind; make pool-run CLEAR=1 ends it)\n",
        r.utc,
        r.reason,
        u8::from(r.follow),
        r.cap
    );
    for t in &r.tasks {
        let depth = r.depth.get(t).copied().unwrap_or_default();
        let joined = if r.joined.contains(t) {
            ", a follow-up joined"
        } else {
            ""
        };
        let first = if r.priority.contains(t) {
            ", prioritized"
        } else {
            ""
        };
        let (kind, cap) = r.cap_of(t);
        let kind = kind.unwrap_or("no kind");
        let _ = writeln!(
            out,
            "pool-run: {}. {t} ({kind}, depth {depth}, cap {cap}{joined}{first})",
            r.tasks.iter().position(|x| x == t).unwrap_or_default() + 1
        );
    }
    out
}

// The line `verb` says of the run `r` ended under `common`: what it held, the follow-ups that joined, and the tasks filed under it
// that go back to the ranking.
#[must_use]
pub fn ended(verb: &str, common: &Path, r: &Run) -> String {
    let mut out = format!(
        "{verb}: the run list since {} ended ({}; {} follow-up(s) joined) - the scheduling policy hands out again\n",
        r.utc,
        r.tasks.join(", "),
        r.joined.len()
    );
    let filed = super::back(common, pool_hold::on::RUN);
    if !filed.is_empty() {
        let _ = writeln!(
            out,
            "{verb}: {} filed under it, back in the ranking",
            filed.join(", ")
        );
    }
    out
}

mod carried;
pub mod prioritize;

#[cfg(test)]
mod tests;
