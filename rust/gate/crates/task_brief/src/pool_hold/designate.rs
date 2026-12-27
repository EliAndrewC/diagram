// PROCESS: `POOL_TREES_KEPT_BUSY.designated_only`
// `l7r-gate designate`: the work the GM designates while usage is short. `make designate WORK="530 503 S2117"` sets it, tasks and whole
// features together; `ADD=` and `DROP=` change it, `LAST=` names work for its end, `CLEAR=1` ends it, and with none of these it is listed.
// While it stands the scheduling policy offers only the set worked out from it (`l7r_queue::builder_queue::policy::designated`), and it
// ends by itself as the account's week resets.
//
// It lifts no pause: the GM designates first and has the scheduler turned on after. A hold is lifted with `GM="<his words>"` alone, that
// of each task he named by itself, since the command cannot tell whose choice a name is. It never stands beside a run list
// (`make pool-run`): each refuses while the other stands.

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::Reply;
use l7r_lane::pool_hold::{self, designated};
use l7r_queue::builder_queue::policy::designated::{names, standing, Set};
use l7r_queue::builder_queue::policy::queued::holds;
use l7r_queue::builder_queue::policy::run::{feature, mark, Mark};
use l7r_queue::builder_queue::{policy, readings};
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
}

// `l7r-gate designate` from `cwd`, its words read from `DESIGNATE_WORK`, `_ADD`, `_DROP`, `_LAST`, `_GM` and `_CLEAR`.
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
    };
    run(cwd, &w, &env, &l7r_gate_core::record::repo::utc_now())
}

// The names each word of the command gives.
struct Named {
    work: Vec<String>,
    add: Vec<String>,
    drop: Vec<String>,
    last: Vec<String>,
}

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
    {
        return reply(out + &listed(&p), String::new(), 0);
    }
    let was = designated::read(&p.common);
    if was.is_none() && pool_hold::run::list(&p.common).is_some() {
        return refused("designate: a run list stands (make pool-run): end it first with make pool-run CLEAR=1; nothing set\n".to_owned());
    }
    if was.is_none() && named.work.is_empty() && named.last.is_empty() {
        return refused("designate: nothing is designated to change: make designate WORK=\"<feature or task> ...\" sets it\n".to_owned());
    }
    let reset = reset(env);
    if let Err(e) = designated::change(&p.common, |d| turned(d, &named, reset, utc)) {
        return reply(out, format!("designate: not written - {e}\n"), 1);
    }
    let all = [named.work, named.add, named.last].concat();
    logged(&p.common, utc, "set", &all);
    lifted(&p, w, &all, &mut out);
    if let Some(z) = pool_hold::paused(&p.common) {
        let _ = writeln!(out, "designate: the pool stays paused since {} ({}) - make pool-resume ends the pause and keeps the designation", z.utc, z.reason);
    }
    reply(out + &listed(&p), String::new(), 0)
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
    })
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
    // what was only dropped from is no new work, whose end is said again
    if d.changed.is_empty()
        || !(named.work.is_empty() && named.add.is_empty() && named.last.is_empty())
    {
        utc.clone_into(&mut d.changed);
    }
}

// The reset of the account's week by the newest live usage reading.
fn reset(env: &dyn Fn(&str) -> Option<String>) -> Option<u64> {
    let dir = l7r_base::soft_cap::cap_dir(env)?;
    l7r_base::soft_cap::resets(&dir, l7r_os::iso::now())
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
// last ones wait for, and the open `[blocking]` tasks outside, which stood before.
fn listed(p: &Pool) -> String {
    let mut out = String::new();
    let (Some(d), Some(set)) = (designated::read(&p.common), standing(&p.clone)) else {
        return "designate: nothing is designated - the scheduling policy hands out (make designate WORK=\"<feature or task> ...\" sets it)\n".to_owned();
    };
    let until = d.reset.map_or_else(
        || "at the week's usage reset, which the first usage reading gives".to_owned(),
        |r| format!("at the week's usage reset, {}", l7r_os::iso::utc(r)),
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
    out
}

// The lines of the members of `set`, and of the showstoppers outside it.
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
        .filter(|t| policy::ranks_blocking(&t.title))
        .map(|t| format!("{} {}", l7r_text::names::key_of(&t.feature), t.id))
        .filter(|n| set.member(n).is_none())
        .collect();
    if !stood.is_empty() {
        let _ = writeln!(out, "designate: open [blocking] tasks outside it, which stood before: {} - make designate ADD= takes one in", stood.join(", "));
    }
}

#[cfg(test)]
mod tests;
