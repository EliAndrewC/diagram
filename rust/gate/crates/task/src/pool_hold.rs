// `l7r-gate pool-hold` - `make pool-hold TASKS="<F> T<n> [T<n> ...] [<F> T<n> ...]" REASON="<why>"`, `make pool-hold CLEAR=1 [TASKS=...]` and a bare `make
// pool-hold` that lists the hold (468 T130): the picks the session holds for the GM's go, recorded once in the git common directory
// (`l7r_lane::pool_hold`), which the scheduling policy passes over - `make builder-next` and the pool-idle Stop - until they are
// lifted here or a builder's tree is taken for one ([`go`], the GM's go acted on). WHY: the pool-idle Stop asked the same
// `POOL_IDLE_OK` line at every freed tree while 468 T108 waited on the GM's go (2026-12-03 ~11:10Z).

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::Reply;
use l7r_lane::pool_hold;

use crate::builder_brief::run_held;
use crate::builder_tree::{feature_key, pool, refused};
use crate::reply;

// `l7r-gate pool-hold` from `cwd`, its words read from `POOL_HOLD_TASKS`, `POOL_HOLD_REASON`, `POOL_HOLD_CLEAR` and
// `POOL_HOLD_FILINGS` (the Makefile's `TASKS=`, `REASON=`, `CLEAR=` and `FILINGS=`, the last [`filings`]).
#[must_use]
pub fn cli(cwd: &Path) -> Reply {
    cli_with(cwd, &|k: &str| {
        std::env::var(format!("POOL_HOLD_{k}")).unwrap_or_default()
    })
}

// [`cli`] reading its words from `var` (`TASKS`, `REASON`, `CLEAR`, `FILINGS`: a test's own, never the process's).
fn cli_with(cwd: &Path, var: &dyn Fn(&str) -> String) -> Reply {
    let word = var("FILINGS");
    if !word.trim().is_empty() {
        return filings(
            cwd,
            &word,
            &var("REASON"),
            &l7r_gate_core::record::repo::utc_now(),
        );
    }
    run(
        cwd,
        &var("TASKS"),
        &var("REASON"),
        !var("CLEAR").is_empty(),
        &l7r_gate_core::record::repo::utc_now(),
    )
}

// The verb over the clone of `cwd`: a hold set, lifted or listed (the module's doc).
#[must_use]
pub fn run(cwd: &Path, tasks: &str, reason: &str, clear: bool, utc: &str) -> Reply {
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
        let mut lifted = pool_hold::clear(&p.common, &names);
        // PROCESS: BUILDER_SCHEDULING_POLICY.pass_kept
        // 470 T158: a SCHED_OK's pass (l7r_queue::sched_pass, its own record) ends here too
        lifted.extend(
            l7r_queue::sched_pass::clear(&p.common, &names)
                .into_iter()
                .map(|n| format!("{n} (a SCHED_OK's pass)")),
        );
        let said = if lifted.is_empty() {
            "pool-hold: nothing lifted - no such task is held\n".to_owned()
        } else {
            format!(
                "pool-hold: lifted {} - the scheduling policy offers it again\n",
                lifted.join(", ")
            )
        };
        return reply(said, String::new(), 0);
    }
    if names.is_empty() {
        let held = pool_hold::read(&p.common);
        let mut out = String::new();
        if let Some(z) = pool_hold::paused(&p.common) {
            let _ = writeln!(
                out,
                "pool-hold: the pool is PAUSED since {} - {} (make pool-resume ends it)",
                z.utc, z.reason
            );
        }
        if let Some(f) = pool_hold::filings(&p.common) {
            let _ = writeln!(
                out,
                "pool-hold: FILINGS=on since {} - {} (make pool-hold FILINGS=off ends it)",
                f.utc, f.reason
            );
        }
        for h in &held {
            // 470 T151: a hold is make pool-hold's alone, no SCHED_OK's remembered pick (468 T163 retired)
            let _ = writeln!(
                out,
                "pool-hold: {} held since {} - {}",
                h.name, h.utc, h.reason
            );
        }
        // 470 T158: the picks a SCHED_OK passed over, kept apart from the hold and said as no hold
        for s in l7r_queue::sched_pass::read(&p.common) {
            let _ = writeln!(
                out,
                "pool-hold: {} set aside by a SCHED_OK since {} until the pick changes or it lapses at its bound, no hold - {}",
                s.name, s.utc, s.line
            );
        }
        if held.is_empty() {
            out.push_str("pool-hold: nothing held\n");
        }
        return reply(out, String::new(), 0);
    }
    if !l7r_base::escape::enough(reason.trim()) {
        return refused("pool-hold: a hold states why - make pool-hold TASKS=\"<F> T<n> [T<n> ...] [<F> T<n> ...]\" REASON=\"<why it waits, two words or more>\"\n".to_owned());
    }
    // 494 T49: after any brief of the task under way, whose handout lifts the task's hold ([`go`]); a brief that outlasts the wait
    // leaves the hold written all the same, for the builder's end to read
    let _turns: Vec<_> = names
        .iter()
        .map(|n| {
            let (key, id) = n.split_once(' ').unwrap_or(("repair", n));
            run_held::turn(
                &p.common,
                Path::new("/proc"),
                (key, &[id.to_owned()]),
                (run_held::HOLDS, run_held::TURN_WAIT_S),
            )
        })
        .collect();
    if let Err(e) = pool_hold::set(&p.common, &names, reason.trim(), utc) {
        return reply(String::new(), format!("pool-hold: not written - {e}\n"), 1);
    }
    reply(
        format!(
            "pool-hold: held {} - the scheduling policy passes it over (make builder-next, the pool-idle Stop) until make pool-hold CLEAR=1 or a builder's tree is taken for it\n{}",
            names.join(", "),
            in_tree::said(&p, &names)
        ),
        String::new(),
        0,
    )
}

