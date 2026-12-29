// A deferred fix-up that was never briefed. Where the `lane-dispatch` setting is `runner`, a fix-up owed while its gate runs may be
// held for the runner's brief at the gate's end: every `owed` line of its repair is then marked [`builder::DEFERRED`], so that no
// session is woken. The gate-end step of [`super::owed`] briefs it, but some gates end without that step: the gate beside the owed
// tier review ends its run at its `beside` line, and a runner can end between an attempt's `run` line and its brief. No builder
// ever started then, so the wake for a stranded builder (`builder::wake`) does not see it, and the batch would wait until the long
// ceiling says "never briefed" (`stuck::reowe`).
//
// So every poll of a batch awaiting its fix-up asks [`brief`]. It briefs and starts the builder ([`builder::owe`]), its line naming
// every red the repair's entry holds, where:
//
// - the setting is `runner`;
// - the batch's last `fixup` line is an early one ([`super::EARLY`]) naming its repair;
// - that repair has no `owed` line but deferred ones ([`builder::ended_for`]);
// - the gate that owed it has ended: a `beside` or `run` line of the batch names the early line's attempt file.
//
// The line it writes is not deferred, so a later poll briefs nothing. It makes no lint head start, because `head::start` reads the
// lane's tree as the gate left it, and a later step may have moved that.
//
// One case comes here by design: a fix-up whose lint head start, made beside its gate, would be taken whole (`head::beside`).
// `head::held` takes it once the gate and the review's reply are in; where a later red or a red reply joined the repair instead,
// this brief starts the builder, with the head start as its first pick.

use serde_json::Value;

use super::{asked, brief_of, entry_of, shown, units_of, EARLY, FOLDED};
use crate::dispatch::builder;
use crate::log::Batch;
use crate::run::Lane;

// The events whose `attempt` field says a gate has ended: the gate beside the owed review's, and an attempt's `run`.
const ENDS: [&str; 2] = [crate::lines::BESIDE, "run"];

// Batch `b`'s early fix-up whose gate has ended with no builder briefed (the module's doc): its `fixup` line and repair.
fn unbriefed<'a>(l: &Lane, b: &'a Batch) -> Option<(&'a Value, &'a str)> {
    if !karo_lane::tiers::runner_dispatches(l.common) {
        return None;
    }
    let line = asked(&b.lines, &b.id).filter(|x| x[EARLY] == true)?;
    let r = line["repair"].as_str()?;
    (ended(&b.lines, line) && !builder::ended_for(&b.lines, &b.id, r)).then_some((line, r))
}

// Makes the brief that was missed at the gate's end (the module's doc): true where batch `b`'s builder was owed now.
//
// # Errors
//
// The `owed` line that could not be written.
pub fn brief(l: &Lane, b: &Batch) -> Result<bool, String> {
    let Some((line, r)) = unbriefed(l, b) else {
        return Ok(false);
    };
    let units = units_of(&entry_of(l, r));
    let id = &b.id;
    let brief = brief_of(l, r);
    let said = format!(
        "lane: batch {id}'s fix-up (repair {r}), its gate ended ({}) with no builder briefed (468 T97: the runner went on past its gate's end) - ONE fix-up builder is owed (repair {r}, kind fixup), its one commit on top of {} the batch's next attempt: {} - brief it: {brief}{}",
        shown(&units),
        line["ref"].as_str().unwrap_or_default(),
        line["attempt"].as_str().unwrap_or_default(),
        line[FOLDED].as_str().unwrap_or_default(),
    );
    builder::owe(l.common, l.env, (id, r), &brief, &said)?;
    Ok(true)
}

// Whether the gate that owed the early `fixup` line `early` has ended among `lines`: a `beside` or `run` line naming its attempt
// file.
#[must_use]
pub fn ended(lines: &[Value], early: &Value) -> bool {
    early["attempt"].is_string()
        && lines.iter().any(|x| {
            ENDS.contains(&x["event"].as_str().unwrap_or_default())
                && x["attempt"] == early["attempt"]
        })
}

#[cfg(test)]
mod tests;
