//! `l7r-gate lane tiers` (`make tiers`; feature 461 T130, plan D19): the knobs of the three branches shown, and one SET - the one
//! place a knob changes. The record and its reader are `l7r_shared::tiers` (the clone's `dev/switches.json`, read by every tree,
//! the guard's Stop rule too); this is the command over it, in the lane's crate because a set also writes a `knob` line on the
//! lane's log (data-model.md's row: `knob`, `from`, `to`, `why`, `who`), so every count can be cut at the change (plan D23).
//!
//! A SET IS REFUSED OUTSIDE THE CLONE: it writes the clone's file and `make tiers` commits it there, and a commit made in a pool
//! tree or the lane's tree would record that tree's copy, which no reader reads. `staged` and `develop` are set like any value
//! and said to be unbuilt (`l7r_shared::tiers::unbuilt` at each reader that refuses them) until 461 T133 and T134 land.

use std::path::Path;

use l7r_gate_core::Reply;
use l7r_shared::tiers::{self, By};
use serde_json::json;

use crate::lane::git;
use crate::log;

fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

/// `make tiers`: the record's knobs as the clone under `common` holds them.
#[must_use]
pub fn show(common: &Path) -> Reply {
    let shown = tiers::describe(&tiers::clone_of(common));
    reply(format!("{shown}\n"), String::new(), 0)
}

/// What a value that is readable and not yet built costs while it stands, said at the set.
fn unbuilt(knob: &str, to: &str) -> &'static str {
    match (knob, to) {
        (tiers::HAND_IN_BASE, "staged") => "tiers: note - the staged hand-in is not built yet (461 T133): make builder-done refuses while hand-in-base is staged\n",
        (tiers::START_BASE, "develop") => "tiers: note - the develop start is not built yet (461 T134): make builder-tree refuses while start-base is develop\n",
        _ => "",
    }
}

/// `make tiers SET=<knob>=<value> REASON="<why>"`, run from `cwd` at `now`: the clone's record written, the `knob` line appended
/// to the lane's log, the change and the record said. Exit 2 where nothing was written (a tree that is not the clone, a pair
/// that is none, the record's own refusals); 1 where the record was written and the log's line was not.
#[must_use]
pub fn set(common: &Path, cwd: &Path, pair: &str, why: &str, now: &str) -> Reply {
    let refused = |why: String| {
        reply(
            String::new(),
            format!("tiers: refused - nothing written: {why}\n"),
            2,
        )
    };
    let clone = tiers::clone_of(common);
    let top = git(cwd, &["rev-parse", "--show-toplevel"]).unwrap_or_default();
    if Path::new(top.trim()) != clone {
        return refused(format!("a knob is set in the clone, whose dev/switches.json every tree reads and where make tiers commits it, and this tree is {} - run it in {}", top.trim(), clone.display()));
    }
    let Some((knob, to)) = pair.split_once('=') else {
        return refused(format!("SET={pair} names no value - make tiers SET=<knob>=<value> REASON=\"<why>\" (make tiers lists the knobs)"));
    };
    let name = git(cwd, &["config", "user.name"]).unwrap_or_default();
    let user = Some(name.trim())
        .filter(|w| !w.is_empty())
        .unwrap_or("unknown");
    let by = By {
        why,
        who: user,
        utc: now,
    };
    let done = match tiers::set(&clone, knob, to, by) {
        Ok(done) => done,
        Err(why) => return refused(why),
    };
    let line = json!({"knob": done.knob, "from": done.from, "to": done.to, "why": why.trim(), "who": user});
    let said = format!(
        "tiers: {} {} -> {}\n{}{}\n",
        done.knob,
        done.from,
        done.to,
        unbuilt(done.knob, &done.to),
        tiers::describe(&clone)
    );
    match log::append(common, now, "knob", &line) {
        Ok(()) => reply(said, String::new(), 0),
        Err(e) => reply(said, format!("tiers: the record is written and the lane's log has no knob line for it (a count cut at the change will miss it): {e}\n"), 1),
    }
}

#[cfg(test)]
mod tests;