// THE HOLD ON FILING (468 T146, `l7r_lane::pool_hold::filings_on`): `make pool-hold FILINGS=on REASON="<why>"` holds each task
// `make task-add` files as it is filed while handouts run, until `FILINGS=off`; refused without a reason of two words or more, or a
// word neither `on` nor `off`.
#[must_use]
pub fn filings(cwd: &Path, word: &str, reason: &str, utc: &str) -> Reply {
    let p = match pool(cwd) {
        Ok(p) => p,
        Err(no) => return refused(format!("pool-hold: {no}\n")),
    };
    match word.trim() {
        "on" => {
            if !l7r_base::escape::enough(reason.trim()) {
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
                    "pool-hold: the hold on filing since {} lifted ({}); the tasks it held stay held - make pool-hold lists them\n",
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

// `l7r-gate pool-pause` from `cwd` (468 T140): `make pool-pause REASON="<why>"`, its reason read from `POOL_PAUSE_REASON`;
// `SOFT_CAP=1` (`POOL_PAUSE_SOFT_CAP`, 477 T401) the weekly soft cap's pause, read from the session's own usage reading.
#[must_use]
pub fn pause_cli(cwd: &Path) -> Reply {
    let env = |k: &str| std::env::var(k).ok();
    let soft = !env("POOL_PAUSE_SOFT_CAP").unwrap_or_default().is_empty();
    pause_with(
        cwd,
        &env("POOL_PAUSE_REASON").unwrap_or_default(),
        soft.then_some(&env as Env),
        &l7r_gate_core::record::repo::utc_now(),
    )
}

// THE POOL PAUSED (468 T140, `l7r_lane::pool_hold::pause`): the pool-idle Stop names no handout (its wake rules still hold, 477
// T400) and each task filed is held as it is filed, until `make pool-resume`; refused without a reason of two words or more.
#[must_use]
pub fn pause(cwd: &Path, reason: &str, utc: &str) -> Reply {
    pause_with(cwd, reason, None, utc)
}

// The environment's reader [`pause_with`] takes for a soft cap's pause.
type Env<'a> = &'a dyn Fn(&str) -> Option<String>;

// [`pause`], or with `soft` the weekly soft cap's pause (477 T401, `l7r_base::soft_cap`): the session's reading
// (`CLAUDE_CODE_SESSION_ID`'s `latest-<session>.json` under `USAGE_CAP_DIR` or the home's, read by `soft`) and its account's cap
// recorded with it, so the pause lifts itself once that cap is above the figure; its reason, where none is given, says so. Refused
// where the session has no live reading, or its figure is under the cap (no soft cap stops the run: a pause for another reason is
// `REASON=` alone).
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
    if !l7r_base::escape::enough(&reason) {
        return refused("pool-pause: a pause states why - make pool-pause REASON=\"<why the run is stopped, two words or more>\"\n".to_owned());
    }
    let lifts = soft_cap.as_ref().map_or(String::new(), |s| {
        format!(
            "; it lifts itself once the soft cap is above {}%",
            l7r_base::soft_cap::pct(s.usage)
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

// The soft cap's pause's reason (`reason` where given) and record, from the session's reading under `env` (477 T401).
fn soft_cap(
    reason: &str,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<(String, Option<l7r_base::soft_cap::SoftCap>), String> {
    let sid = env("CLAUDE_CODE_SESSION_ID").unwrap_or_default();
    #[expect(
        clippy::cast_precision_loss,
        reason = "epoch seconds as the hook's float clock"
    )]
    let now = crate::now_secs() as f64;
    let reading = l7r_base::soft_cap::cap_dir(env)
        .filter(|_| !sid.is_empty())
        .and_then(|dir| Some((l7r_base::soft_cap::reading(&dir, &sid, now)?, dir)));
    let Some((r, dir)) = reading else {
        return Err("SOFT_CAP=1 reads this session's usage, and it has no live reading (CLAUDE_CODE_SESSION_ID's latest-<session>.json under ~/.claude/usage-cap, its week not reset) - make pool-pause REASON=\"<why>\" pauses it without".to_owned());
    };
    let cap = l7r_base::soft_cap::cap_in_force(&dir, &r.account);
    if r.usage < cap {
        return Err(format!(
            "SOFT_CAP=1, but the weekly soft cap ({}%) is not reached: the 7-day figure is {}% - make pool-pause REASON=\"<why>\" pauses for another reason",
            l7r_base::soft_cap::pct(cap),
            l7r_base::soft_cap::pct(r.usage)
        ));
    }
    let told = if reason.trim().is_empty() {
        soft_cap_reason(&r, cap)
    } else {
        reason.trim().to_owned()
    };
    Ok((
        told,
        Some(l7r_base::soft_cap::SoftCap {
            account: r.account,
            usage: r.usage,
            cap,
        }),
    ))
}

// The reason a soft cap's pause states where none is given (477 T401): the cap, the reading's figure and account, and how it lifts -
// `make pool-pause SOFT_CAP=1`'s and the lane runner's own pause at the cap alike (499 T10).
#[must_use]
pub fn soft_cap_reason(r: &l7r_base::soft_cap::Reading, cap: f64) -> String {
    let who = if r.name.is_empty() {
        "this account".to_owned()
    } else {
        format!("{}'s account", r.name)
    };
    format!(
        "the weekly soft cap ({}%) is reached at {}% on {who}; it lifts itself once the cap is raised above {}% (python3 ~/.claude/hooks/usage_cap.py cap <N>)",
        l7r_base::soft_cap::pct(cap),
        l7r_base::soft_cap::pct(r.usage),
        l7r_base::soft_cap::pct(r.usage)
    )
}

// `l7r-gate pool-resume` from `cwd` (468 T140): the pause lifted; the tasks filed under it stay held, listed with the command that
// lifts them. A run list standing is ended too (477 T344): the pool returns to the scheduling policy.
#[must_use]
pub fn resume(cwd: &Path) -> Reply {
    let p = match pool(cwd) {
        Ok(p) => p,
        Err(no) => return refused(format!("pool-resume: {no}\n")),
    };
    // 477 T344: a run list ended by the resume, said before the pause's lines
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
            let filed: Vec<String> = pool_hold::read(common)
                .into_iter()
                .filter(|h| h.reason.starts_with(pool_hold::FILED))
                .map(|h| h.name)
                .collect();
            let mut out = format!(
                "pool-resume: the pause since {} lifted ({})\n",
                z.utc, z.reason
            );
            if !filed.is_empty() {
                let _ = writeln!(out, "pool-resume: {} filed under it, still held for the GM's go - make pool-hold CLEAR=1 TASKS=\"{}\" lifts them", filed.join(", "), filed.join(" "));
            }
            reply(out, String::new(), 0)
        }
    }
}

// 494 T76: the tree a task just held still holds, and how its builder is stopped
mod in_tree;
// 477 T344: the run list, `make pool-run`
pub mod run;

// THE GM'S GO ACTED ON: `tasks` of `feature` taken into a builder's tree are lifted from the hold under `common`; the line saying
// so, empty where none was held.
#[must_use]
pub fn go(common: &Path, tasks: &[String], feature: &str) -> String {
    let key = feature_key(feature);
    let names: Vec<String> = tasks.iter().map(|t| format!("{key} {t}")).collect();
    let held = pool_hold::read(common);
    let ours: Vec<String> = names
        .into_iter()
        .filter(|n| pool_hold::holding(&held, n).is_some())
        .collect();
    if ours.is_empty() {
        return String::new();
    }
    let lifted = pool_hold::clear(common, &ours);
    format!(
        "builder-tree: {} lifted from make pool-hold's hold - taken, its go given\n",
        lifted.join(", ")
    )
}

#[cfg(test)]
mod tests;
