// `karo-gate pool-hold`: the picks the session holds for the GM's go. `make pool-hold TASKS="<F> T<n> [T<n> ...] [<F> T<n> ...]"
// REASON="<why>" [UNTIL=<UTC time>]` sets a hold, which lifts itself at that time where one is given; `ON="GM:<question id> lane:<id> tools:<commit> F<n> session"` in place of `UNTIL=` ends it once each is met ([`on`]); `make pool-hold CLEAR=1 [TASKS=...]` lifts it and a bare `make pool-hold` lists it.
//
// A hold is recorded once, in the git common directory (`karo_lane::pool_hold`), so that the pool-idle Stop does not ask about the same
// waiting task at every freed tree. The scheduling policy passes a held task over, for `make builder-next` and the pool-idle Stop
// alike, until it is lifted here or a builder's tree is taken for it ([`go`]), which is the GM's go acted on.

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::Reply;
use karo_lane::pool_hold;
use karo_queue::builder_queue::policy::early;

use crate::builder_tree::{pool, refused, Pool};
use crate::reply;
use crate::run_held;

// `karo-gate pool-hold` from `cwd`, its words read from `POOL_HOLD_TASKS`, `POOL_HOLD_REASON`, `POOL_HOLD_CLEAR`, `POOL_HOLD_UNTIL` and
// `POOL_HOLD_FILINGS` (the Makefile's `TASKS=`, `REASON=`, `CLEAR=`, `UNTIL=` and `FILINGS=`, the last [`filings`]).
#[must_use]
pub fn cli(cwd: &Path) -> Reply {
    cli_with(cwd, &|k: &str| {
        std::env::var(format!("POOL_HOLD_{k}")).unwrap_or_default()
    })
}

// [`cli`] reading its words from `var` (`TASKS`, `REASON`, `CLEAR`, `UNTIL`, `FILINGS`: a test's own, never the process's).
fn cli_with(cwd: &Path, var: &dyn Fn(&str) -> String) -> Reply {
    let word = var("FILINGS");
    if !word.trim().is_empty() {
        return filings(
            cwd,
            &word,
            &var("REASON"),
            &karo_gate_core::record::repo::utc_now(),
        );
    }
    let clear = !var("CLEAR").is_empty();
    let (tasks, reason) = (var("TASKS"), var("REASON"));
    let utc = karo_gate_core::record::repo::utc_now();
    if !var("CATEGORY").trim().is_empty() || !var("RUNNING").trim().is_empty() {
        return category::cli(cwd, var, (clear, &utc));
    }
    let (word, on) = (var("UNTIL"), var("ON"));
    if !on.trim().is_empty() {
        if clear || tasks.trim().is_empty() || !word.trim().is_empty() {
            return refused("pool-hold: ON= goes with the tasks it holds, and with no UNTIL= - make pool-hold TASKS=\"<F> [T<n> ...]\" ON=\"<GM:<f>#<row> lane:<id> tools:<commit> F<n> session>\" REASON=\"<why>\"\n".to_owned());
        }
        return on::cli(cwd, (&tasks, &on, &reason), &utc);
    }
    if word.trim().is_empty() {
        // PROCESS: `POOL_TREES_KEPT_BUSY.decision_clears`
        if !clear && !tasks.trim().is_empty() {
            return refused(format!("pool-hold: a hold names what ends it - {ENDS}\n"));
        }
        return run(cwd, &tasks, &reason, clear, &utc);
    }
    if clear || tasks.trim().is_empty() {
        return refused("pool-hold: UNTIL= goes with the tasks it holds - make pool-hold TASKS=\"<F> T<n> [T<n> ...]\" UNTIL=<UTC time> REASON=\"<why>\"\n".to_owned());
    }
    match ahead(word.trim(), &utc) {
        Ok(at) => run_until(cwd, &tasks, &reason, false, (&utc, Some(at))),
        Err(why) => refused(format!("pool-hold: {why}\n")),
    }
}

