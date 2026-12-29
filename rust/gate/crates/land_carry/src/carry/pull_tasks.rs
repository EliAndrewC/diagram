// A `specs/open/features/*/tasks.md` merged by the carry's rules on the pulls of main: `karo-gate land --merge-tasks %O %A %B %P`, the merge driver that
// `.gitattributes` names `tasks` for every feature's tasks.md and that `scripts/sync-with-main.sh` defines on its own merges alone (of main
// and of `develop`). It takes `git merge-file --diff3` of the three sides and settles each conflict by the carry's tasks.md rules
// ([`super::keep_both`]): both sides' added task blocks are kept, and a block one side removed or ticked wins over the other's untouched or
// edited one ([`super::settled`]). An open box beside the other side's withdrawal of it is dropped ([`super::taken::withdrawn_once`]).
// Where a rule does not settle a hunk, nothing is written and the exit is 1, so the pull's fallback (`git merge-file`) leaves git's
// ordinary conflict. Any other merge in the clone (a carry's pick, a hand-in, a take of main) defines no `tasks` driver, and git merges the
// file as text.
//
// Every tick archives its task while the coordinator files new ones at the same end of the file, so without these rules such a pull
// stops in conflict, and its other files are left staged and read as somebody's uncommitted work.

use std::path::Path;

use karo_gate_core::Reply;

use super::{git, keep_both, taken, Kind};

// The driver's usage, as `scripts/sync-with-main.sh` names it.
pub const USAGE: &str = "usage: karo-gate land --merge-tasks <base> <ours> <theirs> <path>   (git's tasks driver for the pulls of main: merge.tasks.driver, 461 T240)";

// `karo-gate land --merge-tasks %O %A %B %P`: the merge written to `%A`, exit 0; exit 1, `%A` untouched, where a rule does not settle a
// hunk or a file cannot be read or written; exit 2 for a wrong call.
#[must_use]
pub fn driver(args: &[String]) -> Reply {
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
            // a withdrawn box stays withdrawn: the other side's open copy goes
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

// A side read for the withdrawn-box rule. `git merge-file` has read it already, so its error is a race no test makes, and it is said on
// the line that reads it.
fn side(f: &str) -> Result<String, String> {
    std::fs::read_to_string(f).map_err(|e| format!("cannot read {f}: {e}"))
}

#[cfg(test)]
mod tests;
