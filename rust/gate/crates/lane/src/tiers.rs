//! `l7r-gate lane tiers` (`make tiers`; feature 461 T130, plan D19): the knobs of the three branches shown, and one SET - the one
//! place a knob changes. The record and its reader are `l7r_shared::tiers` (the clone's `docs/settings/switches.json`, read by every tree,
//! the guard's Stop rule too); this is the command over it, in the lane's crate because a set also writes a `knob` line on the
//! lane's log (data-model.md's row: `knob`, `from`, `to`, `why`, `who`), so every count can be cut at the change (plan D23).
//!
//! A SET IS REFUSED OUTSIDE THE CLONE: it writes the clone's file and `make tiers` commits it there, and a commit made in a pool
//! tree or the lane's tree would record that tree's copy, which no reader reads. `staged` and `develop` are set like any value,
//! both built (461 T133, T134) - the set's note that `staged` was not yet built went when T133 landed (464 T05) - and `develop`
//! refused at the set beside `hand-in-base` origin (`l7r_shared::tiers::set`).
//!
//! THE SWITCH (464 T05, 461 plan D24) is `switch.rs`: `make tiers-staged` and `make tiers-origin`, the two bases set together.

use std::path::Path;

use l7r_gate_core::Reply;
use l7r_shared::layout::Layout;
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
    let shown = tiers::describe(&Layout::from_common(common).switch_home());
    reply(format!("{shown}\n"), String::new(), 0)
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
    let clone = match in_clone(common, cwd) {
        Ok(clone) => clone,
        Err(why) => return refused(why),
    };
    let Some((knob, to)) = pair.split_once('=') else {
        return refused(format!("SET={pair} names no value - make tiers SET=<knob>=<value> REASON=\"<why>\" (make tiers lists the knobs)"));
    };
    let user = user(cwd);
    let by = By {
        why,
        who: &user,
        utc: now,
    };
    let done = match tiers::set(&clone, knob, to, by) {
        Ok(done) => done,
        Err(why) => return refused(why),
    };
    let said = format!("{}{}\n", changed(&done), tiers::describe(&clone));
    match logged(common, now, &done, by) {
        Ok(()) => reply(said, String::new(), 0),
        Err(e) => reply(said, e, 1),
    }
}

/// The clone of `common` - the layout resolver's switch home (463 T053): today the clone, in the develop branch layout the
/// coordinator's tree - where `cwd` is that tree; else why a knob is not set from there. A failed git ask reads as no tree.
pub(crate) fn in_clone(common: &Path, cwd: &Path) -> Result<std::path::PathBuf, String> {
    let clone = Layout::from_common(common).switch_home();
    // a git that failed is said as that, never as a tree named "" (463 T96)
    let Some(top) = git(cwd, &["rev-parse", "--show-toplevel"]) else {
        return Err(format!(
            "a knob is set in the coordinator's tree, whose docs/settings/switches.json every tree reads and where make tiers commits it, and git could not name the tree {} is in (git rev-parse --show-toplevel failed) - run it in {}",
            cwd.display(),
            clone.display()
        ));
    };
    if Path::new(top.trim()) != clone {
        return Err(format!("a knob is set in the coordinator's tree, whose docs/settings/switches.json every tree reads and where make tiers commits it, and this tree is {} - run it in {}", top.trim(), clone.display()));
    }
    Ok(clone)
}

/// Who sets a knob: `cwd`'s git `user.name`, `unknown` where none is set.
pub(crate) fn user(cwd: &Path) -> String {
    let name = git(cwd, &["config", "user.name"]).unwrap_or_default();
    Some(name.trim())
        .filter(|w| !w.is_empty())
        .unwrap_or("unknown")
        .to_owned()
}

/// A change's first line, as every set says it.
pub(crate) fn changed(done: &tiers::Change) -> String {
    format!("tiers: {} {} -> {}\n", done.knob, done.from, done.to)
}

/// The change's `knob` line on the lane's log (data-model.md's row); `Err` is the line the reply's stderr says.
pub(crate) fn logged(common: &Path, now: &str, done: &tiers::Change, by: By) -> Result<(), String> {
    let line = json!({"knob": done.knob, "from": done.from, "to": done.to, "why": by.why.trim(), "who": by.who});
    log::append(common, now, "knob", &line).map_err(|e| format!("tiers: the record is written and the lane's log has no knob line for {} (a count cut at the change will miss it): {e}\n", done.knob))
}

pub mod switch;

#[cfg(test)]
mod tests;