// The words that end a hold, as the refusals of a hold with neither give them.
const ENDS: &str = "ON=\"<GM:<f>#<row> lane:<batch|repair> tools:<commit> F<n> run pause filings>\" lifts it once each is over (tools: the shared tools built with it; F<n>: that feature closed), UNTIL=2026-12-25T00:00Z at that time, ON=session by make pool-hold CLEAR=1 alone";

// What ends a hold a command is given: the time of `until` or the conditions of `on`, one of the two, in the clone at `clone` with the
// git common directory `common`, at `utc`.
//
// # Errors
// Neither or both given; a time or a condition [`ahead`] or [`on::parse`] refuses, or one met already.
pub fn ends(
    (clone, common): (&Path, &Path),
    (on, until): (&str, &str),
    utc: &str,
) -> Result<(Option<u64>, Vec<String>), String> {
    match (on.trim(), until.trim()) {
        ("", "") => Err(format!("a hold names what ends it - {ENDS}")),
        ("", until) => Ok((Some(ahead(until, utc)?), Vec::new())),
        (on, "") => {
            let words = pool_hold::on::parse(on)?;
            on::standing((clone, common), &words)?;
            Ok((None, words))
        }
        _ => Err("ON= and UNTIL= are given apart".to_owned()),
    }
}

// `UNTIL=`'s `word` as epoch seconds, read as a task line's `(waits: <time>)` is; an error where it is no UTC time, or one
// `utc` has reached.
fn ahead(word: &str, utc: &str) -> Result<u64, String> {
    use karo_records::features::waits::time;
    let at = time(word)
        .ok_or_else(|| format!("UNTIL={word} is no UTC time - give UNTIL=2026-12-25T00:00Z"))?;
    if time(utc).is_some_and(|now| at <= now) {
        return Err(format!(
            "UNTIL={word} is past (now {utc}): it would hold nothing"
        ));
    }
    Ok(at)
}

// Waits for a task's turn. It takes the common directory, the feature's key with its tasks, and the name of the command that asks with
// the seconds it may wait. It is [`run_held::turn`] in every run but a test's.
type Turn<'a> =
    &'a dyn Fn(&Path, (&str, &[String]), (&str, f64)) -> Result<run_held::Briefing, String>;

// The verb over the clone of `cwd`: a hold set, lifted or listed (the module's doc).
#[must_use]
pub fn run(cwd: &Path, tasks: &str, reason: &str, clear: bool, utc: &str) -> Reply {
    run_until(cwd, tasks, reason, clear, (utc, None))
}

// [`run`] at `utc`, a hold it sets lifting itself at `until`, where one is given.
fn run_until(
    cwd: &Path,
    tasks: &str,
    reason: &str,
    clear: bool,
    (utc, until): (&str, Option<u64>),
) -> Reply {
    let turn: Turn<'_> = &|common, of, by| run_held::turn(common, Path::new("/proc"), of, by);
    run_turned(cwd, tasks, reason, (clear, utc, until), turn)
}

// [`run_until`], each task's turn waited for by `turn`.
fn run_turned(
    cwd: &Path,
    tasks: &str,
    reason: &str,
    (clear, utc, until): (bool, &str, Option<u64>),
    turn: Turn<'_>,
) -> Reply {
    let p = match pool(cwd) {
        Ok(p) => p,
        Err(no) => return refused(format!("pool-hold: {no}\n")),
    };
    let names = if tasks.trim().is_empty() {
        Vec::new()
    } else {
        match pool_hold::parse(tasks) {
            Ok(n) => n,
            Err(why) => return refused(format!("pool-hold: {why}\n")),
        }
    };
    if clear {
        lift(&p, &names, utc)
    } else if names.is_empty() {
        list(&p)
    } else {
        hold(&p, &names, reason, (utc, until), turn)
    }
}

