// PROCESS: `POOL_TREES_KEPT_BUSY.designated_only`
// `karo-gate designate`: the work the GM designates while usage is short. `make designate WORK="530 503 S2117"` sets it, tasks and whole
// features together; `ADD=` and `DROP=` change it, `LAST=` names work for its end, `CLEAR=1` ends it, and with none of these it is listed.
// While it stands the scheduling policy offers only the set worked out from it (`karo_queue::builder_queue::policy::designated`), and it
// ends by itself as the account's week resets.
//
// `GOAL="<words>"` names what the work is for: every open task that serves it is printed (`policy::goal`), and stands in the listing until it
// is taken (`ADD=`) or left out with a reason (`LEAVE="<tasks>: <why>"`, several between `;`). `GOAL=none` ends the goal alone, and with
// nothing designated `GOAL=` prints and sets nothing. The runner names a later one to the session once, and says when the designated tasks that
// can start are fewer than the builders (`dispatch/run/short.rs`).
//
// It lifts no pause: the GM designates first and has the scheduler turned on after. A hold is lifted with `GM="<his words>"` alone, that
// of each task he named by itself, since the command cannot tell whose choice a name is. It never stands beside a run list
// (`make pool-run`): each refuses while the other stands.

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::Reply;
use karo_lane::pool_hold::{self, designated};
use karo_queue::builder_queue::policy::designated::{cut_off, names, standing, Set};
use karo_queue::builder_queue::policy::goal;
use karo_queue::builder_queue::policy::queued::holds;
use karo_queue::builder_queue::policy::run::{feature, mark, Mark};
use karo_queue::builder_queue::{memo, policy, readings};
use serde_json::json;

use crate::builder_tree::{log_in, pool, refused, Pool};
use crate::reply;

// `make designate`'s words.
#[derive(Debug, Default)]
pub struct Words {
    pub work: String,
    pub add: String,
    pub drop: String,
    pub last: String,
    // The GM's words that name the work, which lift the hold of each task named.
    pub gm: String,
    pub clear: bool,
    // What the work is for, and the tasks that serve it left out, each with why.
    pub goal: String,
    pub leave: String,
}

// `karo-gate designate` from `cwd`, its words read from `DESIGNATE_WORK`, `_ADD`, `_DROP`, `_LAST`, `_GM`, `_CLEAR`, `_GOAL` and
// `_LEAVE`.
#[must_use]
pub fn cli(cwd: &Path) -> Reply {
    let env = |k: &str| std::env::var(k).ok();
    let var = |k: &str| env(&format!("DESIGNATE_{k}")).unwrap_or_default();
    let w = Words {
        work: var("WORK"),
        add: var("ADD"),
        drop: var("DROP"),
        last: var("LAST"),
        gm: var("GM"),
        clear: !var("CLEAR").is_empty(),
        goal: var("GOAL"),
        leave: var("LEAVE"),
    };
    run(cwd, &w, &env, &karo_gate_core::record::repo::utc_now())
}

// The names each word of the command gives.
struct Named {
    work: Vec<String>,
    add: Vec<String>,
    drop: Vec<String>,
    last: Vec<String>,
    // `GOAL=`'s words, trimmed.
    goal: String,
    // `LEAVE=`'s tasks, each with why.
    leave: Vec<(String, String)>,
}

// `GOAL=`'s word that ends the goal.
const NO_GOAL: &str = "none";

