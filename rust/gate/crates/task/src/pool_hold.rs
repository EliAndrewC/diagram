//! `l7r-gate pool-hold` - `make pool-hold TASKS="<F> T<n> [T<n> ...] [<F> T<n> ...]" REASON="<why>"`, `make pool-hold CLEAR=1 [TASKS=...]` and a bare `make
//! pool-hold` that lists the hold (468 T130): the picks the session holds for the GM's go, recorded once in the git common directory
//! (`l7r_shared::pool_hold`), which the scheduling policy passes over - `make builder-next` and the pool-idle Stop - until they are
//! lifted here or a builder's tree is taken for one ([`go`], the GM's go acted on). WHY: the pool-idle Stop asked the same
//! `POOL_IDLE_OK` line at every freed tree while 468 T108 waited on the GM's go (2026-12-03 ~11:10Z).

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::Reply;
use l7r_shared::pool_hold;

use crate::builder_tree::{feature_key, pool, refused};
use crate::reply;

/// `l7r-gate pool-hold` from `cwd`, its words read from `POOL_HOLD_TASKS`, `POOL_HOLD_REASON` and `POOL_HOLD_CLEAR` (the Makefile's
/// `TASKS=`, `REASON=` and `CLEAR=`).
#[must_use]
pub fn cli(cwd: &Path) -> Reply {
    let var = |k: &str| std::env::var(format!("POOL_HOLD_{k}")).unwrap_or_default();
    run(
        cwd,
        &var("TASKS"),
        &var("REASON"),
        !var("CLEAR").is_empty(),
        &l7r_gate_core::record::repo::utc_now(),
    )
}

/// The verb over the clone of `cwd`: a hold set, lifted or listed (the module's doc).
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
        let lifted = pool_hold::clear(&p.common, &names);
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
        for h in &held {
            let _ = writeln!(
                out,
                "pool-hold: {} held since {} - {}",
                h.name, h.utc, h.reason
            );
        }
        if held.is_empty() {
            out.push_str("pool-hold: nothing held\n");
        }
        return reply(out, String::new(), 0);
    }
    if !l7r_shared::escape::enough(reason.trim()) {
        return refused("pool-hold: a hold states why - make pool-hold TASKS=\"<F> T<n> [T<n> ...] [<F> T<n> ...]\" REASON=\"<why it waits, two words or more>\"\n".to_owned());
    }
    if let Err(e) = pool_hold::set(&p.common, &names, reason.trim(), utc) {
        return reply(String::new(), format!("pool-hold: not written - {e}\n"), 1);
    }
    reply(
        format!(
            "pool-hold: held {} - the scheduling policy passes it over (make builder-next, the pool-idle Stop) until make pool-hold CLEAR=1 or a builder's tree is taken for it\n",
            names.join(", ")
        ),
        String::new(),
        0,
    )
}

/// `l7r-gate pool-pause` from `cwd` (468 T140): `make pool-pause REASON="<why>"`, its reason read from `POOL_PAUSE_REASON`.
#[must_use]
pub fn pause_cli(cwd: &Path) -> Reply {
    pause(
        cwd,
        &std::env::var("POOL_PAUSE_REASON").unwrap_or_default(),
        &l7r_gate_core::record::repo::utc_now(),
    )
}

/// THE POOL PAUSED (468 T140, `l7r_shared::pool_hold::pause`): the pool-idle Stop says nothing and each task filed is held as it is
/// filed, until `make pool-resume`; refused without a reason of two words or more.
#[must_use]
pub fn pause(cwd: &Path, reason: &str, utc: &str) -> Reply {
    let p = match pool(cwd) {
        Ok(p) => p,
        Err(no) => return refused(format!("pool-pause: {no}\n")),
    };
    if !l7r_shared::escape::enough(reason.trim()) {
        return refused("pool-pause: a pause states why - make pool-pause REASON=\"<why the run is stopped, two words or more>\"\n".to_owned());
    }
    if let Err(e) = pool_hold::pause(&p.common, reason.trim(), utc) {
        return reply(String::new(), format!("pool-pause: not written - {e}\n"), 1);
    }
    reply(
        "pool-pause: the pool is PAUSED - the pool-idle Stop says nothing and each task make task-add files is held as it is filed, until make pool-resume\n".to_owned(),
        String::new(),
        0,
    )
}

/// `l7r-gate pool-resume` from `cwd` (468 T140): the pause lifted; the tasks filed under it stay held, listed with the command that
/// lifts them.
#[must_use]
pub fn resume(cwd: &Path) -> Reply {
    let p = match pool(cwd) {
        Ok(p) => p,
        Err(no) => return refused(format!("pool-resume: {no}\n")),
    };
    match pool_hold::resume(&p.common) {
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
            let filed: Vec<String> = pool_hold::read(&p.common)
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

/// THE GM'S GO ACTED ON: `tasks` of `feature` taken into a builder's tree are lifted from the hold under `common`; the line saying
/// so, empty where none was held.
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