// The holds over `names` lifted at `utc`, every task where none is named.
fn lift(p: &Pool, names: &[String], utc: &str) -> Reply {
    let common = &p.common;
    let mut lifted = pool_hold::clear(common, names);
    // PROCESS: BUILDER_SCHEDULING_POLICY.pass_kept
    // a SCHED_OK's pass (karo_queue::sched_pass, its own record) ends here too
    lifted.extend(
        karo_queue::sched_pass::clear(common, names)
            .into_iter()
            .map(|n| format!("{n} (a SCHED_OK's pass)")),
    );
    // PROCESS: `POOL_TREES_KEPT_BUSY.too_early_held_off`
    // so does the hold a builder that stopped before building left, the lane's log its record
    lifted.extend(
        early::clear(common, &p.clone, names, utc)
            .into_iter()
            .map(|n| format!("{n} (held off: its builder stopped before building)")),
    );
    let said = if lifted.is_empty() {
        "pool-hold: nothing lifted - no such task is held\n".to_owned()
    } else {
        format!(
            "pool-hold: lifted {} - the scheduling policy offers it again\n",
            lifted.join(", ")
        )
    };
    reply(said, String::new(), 0)
}

// Each of `ids` that the ranking of `p`'s clone passes over because its builder stopped before building, said on `out` with why and what
// lifts it by hand. The priority lifts none: the next builder would stop for the same reason.
// PROCESS: `POOL_TREES_KEPT_BUSY.too_early_held_off`
pub(crate) fn held_off(p: &Pool, ids: &[String], out: &mut String) {
    let off = early::standing(&p.common, &p.clone, karo_os::iso::now());
    for e in off.iter().filter(|e| ids.contains(&e.name)) {
        let _ = writeln!(
            out,
            "prioritize: {0} is NOT offered yet - {1}; if that reason is gone, make pool-hold CLEAR=1 TASKS=\"{0}\" lifts it",
            e.name, e.why
        );
    }
}

// The hold under `common` listed, the pause, the hold on filing and the kept passes with it.
fn list(p: &Pool) -> Reply {
    let common = &p.common;
    let held = pool_hold::read(common);
    let mut out = String::new();
    if let Some(z) = pool_hold::paused(common) {
        let _ = writeln!(
            out,
            "pool-hold: the pool is PAUSED since {} - {} (make pool-resume ends it)",
            z.utc, z.reason
        );
    }
    if let Some(f) = pool_hold::filings(common) {
        let _ = writeln!(
            out,
            "pool-hold: FILINGS=on since {} - {} (make pool-hold FILINGS=off ends it)",
            f.utc, f.reason
        );
    }
    for h in held.iter().filter(|h| h.covers.is_none()) {
        // a hold is `make pool-hold`'s alone: a pick that a SCHED_OK passed over is none, and is listed below
        let until = h
            .until
            .map_or_else(String::new, |t| format!(" until {}", karo_os::iso::utc(t)));
        let until = match (h.on.is_empty(), h.until) {
            (false, _) => format!(" on {}", h.on.join(", ")),
            (true, None) => ", its end unnamed".to_owned(),
            (true, Some(_)) => until,
        };
        let _ = writeln!(
            out,
            "pool-hold: {} held since {}{until} - {}",
            h.name, h.utc, h.reason
        );
    }
    out.push_str(&pool_hold::category::lines(common, &held));
    // the picks a SCHED_OK passed over, kept apart from the hold and said as no hold
    for s in karo_queue::sched_pass::read(common) {
        let _ = writeln!(
            out,
            "pool-hold: {} set aside by a SCHED_OK since {} until the pick changes or it lapses at its bound, no hold - {}",
            s.name, s.utc, s.line
        );
    }
    // the tasks held off because their builder stopped before building
    let off = early::standing(common, &p.clone, karo_os::iso::now());
    for e in &off {
        let _ = writeln!(out, "pool-hold: {} - {}", e.name, e.why);
    }
    if held.is_empty() && off.is_empty() {
        out.push_str("pool-hold: nothing held\n");
    }
    reply(out, String::new(), 0)
}

// Why a time is not set on `names`: one of them is held under `common` with none, the GM's go not
// given, and a time over that hold would lift it by the clock; none where no such hold stands.
fn undated(common: &Path, names: &[String]) -> Option<String> {
    let held = pool_hold::read(common);
    let h = held
        .iter()
        .find(|h| h.until.is_none() && h.on.is_empty() && names.contains(&h.name))?;
    Some(format!(
        "pool-hold: {0} is already held with no time ({1}), and UNTIL= would lift that hold by the clock - nothing changed; where its go is given, make pool-hold CLEAR=1 TASKS=\"{0}\" first\n",
        h.name, h.reason
    ))
}