// The verb over the clone of `cwd` at `utc`, the usage reading's directory by `env`.
#[must_use]
pub fn run(cwd: &Path, w: &Words, env: &dyn Fn(&str) -> Option<String>, utc: &str) -> Reply {
    let p = match pool(cwd) {
        Ok(p) => p,
        Err(no) => return refused(format!("designate: {no}\n")),
    };
    if w.clear {
        return clear(&p.common, utc);
    }
    let named = match read(&p, w) {
        Ok(n) => n,
        Err(why) => return refused(format!("designate: {why}; nothing set\n")),
    };
    let mut out = String::new();
    if designated::ended(&p.common).is_ok_and(|e| e.is_some()) {
        out.push_str("designate: the designation before this ended with its week's usage reset\n");
        logged(&p.common, utc, "ended", &[]);
    }
    if [&named.work, &named.add, &named.drop, &named.last]
        .iter()
        .all(|n| n.is_empty())
        && named.goal.is_empty()
        && named.leave.is_empty()
    {
        return reply(out + &listed(&p, false), String::new(), 0);
    }
    let was = designated::read(&p.common);
    let sets = !named.work.is_empty() || !named.last.is_empty();
    if was.is_none() && !sets && !named.goal.is_empty() && named.goal != NO_GOAL {
        let _ = writeln!(out, "designate: nothing is designated, so nothing set; the open tasks that serve \"{}\", for WORK=\"...\" beside the same GOAL= to take:", named.goal);
        for s in goal::serving(&p.clone, &ranking(&p), &named.goal) {
            let _ = writeln!(out, "designate:   {}", s.said());
        }
        out.push_str(&found_by(&named.goal));
        return reply(out, String::new(), 0);
    }
    if was.is_none() && pool_hold::run::list(&p.common).is_some() {
        return refused("designate: a run list stands (make pool-run): end it first with make pool-run CLEAR=1; nothing set\n".to_owned());
    }
    if was.is_none() && named.work.is_empty() && named.last.is_empty() {
        return refused("designate: nothing is designated to change: make designate WORK=\"<feature or task> ...\" sets it\n".to_owned());
    }
    let has_goal = was.as_ref().is_some_and(|d| d.goal.is_some());
    if !named.leave.is_empty() && !has_goal && named.goal.is_empty() {
        return refused("designate: LEAVE= leaves out a task that serves the goal, and none is named: GOAL=\"<words>\" beside it names one; nothing set\n".to_owned());
    }
    let reset = reset(env);
    // which tasks a builder is at that this takes off is read over every feature, tens of seconds, so before the lock
    let plan = |before: Option<&designated::Designated>| {
        let mut d = before.cloned();
        turned(&mut d, &named, reset, utc);
        finishing(&p, before, d.as_mut(), &named)
    };
    let finish = |d: &mut Option<designated::Designated>, cut: Vec<String>| {
        turned(d, &named, reset, utc);
        if let Some(d) = d {
            finished(d, &named, &cut);
        }
        cut
    };
    let kept = match designated::change_from(&p.common, plan, finish) {
        Ok(kept) => kept,
        Err(e) => return reply(out, format!("designate: not written - {e}\n"), 1),
    };
    if !kept.is_empty() {
        let names = kept.join(" ");
        let _ = writeln!(out, "designate: {} under way, so in until done, started again where its builder stops short - make designate DROP=\"{names}\" once more takes it off too", kept.join(", "));
    }
    let asked = !named.goal.is_empty();
    let all = [named.work, named.add, named.last].concat();
    logged(&p.common, utc, "set", &all);
    lifted(&p, w, &all, &mut out);
    if let Some(z) = pool_hold::paused(&p.common) {
        let _ = writeln!(out, "designate: the pool stays paused since {} ({}) - make pool-resume ends the pause and keeps the designation", z.utc, z.reason);
    }
    reply(out + &listed(&p, asked), String::new(), 0)
}

// The words of `w` as names, each one designated anew an open task or a feature there is.
//
// # Errors
// Why a word is none.
fn read(p: &Pool, w: &Words) -> Result<Named, String> {
    let there = |text: &str| -> Result<Vec<String>, String> {
        let all = names(text)?;
        for n in &all {
            if !n.contains(' ') {
                feature(&p.clone, n).ok_or_else(|| format!("{n} is no feature"))?;
                continue;
            }
            match mark(&p.clone, n) {
                Mark::Open => {}
                Mark::Ticked => return Err(format!("{n} is done")),
                Mark::Absent => {
                    return Err(format!(
                        "{n} has no open box (a wrong id, or not on staging yet)"
                    ))
                }
            }
        }
        Ok(all)
    };
    Ok(Named {
        work: there(&w.work)?,
        add: there(&w.add)?,
        drop: names(&w.drop)?,
        last: there(&w.last)?,
        goal: goal_of(&w.goal)?,
        leave: left_out(&w.leave)?,
    })
}

