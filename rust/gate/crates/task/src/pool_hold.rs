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