// `names` held for `reason` at `utc`, until the time `until` where one is given.
fn hold(
    p: &Pool,
    names: &[String],
    reason: &str,
    (utc, until): (&str, Option<u64>),
    turn: Turn<'_>,
) -> Reply {
    if !karo_base::escape::enough(reason.trim()) {
        return refused("pool-hold: a hold states why - make pool-hold TASKS=\"<F> T<n> [T<n> ...] [<F> T<n> ...]\" REASON=\"<why it waits, two words or more>\"\n".to_owned());
    }
    if let Some(no) = until.and_then(|_| undated(&p.common, names)) {
        return refused(no);
    }
    // written after any brief of the task under way, whose handout would lift the hold ([`go`]); where a brief outlasts the wait the
    // hold is written all the same, for the builder's end to read
    let _turns: Vec<_> = names
        .iter()
        .map(|n| {
            let (key, id) = n.split_once(' ').unwrap_or(("repair", n));
            turn(
                &p.common,
                (key, &[id.to_owned()]),
                (run_held::HOLDS, run_held::TURN_WAIT_S),
            )
        })
        .collect();
    if let Err(e) = pool_hold::set_until(&p.common, names, (reason.trim(), utc), until) {
        return reply(String::new(), format!("pool-hold: not written - {e}\n"), 1);
    }
    let end = until.map_or_else(String::new, |t| {
        format!(
            "{}, when it lifts itself, or before then ",
            karo_os::iso::utc(t)
        )
    });
    reply(
        format!(
            "pool-hold: held {} - the scheduling policy passes it over (make builder-next, the pool-idle Stop) until {end}make pool-hold CLEAR=1 or a builder's tree is taken for it\n{}",
            names.join(", "),
            in_tree::said(p, names)
        ),
        String::new(),
        0,
    )
}

// The hold on filing (`karo_lane::pool_hold::filings_on`): `make pool-hold FILINGS=on REASON="<why>"` holds each task `make task-add`
// files as it is filed, while handouts run, until `FILINGS=off`. Refused for a reason of fewer than two words, or a word neither `on`
// nor `off`.
#[must_use]
pub fn filings(cwd: &Path, word: &str, reason: &str, utc: &str) -> Reply {
    let p = match pool(cwd) {
        Ok(p) => p,
        Err(no) => return refused(format!("pool-hold: {no}\n")),
    };
    match word.trim() {
        "on" => {
            if !karo_base::escape::enough(reason.trim()) {
                return refused("pool-hold: a hold on filing states why - make pool-hold FILINGS=on REASON=\"<why each filing waits, two words or more>\"\n".to_owned());
            }
            if let Err(e) = pool_hold::filings_on(&p.common, reason.trim(), utc) {
                return reply(String::new(), format!("pool-hold: not written - {e}\n"), 1);
            }
            reply(
                "pool-hold: FILINGS=on - each task make task-add files is held as it is filed, handouts running, until make pool-hold FILINGS=off\n".to_owned(),
                String::new(),
                0,
            )
        }
        "off" => match pool_hold::filings_off(&p.common) {
            Err(e) => reply(String::new(), format!("pool-hold: not written - {e}\n"), 1),
            Ok(None) => reply(
                "pool-hold: no hold on filing stands - nothing to lift\n".to_owned(),
                String::new(),
                0,
            ),
            Ok(Some(f)) => reply(
                format!(
                    "pool-hold: the hold on filing since {} lifted ({}); the tasks it held go back to the ranking\n",
                    f.utc, f.reason
                ),
                String::new(),
                0,
            ),
        },
        other => refused(format!(
            "pool-hold: FILINGS={other} - give FILINGS=on or FILINGS=off\n"
        )),
    }
}