// `GOAL=`'s words.
//
// # Errors
// They find nothing.
fn goal_of(text: &str) -> Result<String, String> {
    let text = text.trim();
    if !text.is_empty() && goal::words(text).is_empty() {
        return Err(format!(
            "GOAL=\"{text}\" holds no word a task could be found by"
        ));
    }
    Ok(text.to_owned())
}

// `LEAVE="S131 S141: <why>; S7: <why>"` as each task with why.
//
// # Errors
// A part with no reason, or a word that names no task.
fn left_out(text: &str) -> Result<Vec<(String, String)>, String> {
    let mut out = Vec::new();
    for part in text.split(';').map(str::trim).filter(|p| !p.is_empty()) {
        let (tasks, why) = part.split_once(':').unwrap_or((part, ""));
        if why.trim().is_empty() {
            return Err(format!(
                "LEAVE=\"{part}\" gives no reason: \"<task> ...: <why>\", several between `;`"
            ));
        }
        for n in names(tasks)? {
            if !n.contains(' ') {
                return Err(format!("LEAVE= names tasks, and {n} is a feature"));
            }
            out.push((n, why.trim().to_owned()));
        }
    }
    Ok(out)
}

// The tasks a builder is at that the change from `before` to `d` takes off, kept in until they are done; none that `DROP=` names while it
// was finishing already.
fn finishing(
    p: &Pool,
    before: Option<&designated::Designated>,
    d: Option<&mut designated::Designated>,
    named: &Named,
) -> Vec<String> {
    let (Some(before), Some(d)) = (before, d) else {
        return Vec::new();
    };
    let twice: Vec<String> = before.finishing.clone();
    finished(d, named, &[]);
    let mut cut = cut_off(&p.clone, before, d);
    cut.retain(|n| !(twice.contains(n) && named.drop.contains(n)));
    cut
}

// The finishing tasks of `d` with those `DROP=` names once more taken off and those just cut off, `cut`, in.
fn finished(d: &mut designated::Designated, named: &Named, cut: &[String]) {
    d.finishing.retain(|n| !named.drop.contains(n));
    for n in cut {
        if !d.finishing.contains(n) {
            d.finishing.push(n.clone());
        }
    }
}

// The ranking the runner hands out by.
fn ranking(p: &Pool) -> policy::Ranking {
    let read = karo_lane::lane_wake::Reading::new(p.common.clone());
    policy::kept::ranked(&p.clone, &read)
}

// The designation `d` changed by `named` at `utc`: set anew by `WORK=`, what came of its work and the marks kept, since a new showstopper
// is one still. `reset` is written where it has none, and never moved.
fn turned(d: &mut Option<designated::Designated>, named: &Named, reset: Option<u64>, utc: &str) {
    let d = d.get_or_insert_with(designated::Designated::default);
    if !named.work.is_empty() || d.utc.is_empty() {
        d.names.clear();
        d.last.clear();
        utc.clone_into(&mut d.utc);
    }
    d.names
        .retain(|n| !named.drop.contains(n) && !named.last.contains(n));
    d.last
        .retain(|n| !named.drop.contains(n) && !named.add.contains(n));
    let add = |to: &mut Vec<String>, n: &String| {
        if !to.contains(n) {
            to.push(n.clone());
        }
    };
    for n in named.work.iter().chain(&named.add) {
        add(&mut d.names, n);
    }
    for n in &named.last {
        // named both ways, it is of the first
        if !d.names.contains(n) {
            add(&mut d.last, n);
        }
    }
    d.reset = d.reset.or(reset);
    if named.goal == NO_GOAL {
        d.goal = None;
    } else if !named.goal.is_empty() && d.goal.as_ref().is_none_or(|g| g.words != named.goal) {
        d.goal = Some(designated::Goal {
            words: named.goal.clone(),
            ..designated::Goal::default()
        });
    }
    if let Some(g) = &mut d.goal {
        // taken after all, it is left out no more
        g.left
            .retain(|n, _| !d.names.contains(n) && !d.last.contains(n));
        g.left.extend(named.leave.iter().cloned());
    }
    // what was only dropped from is no new work, whose end is said again
    if d.changed.is_empty()
        || !(named.work.is_empty() && named.add.is_empty() && named.last.is_empty())
    {
        utc.clone_into(&mut d.changed);
    }
}

