// `make repair-moot R=<id> REASON=` on a round arbiter's repair CITED BY A COMMIT: a repair whose ruling asks work of the change, which
// [`super::moot`] otherwise refuses, closed where a commit on `staging` or `origin/main` since its filing names the repair and cites a
// ruling that answers it.
//
// It exists because the session may apply a repair's work onto `staging` itself, on the arbiter's word, when the builder's tree cannot
// hand it in. The commit then says so in its message, and nothing else does: without this the repair stays open and the correctness
// tier waits on it until the arbiter is asked once more.
//
// WHAT IT ASKS is a test of words and not a reading, as `ruled.rs`'s is: a commit of `origin/main`, then of `staging`, newer than the
// repair's filing (`git log --since`), whose message
// 1. names the repair as a whole word (`r576`, never inside `r5760`; [`names_batch`]), and
// 2. cites an `ask:<trigger>` whose row in a `specs/open/features/*/arbiter.jsonl` of the coordinator's tree, where the arbiter records, holds a
//    `continue` or `accept` ruling ([`CLOSES`]). A commit citing a process fault, a trigger no row records or one not yet ruled
//    answers nothing.
// The ruling cited need not be the one the repair was filed on, since a later ruling may route its work. The moot line is
// [`super::moot`]'s, with `on_main` empty, `cited_by` the commit, `on` the branch it stands on and `ruling` the trigger.

use std::path::Path;

use l7r_gate_core::Reply;
use l7r_queue::builder_queue::repairs::Repair;
use serde_json::json;

use super::{append, git, handed, MAIN, ON_MAIN, ON_STAGING, STAGING};
use crate::moot::ruled::CLOSES;
use crate::ruling::{names_batch, roots, ruling};

// One commit citing a ruling that answers a repair: the commit, the branch it stands on, and the trigger it cites.
pub(super) struct Cited {
    pub sha: String,
    pub on: &'static str,
    pub trigger: String,
}

// Each `ask:<trigger>` `message` cites, its trailing punctuation left off.
fn triggers(message: &str) -> Vec<String> {
    message
        .split_whitespace()
        .filter_map(|w| w.find("ask:").map(|i| &w[i..]))
        .map(|w| {
            w.trim_end_matches(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_'))
                .to_owned()
        })
        .filter(|t| t.len() > "ask:".len())
        .collect()
}

// PROCESS: REPAIR_CLOSED_WITHOUT_BUILD.ruled_work_done
// The newest commit of `origin/main`, else of `staging`, since `filed` that names `r` and cites a closing ruling.
pub(super) fn find(common: &Path, r: &Repair, filed: &str) -> Option<Cited> {
    let coordinator = l7r_base::layout::Layout::from_common(common).coordinator();
    let roots = roots(common, &coordinator);
    let since = format!("--since={filed}");
    for (base, on) in [(MAIN, ON_MAIN), (STAGING, ON_STAGING)] {
        let log = git(common, &["log", &since, "--format=%H%x1f%B%x1e", base]).unwrap_or_default();
        for entry in log.split('\x1e') {
            let Some((sha, message)) = entry.trim().split_once('\x1f') else {
                continue;
            };
            if !names_batch(message, &r.id) {
                continue;
            }
            let closes = |t: &String| {
                ruling(&roots, t).is_some_and(|row| {
                    CLOSES.contains(&row["ruling"].as_str().unwrap_or_default().trim())
                })
            };
            if let Some(trigger) = triggers(message).into_iter().find(closes) {
                return Some(Cited {
                    sha: sha.to_owned(),
                    on,
                    trigger,
                });
            }
        }
    }
    None
}

// The repair `r` answered moot on `reason` at `now` by the commit and the ruling in `c`, its moot line written: the verb's reply.
pub(super) fn moot(common: &Path, r: &Repair, c: &Cited, reason: &str, now: &str) -> Reply {
    let tasks = handed(common, r);
    let line = json!({"utc": now, "event": l7r_lane::lane_log::MOOT, "repair_of": r.id, "moot": reason, "detail": format!("{} {}", r.key, r.tasks.join(",")), "changes": r.changes, "on_main": [], "cited_by": c.sha, "on": c.on, "ruling": c.trigger, "handed": tasks});
    let file = match append(common, &line) {
        Ok(f) => f,
        Err(e) => return super::refuse(e, 1),
    };
    let ticks = if tasks.is_empty() {
        String::new()
    } else {
        format!(" - make tick now takes its tasks: {}", tasks.join("; "))
    };
    Reply {
        stdout: format!(
            "repair-moot: {} answered moot (cited by {} on {}, the round arbiter's ruling {}), a moot line of {}{ticks}\n",
            r.id,
            super::short(&c.sha),
            c.on,
            c.trigger,
            file.display()
        ),
        stderr: String::new(),
        code: 0,
    }
}

#[cfg(test)]
mod tests;