// `karo-gate pool-pause` from `cwd`: `make pool-pause REASON="<why>"`, its reason read from `POOL_PAUSE_REASON`. `SOFT_CAP=1`
// (`POOL_PAUSE_SOFT_CAP`) is the weekly soft cap's pause, read from the session's own usage reading.
#[must_use]
pub fn pause_cli(cwd: &Path) -> Reply {
    let env = |k: &str| std::env::var(k).ok();
    let soft = !env("POOL_PAUSE_SOFT_CAP").unwrap_or_default().is_empty();
    pause_with(
        cwd,
        &env("POOL_PAUSE_REASON").unwrap_or_default(),
        soft.then_some(&env as Env),
        &karo_gate_core::record::repo::utc_now(),
    )
}

// The pool paused (`karo_lane::pool_hold::pause`): the pool-idle Stop names no handout, though its wake rules still hold, and each task
// filed is held as it is filed, until `make pool-resume`. Refused for a reason of fewer than two words.
#[must_use]
pub fn pause(cwd: &Path, reason: &str, utc: &str) -> Reply {
    pause_with(cwd, reason, None, utc)
}

// The environment's reader [`pause_with`] takes for a soft cap's pause.
type Env<'a> = &'a dyn Fn(&str) -> Option<String>;

// [`pause`], or with `soft` the weekly soft cap's pause (`karo_base::soft_cap`). That one records the session's reading
// (`CLAUDE_CODE_SESSION_ID`'s `latest-<session>.json` under `USAGE_CAP_DIR` or the home's, read by `soft`) and its account's cap, so
// that the pause lifts itself once the cap is above the figure or the week has reset; where no reason is given, its reason says so. It is refused where the
// session has no live reading, or its figure is under the cap: no soft cap stops the run then, and a pause for another reason is
// `REASON=` alone.
#[must_use]
pub fn pause_with(cwd: &Path, reason: &str, soft: Option<Env<'_>>, utc: &str) -> Reply {
    let p = match pool(cwd) {
        Ok(p) => p,
        Err(no) => return refused(format!("pool-pause: {no}\n")),
    };
    let (reason, soft_cap) = if let Some(env) = soft {
        match soft_cap(reason, env) {
            Ok(both) => both,
            Err(no) => return refused(format!("pool-pause: {no}\n")),
        }
    } else {
        (reason.trim().to_owned(), None)
    };
    if !karo_base::escape::enough(&reason) {
        return refused("pool-pause: a pause states why - make pool-pause REASON=\"<why the run is stopped, two words or more>\"\n".to_owned());
    }
    let lifts = soft_cap.as_ref().map_or(String::new(), |s| {
        format!(
            "; it lifts itself once the soft cap is above {}% or the week resets",
            karo_base::soft_cap::pct(s.usage)
        )
    });
    let z = pool_hold::Pause {
        reason,
        utc: utc.to_owned(),
        soft_cap,
    };
    if let Err(e) = pool_hold::pause_as(&p.common, &z) {
        return reply(String::new(), format!("pool-pause: not written - {e}\n"), 1);
    }
    reply(
        format!("pool-pause: the pool is PAUSED - the pool-idle Stop names no handout (its wake rules still hold) and each task make task-add files is held as it is filed, until make pool-resume{lifts}\n"),
        String::new(),
        0,
    )
}

// The soft cap's pause's reason (`reason` where given) and record, from the session's reading under `env`.
fn soft_cap(
    reason: &str,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<(String, Option<karo_base::soft_cap::SoftCap>), String> {
    let sid = env("CLAUDE_CODE_SESSION_ID").unwrap_or_default();
    #[expect(
        clippy::cast_precision_loss,
        reason = "epoch seconds as the hook's float clock"
    )]
    let now = crate::now_secs() as f64;
    let reading = karo_base::soft_cap::cap_dir(env)
        .filter(|_| !sid.is_empty())
        .and_then(|dir| Some((karo_base::soft_cap::reading(&dir, &sid, now)?, dir)));
    let Some((r, dir)) = reading else {
        return Err("SOFT_CAP=1 reads this session's usage, and it has no live reading (CLAUDE_CODE_SESSION_ID's latest-<session>.json under ~/.claude/usage-cap, its week not reset) - make pool-pause REASON=\"<why>\" pauses it without".to_owned());
    };
    let cap = karo_base::soft_cap::cap_in_force(&dir, &r.account);
    if r.usage < cap {
        return Err(format!(
            "SOFT_CAP=1, but the weekly soft cap ({}) is not reached: the 7-day figure is {}% - make pool-pause REASON=\"<why>\" pauses for another reason",
            karo_base::soft_cap::cap_said(cap),
            karo_base::soft_cap::pct(r.usage)
        ));
    }
    let told = if reason.trim().is_empty() {
        soft_cap_reason(&r, cap)
    } else {
        reason.trim().to_owned()
    };
    Ok((
        told,
        Some(karo_base::soft_cap::SoftCap {
            account: r.account,
            usage: r.usage,
            cap,
            resets: r.resets,
        }),
    ))
}