// The reset of the account's week by the newest live usage reading.
fn reset(env: &dyn Fn(&str) -> Option<String>) -> Option<u64> {
    let dir = karo_base::soft_cap::cap_dir(env)?;
    karo_base::soft_cap::resets(&dir, karo_os::iso::now())
}

// The holds of the tasks `all` named by themselves: lifted where the GM's words are given, said either way.
fn lifted(p: &Pool, w: &Words, all: &[String], out: &mut String) {
    let tasks: Vec<String> = all.iter().filter(|n| n.contains(' ')).cloned().collect();
    if !w.gm.trim().is_empty() {
        let off = pool_hold::clear(&p.common, &tasks);
        if !off.is_empty() {
            let _ = writeln!(out, "designate: {} lifted from make pool-hold's hold - designated in the GM's words (\"{}\")", off.join(", "), w.gm.trim());
        }
    }
    let held = holds(&p.clone, &p.common);
    for t in &tasks {
        if let Some(h) = pool_hold::holding(&held, t) {
            let how = if h.covers.is_some() {
                "its category is on hold, which no designation lifts"
            } else {
                "GM=\"<his words>\" beside its name lifts the hold, where he named it"
            };
            let _ = writeln!(out, "designate: {t} stays held ({}) - {how}", h.reason);
        }
    }
}

// `CLEAR=1`: the designation under `common` ended.
fn clear(common: &Path, utc: &str) -> Reply {
    match designated::change(common, Option::take) {
        Err(e) => reply(String::new(), format!("designate: not written - {e}\n"), 1),
        Ok(None) => reply(
            "designate: nothing is designated - nothing to end\n".to_owned(),
            String::new(),
            0,
        ),
        Ok(Some(d)) => {
            logged(common, utc, "ended", &[]);
            let named = [d.names, d.last].concat().join(", ");
            reply(format!("designate: ended ({named}) - the scheduling policy hands out again, and no hold was left by it\n"), String::new(), 0)
        }
    }
}

// The line of the pool's log that says the designation of `names` was `what`: set, or ended.
fn logged(common: &Path, utc: &str, what: &str, names: &[String]) {
    log_in(
        common,
        &json!({"utc": utc, "event": "designated", "what": what, "detail": names.join(", ")}),
    );
}

// What is designated and what is in on its account (FR-011): each open member with why, each held one with its hold's reason, what the
// last ones wait for, and the open `[blocking]` tasks outside, which stood before. `asked` as [`served`] takes it.
fn listed(p: &Pool, asked: bool) -> String {
    let mut out = String::new();
    // one set and one reading of each file for all it says
    let _memo = memo::Scope::begin();
    let (Some(d), Some(set)) = (designated::read(&p.common), standing(&p.clone)) else {
        return "designate: nothing is designated - the scheduling policy hands out (make designate WORK=\"<feature or task> ...\" sets it)\n".to_owned();
    };
    let until = d.reset.map_or_else(
        || "at the week's usage reset, which the first usage reading gives".to_owned(),
        |r| format!("at the week's usage reset, {}", karo_os::iso::utc(r)),
    );
    let _ = writeln!(
        out,
        "designate: only this work is handed out since {}: {}; it ends {until}, or at make designate CLEAR=1",
        d.utc,
        d.names.join(", ")
    );
    if !d.last.is_empty() {
        let _ = writeln!(out, "designate: last, {}", d.last.join(", "));
    }
    if let Some(r) = pool_hold::run::list(&p.common) {
        let _ = writeln!(out, "designate: a run list since {} stands under it, set by an older tree, and is not worked (make pool-run CLEAR=1 ends it)", r.utc);
    }
    members(p, &set, &mut out);
    if let Some(g) = &d.goal {
        served(p, &set, g, asked, &mut out);
    }
    out
}

