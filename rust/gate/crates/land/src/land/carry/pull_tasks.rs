//! A `specs/*/tasks.md` MERGED BY THE CARRY'S RULES ON THE PULLS OF MAIN (461 T240): `l7r-gate land --merge-tasks %O %A %B %P`, the
//! merge driver `.gitattributes` names `tasks` for every feature's tasks.md and `scripts/sync-with-main.sh` defines on its pulls
//! alone (sync-in's, take-tip's and the push's locked pull) - `git merge-file --diff3` of the three sides, each conflict settled by
//! the carry's tasks.md rules ([`super::keep_both`]: both sides' added task blocks kept, a block one side removed or ticked over the
//! other's untouched or edited one taken from the removal, [`super::settled`]; an open box beside the other side's withdrawal of it
//! dropped, [`super::taken::withdrawn_once`], 468 T72); where a rule does not settle a hunk, nothing is
//! written and exit 1, so the pull's fallback (`git merge-file`) leaves git's ordinary conflict, as before. Any other merge of the
//! clone (a carry's pick, a hand-in, take-main) names no `tasks` driver and git merges the file as text, as before.
//!
//! WHY: on 2026-11-30 (~08:25Z) the prompt hook's sync-in in the coordinator's clone stopped in conflict on 464's tasks.md - main's
//! tick commit 5918d55993 (the lane's tick of a hand-in landed by another route, 461 T235) archived T125 at the file's end, where the
//! clone had filed T126-T128 just after it (fc0eedd15d) - and left the merge's other files staged, read as the auto-tick's
//! uncommitted work; the session resolved it by hand (315824d64d), which these rules reproduce. Every tick archives its tasks while
//! the coordinator files new ones at the same end, so every such pull met it.

use std::path::Path;

use l7r_gate_core::Reply;

use super::{git, keep_both, taken, Kind};

/// The driver's usage, as `scripts/sync-with-main.sh` names it.
pub(in crate::land) const USAGE: &str = "usage: l7r-gate land --merge-tasks <base> <ours> <theirs> <path>   (git's tasks driver for the pulls of main: merge.tasks.driver, 461 T240)";

/// `l7r-gate land --merge-tasks %O %A %B %P`: the merge written to `%A`, exit 0; exit 1, `%A` untouched, where a rule does not
/// settle a hunk (the module's doc).
pub(in crate::land) fn driver(args: &[String]) -> Reply {
    let reply = |stderr: String, code| Reply {
        stdout: String::new(),
        stderr,
        code,
    };
    let [base, ours, theirs, path] = args else {
        return reply(format!("{USAGE}\n"), 2);
    };
    // git merge-file exits with the count of conflicts, or 255 on an error (a side it cannot read), whose empty output is no merge
    let args = ["merge-file", "-q", "-p", "--diff3", ours, base, theirs];
    let merged = git(Path::new("."), &args)
        .and_then(|(rc, m)| {
            if (0..=127).contains(&rc) {
                Ok(m)
            } else {
                Err(format!("git merge-file exited {rc}"))
            }
        })
        .and_then(|m| keep_both(&m, Kind::Tasks))
        .and_then(|m| {
            // a withdrawn box stays withdrawn (468 T72): the other side's open copy goes
            Ok(taken::withdrawn_once(&side(ours)?, &side(theirs)?, &m))
        });
    match merged {
        Ok(text) => match std::fs::write(ours, text) {
            Ok(()) => reply(String::new(), 0),
            Err(e) => reply(format!("land --merge-tasks: cannot write {ours}: {e}\n"), 1),
        },
        Err(why) => reply(
            format!("land --merge-tasks: {path} left to git's merge - {why}\n"),
            1,
        ),
    }
}

/// A side read for the withdrawn-box rule - read already by `git merge-file`, so its error is a race no test makes, said on the
/// line that reads it.
fn side(f: &str) -> Result<String, String> {
    std::fs::read_to_string(f).map_err(|e| format!("cannot read {f}: {e}"))
}

#[cfg(test)]
mod tests;