// The reason a soft cap's pause states where none is given: the cap, the reading's figure and account, and how it lifts. `make
// pool-pause SOFT_CAP=1` and the lane runner's own pause at the cap both say it.
#[must_use]
pub fn soft_cap_reason(r: &karo_base::soft_cap::Reading, cap: f64) -> String {
    let who = if r.name.is_empty() {
        "this account".to_owned()
    } else {
        format!("{}'s account", r.name)
    };
    format!(
        "the weekly soft cap ({}%) is reached at {}% on {who}; it lifts itself once the week resets or the cap is raised above {}% (python3 ~/.claude/hooks/usage_cap.py cap <N>)",
        karo_base::soft_cap::pct(cap),
        karo_base::soft_cap::pct(r.usage),
        karo_base::soft_cap::pct(r.usage)
    )
}

// `karo-gate pool-resume` from `cwd`: the pause lifted; the tasks filed under it, named, go back to the ranking. A
// run list standing is ended too, so that the pool returns to the scheduling policy.
#[must_use]
pub fn resume(cwd: &Path) -> Reply {
    let p = match pool(cwd) {
        Ok(p) => p,
        Err(no) => return refused(format!("pool-resume: {no}\n")),
    };
    // a run list ended by the resume, said before the pause's lines
    let ended = match pool_hold::run::clear(&p.common) {
        Err(e) => {
            return reply(
                String::new(),
                format!("pool-resume: not written - {e}\n"),
                1,
            )
        }
        Ok(None) => String::new(),
        Ok(Some(r)) => run::ended("pool-resume", &p.common, &r),
    };
    let mut said = resume_pause(&p.common);
    if !ended.is_empty()
        && said
            .stdout
            .starts_with("pool-resume: the pool is not paused")
    {
        said.stdout.clear();
    }
    said.stdout.insert_str(0, &ended);
    said
}

// The pause under `common` lifted, said ([`resume`]'s pause half).
fn resume_pause(common: &Path) -> Reply {
    match pool_hold::resume(common) {
        Err(e) => reply(
            String::new(),
            format!("pool-resume: not written - {e}\n"),
            1,
        ),
        Ok(None) => reply(
            "pool-resume: the pool is not paused - nothing to resume\n".to_owned(),
            String::new(),
            0,
        ),
        Ok(Some(z)) => {
            let filed = back(common, pool_hold::on::PAUSE);
            let mut out = format!(
                "pool-resume: the pause since {} lifted ({})\n",
                z.utc, z.reason
            );
            if !filed.is_empty() {
                let _ = writeln!(
                    out,
                    "pool-resume: {} filed under it, back in the ranking",
                    filed.join(", ")
                );
            }
            reply(out, String::new(), 0)
        }
    }
}

// The tasks held under `common` on `word`, which has just ended, and so held no more.
fn back(common: &Path, word: &str) -> Vec<String> {
    let held = pool_hold::read(common);
    pool_hold::recorded(common)
        .into_iter()
        .filter(|h| h.on.iter().any(|w| w == word) && !held.contains(h))
        .map(|h| h.name)
        .collect()
}

// a whole category held, and the open tasks counted with what waits by category
pub mod category;
// the work the GM designates while usage is short
pub mod designate;
// the holds past their end, said by make builder-next
pub(crate) mod ended;
// the tree a task just held still holds, and how its builder is stopped
mod in_tree;
pub mod on;
// the run list, `make pool-run`
pub mod run;

#[cfg(test)]
use karo_gate_task_tree::go::go;
#[cfg(test)]
mod tests;