// What the listing cannot see: five of the ten tasks missed on 2026-12-28 say nothing of tokens where it reads.
fn found_by(goal: &str) -> String {
    format!(
        "designate: found by {} in a task's type, title or token line; one that serves it and says none of these is not named - more words find more\n",
        goal::words(goal).join(", ")
    )
}

// The open tasks that serve the goal `g`: how many are in `set`, each neither taken nor left yet, and each left out with why. They are named to
// the session by this, so the runner names none of them again. Whether each neither taken nor left can start is said only where `GOAL=` `asked`
// it: that takes a ranking, half the time of a listing that is asked for far more often.
fn served(p: &Pool, set: &Set, g: &designated::Goal, asked: bool, out: &mut String) {
    let all = goal::found(&p.clone, &g.words);
    let names: Vec<String> = all.iter().map(|s| s.name.clone()).collect();
    let taken = names.iter().filter(|n| set.takes(n, &[])).count();
    let _ = writeln!(
        out,
        "designate: the goal \"{}\": {} open tasks serve it, {taken} of them in",
        g.words,
        names.len()
    );
    out.push_str(&found_by(&g.words));
    let mut open = goal::open_to(all, set, g);
    if !open.is_empty() {
        let more = if asked {
            // not the kept ranking: made under this listing's memo it could be kept with a print newer than what it read
            open = goal::startable(open, &policy::ranked(&p.clone, ""));
            String::new()
        } else {
            format!(", GOAL=\"{}\" says which can start", g.words)
        };
        let _ = writeln!(out, "designate: {} neither taken nor left - ADD=\"<task> ...\" takes, LEAVE=\"<task> ...: <why>\" leaves{more}:", open.len());
    }
    for s in open {
        let line = if asked { s.said() } else { s.named() };
        let _ = writeln!(out, "designate:   {line}");
    }
    for (n, why) in g.left.iter().filter(|(n, _)| names.contains(n)) {
        let _ = writeln!(out, "designate: left out, {n}: {why}");
    }
    let _ = designated::said_of_goal(&p.common, &names);
}

// The lines of the members of `set`, and of the showstoppers and the status line's bugs outside it.
fn members(p: &Pool, set: &Set, out: &mut String) {
    let held = holds(&p.clone, &p.common);
    if set.members.is_empty() {
        out.push_str("designate: every task of it is done\n");
    }
    for m in &set.members {
        let hold = pool_hold::holding(&held, &m.name)
            .map_or_else(String::new, |h| format!(" - HELD: {}", h.reason));
        let last = match (m.last, set.waits) {
            (false, _) => "",
            (true, false) => " - last",
            (true, true) => " - last, waits until every other one that is not held is done",
        };
        let _ = writeln!(out, "designate:   {} ({}){last}{hold}", m.name, m.why);
    }
    let open = readings::open_bugfix(&p.clone, &p.common, "").unwrap_or_default();
    let stood: Vec<String> = open
        .iter()
        .filter(|t| policy::ranks_blocking(&t.title) || policy::status_line::bug(&t.title))
        .map(|t| format!("{} {}", karo_text::names::key_of(&t.feature), t.id))
        .filter(|n| set.member(n).is_none())
        .collect();
    if !stood.is_empty() {
        let _ = writeln!(out, "designate: open [blocking] tasks and bugs of the status line outside it, which stood before: {} - make designate ADD= takes one in", stood.join(", "));
    }
}

#[cfg(test)]
mod tests;
