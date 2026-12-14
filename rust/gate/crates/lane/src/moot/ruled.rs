//! `make repair-moot R=<id> REASON= RULING=ask:<trigger>` (477 T532): a lane repair the ROUND ARBITER RULED MOOT closed on that
//! ruling, with no evidence of its own asked.
//!
//! WHY: r521, an integrate repair of ended lane-472 (fix-up ae4f3b8b1c, its carry onto staging stopped), stood on staging in substance
//! as 477 T520/T521's `repair()` in `spec_lint/plan_twice.rs` - the same rule and both tests in other code, so no patch-id matched.
//! [`super::moot`] refused it ("not on origin/main nor staging"), it was no ended batch's fix-up, and the runner kept re-briefing it
//! into tree b2, where its builder found nothing to build. The arbiter's ruling `ask:r521-moot` (2026-12-14) closed it "by hand as
//! moot on this ruling" and had no command to carry it out. A DECISION: the ruling is the evidence - whether code in another shape
//! carries a change's rule is a reading no patch-id makes, and the arbiter made it; the command checks only that the ruling is
//! there, is the repair's, and rules it moot.
//!
//! WHAT IT ASKS, each refused naming what is missing, nothing written:
//! 1. `RULING` an `ask:<trigger>`, `REASON` two words or more, `R` given (exit 2);
//! 2. the repair entry, open (`repairs::open`: ejected, unanswered, not superseded or landed);
//! 3. a row of `specs/*/arbiter.jsonl` with that trigger and a ruling, read in the tree the verb runs in and in the coordinator's tree
//!    (`crate::end`'s `roots` and `ruling`, as `make lane-end` reads one);
//! 4. its ruling `continue` or `accept` - a `process-fault` stops the work, it closes nothing;
//! 5. the ruling's own words (its `why` and `what`, never the question asked, which quotes `repair-moot`) name the repair as a whole name
//!    (`r521`, never in `r5210`) and the word `moot` standing alone (never `mooted`, nor in `repair-moot` or `ask:r521-moot`): a
//!    ruling on another question that only mentions the repair or the command closes nothing (a DECISION, a word test and not a
//!    reading: `ask:r521-moot` passes it; `ask:r359-unbriefable`, whose route `BY=` carries out, says `moot` only inside
//!    `repair-moot` and `mooted`, and does not).
//!
//! The moot line is [`super::moot`]'s, its evidence empty and `ruling` the trigger, so every reader of a moot line reads the repair
//! answered (`lane_log::mooted`, the queue's rule 2) and the reaper frees the builder still briefed on it.

use std::path::Path;

use l7r_gate_core::Reply;
use l7r_shared::builder_queue::repairs;
use serde_json::json;

use super::{append, handed, refuse};
use crate::end::{names_batch, roots, ruling};

const USAGE: &str = "repair-moot: make repair-moot R=<repair id, r<n>> REASON=\"<why it is moot, two words or more>\" RULING=ask:<the round arbiter's trigger>\n";

/// The ruling verdicts that let a repair close: a `process-fault` stops the work and answers nothing.
const CLOSES: [&str; 2] = ["continue", "accept"];

/// Whether `text` holds the word `moot`, any case, as a whole word (`moot`, `Moot.`; never `mooted`, nor the command's name
/// `repair-moot`: a hyphen is part of a word, as `names_batch` reads one).
fn says_moot(text: &str) -> bool {
    text.split(|c: char| !(c.is_alphanumeric() || c == '-'))
        .any(|w| w.eq_ignore_ascii_case("moot"))
}

/// `make repair-moot RULING=`: the repair `id` of the lane under `common` answered moot on `reason` at `now`, on the round arbiter's
/// ruling `trigger` read from `cwd`'s tree and the coordinator's (the module's doc).
#[must_use]
pub fn moot_ruled(
    common: &Path,
    cwd: &Path,
    id: Option<&str>,
    reason: Option<&str>,
    trigger: &str,
    now: &str,
) -> Reply {
    let id = id.map(str::trim).unwrap_or_default();
    let reason = reason.map(str::trim).unwrap_or_default();
    let trigger = trigger.trim();
    let named = trigger
        .strip_prefix("ask:")
        .is_some_and(|t| !t.trim().is_empty());
    if id.is_empty() || !l7r_shared::escape::enough(reason) || !named {
        return refuse(USAGE.to_owned(), 2);
    }
    let Some(r) = repairs::open(common).into_iter().find(|r| r.id == id) else {
        return refuse(format!("repair-moot: {id} is not an open repair (no entry, answered, superseded, landed, or not yet ejected) - make lane lists the open ones\n"), 1);
    };
    let roots = roots(common, cwd);
    let Some(row) = ruling(&roots, trigger) else {
        let read: Vec<String> = roots.iter().map(|r| r.display().to_string()).collect();
        return refuse(format!("repair-moot: no ruling of the round arbiter holds the trigger {trigger} (read: every specs/*/arbiter.jsonl of {}) - make arbiter-ask asks one\n", read.join(" and ")), 1);
    };
    let verdict = row["ruling"].as_str().unwrap_or_default().trim();
    if !CLOSES.contains(&verdict) {
        return refuse(format!("repair-moot: the ruling {trigger} is {verdict}, which closes no repair - only a continue or an accept ruling it moot does\n"), 1);
    }
    // the ruling's own words: the question quotes `repair-moot` and every repair it asks about
    let text = format!(
        "{} {}",
        row["why"].as_str().unwrap_or_default(),
        row["what"].as_str().unwrap_or_default()
    );
    if !names_batch(&text, id) || !says_moot(&text) {
        return refuse(format!("repair-moot: the ruling {trigger} does not rule {id} moot (its why and what name {id} and the word moot) - name the ruling that closes it\n"), 1);
    }
    let tasks = handed(common, &r);
    let line = json!({"utc": now, "event": l7r_shared::lane_log::MOOT, "repair_of": id, "moot": reason, "detail": format!("{} {}", r.key, r.tasks.join(",")), "changes": r.changes, "on_main": [], "ruling": trigger, "handed": tasks});
    let file = match append(common, &line) {
        Ok(f) => f,
        Err(e) => return refuse(e, 1),
    };
    let ticks = if tasks.is_empty() {
        String::new()
    } else {
        format!(" - make tick now takes its tasks: {}", tasks.join("; "))
    };
    Reply {
        stdout: format!(
            "repair-moot: {id} answered moot on the round arbiter's ruling {trigger}, a moot line of {}{ticks}\n",
            file.display()
        ),
        stderr: String::new(),
        code: 0,
    }
}

#[cfg(test)]
mod tests;
