// `make repair-moot R=<id> REASON=` on a round arbiter's repair CITED BY A COMMIT (477 T653, the arbiter's ask:r576-moot-after-apply):
// an arbiter's repair whose ruling asks work of the change, which [`super::moot`] refuses as one "no commit on main answers", closed
// where a commit on `staging` or `origin/main` since its filing NAMES THE REPAIR and CITES A RULING it answers.
//
// WHY: r576 (477 T620's re-land, ruled `continue: Put T620's change back ... and in the same change ...`) was built but could not
// hand in (477 T653's other half); the session applied its work onto `staging` on the arbiter's ruling ask:r576-land-from-ref, the
// commit f4f28d1ef5 saying so ("... (repair r576: ...) - applied from refs/l7r/hand-in/477-T620 by the round arbiter's rulings
// ask:r576-land-from-ref and ask:r576-apply-plan-conflict"). `make repair-moot R=r576` still refused it, the correctness tier frozen
// on it from 16:19Z to 18:05Z on 2026-12-16, until a further ruling ruled it moot (`RULING=`, `ruled.rs`).
//
// WHAT IT ASKS (a DECISION, a word test and not a reading, as `ruled.rs`'s is): a commit of `origin/main`, then of `staging`, newer
// than the repair's filing (`git log --since`), whose message
// 1. names the repair as a whole word (`r576`, never inside `r5760`; `end.rs`'s `names_batch`), and
// 2. cites an `ask:<trigger>` whose row in a `specs/*/arbiter.jsonl` - of the coordinator's tree, where the arbiter records - holds a
//    `continue` or `accept` ruling (`ruled.rs`'s `CLOSES`): a commit citing a process fault, a trigger no row records or one not
//    yet ruled answers nothing.
// The ruling the commit cites need not be the repair's own `attempt`: r576's was ask:lane-477-T620, and the commit answered it
// under later rulings that routed its work. The moot line is [`super::moot`]'s, `on_main` empty, `cited_by` the commit, `on` the
// branch it stands on and `ruling` the trigger.

use std::path::Path;

use l7r_gate_core::Reply;
use l7r_shared::builder_queue::repairs::Repair;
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

// The first commit of `origin/main`, then `staging`, since `filed` naming `r` and citing a closing ruling (the module's doc).
pub(super) fn find(common: &Path, r: &Repair, filed: &str) -> Option<Cited> {
    let coordinator = l7r_shared::layout::Layout::from_common(common).coordinator();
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

// The repair `r` answered moot on `reason` at `now` by the commit `c` cites, its moot line written: the verb's reply.
pub(super) fn moot(common: &Path, r: &Repair, c: &Cited, reason: &str, now: &str) -> Reply {
    let tasks = handed(common, r);
    let line = json!({"utc": now, "event": l7r_shared::lane_log::MOOT, "repair_of": r.id, "moot": reason, "detail": format!("{} {}", r.key, r.tasks.join(",")), "changes": r.changes, "on_main": [], "cited_by": c.sha, "on": c.on, "ruling": c.trigger, "handed": tasks});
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
