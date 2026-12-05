//! A DEFERRED FIX-UP NEVER BRIEFED (feature 468 T97; lane-123's r173, 2026-12-03): at `lane-dispatch` `runner` a fix-up owed while
//! its gate ran is held for the runner's brief at the gate's end (`dispatch::builder`, BEFORE THE GATE ENDS) - every `owed` line of
//! its repair written moved and [`builder::DEFERRED`], so no session is woken. Only [`super::owed`]'s gate-end step briefs it, and a
//! gate BESIDE the owed tier review (`snapshot::review::beside_if`) ends its run at its `beside` line with no such step: lane-123's
//! gate ended at 03:04:31Z, its runner re-exec'd in place a second later ("the lane's tree's tool moved under this runner"), and no
//! headless builder ever started - the stranded wake (`builder::wake`) recovers only a builder that started, and the poll passed a
//! batch still waiting by (`super::waits`) until the 45-minute ceiling said "never briefed" (`stuck::reowe`).
//!
//! So at every poll of a batch awaiting its fix-up ([`super::poll`], each step, a start's first among them): where the knob is
//! `runner`, the batch's last `fixup` line is an early one ([`super::EARLY`]) naming its repair, that repair has no `owed` line but
//! deferred ones ([`builder::ended_for`]) and the gate that owed it has ended - a `beside` or `run` line of the batch naming the
//! early line's attempt file - the runner briefs and starts the builder now ([`builder::owe`]), its line naming every red the
//! repair's entry holds. Once written that line is not deferred, so a later poll briefs nothing. A DECISION, the easier route: no
//! lint head start here (`head::start` reads the attempt's own reds and the lane's tree as the gate left it, which a later step may
//! have moved): the builder lints what is red, as before T73.
//!
//! SINCE 468 T206 a gate beside the review starts its early fix-up's builder at the owed line (`super::early`), so no such line is
//! deferred but one whose lint head start, made beside it, would be taken whole (468 T207, `head::beside`): `head::held` takes it
//! once that gate and the review's reply are in, and this brief starts the builder where a later red or a red reply joined the
//! repair, the head start its first pick by its brief. It stands too for a log an older runner left, and for a runner that ended
//! between an attempt's `run` line and its end's brief.

use serde_json::Value;

use super::{asked, brief_of, entry_of, shown, EARLY, FOLDED};
use crate::dispatch::builder;
use crate::log::Batch;
use crate::runner::run::Lane;

/// The events whose `attempt` field says a gate has ended: the gate beside the owed review's, and an attempt's `run`.
const ENDS: [&str; 2] = [crate::runner::run::snapshot::review::BESIDE, "run"];

/// Batch `b`'s early fix-up whose gate has ended with no builder briefed (the module's doc): its `fixup` line and repair.
fn unbriefed<'a>(l: &Lane, b: &'a Batch) -> Option<(&'a Value, &'a str)> {
    if !l7r_shared::tiers::runner_dispatches(l.common) {
        return None;
    }
    let line = asked(&b.lines, &b.id).filter(|x| x[EARLY] == true)?;
    let r = line["repair"].as_str()?;
    (ended(&b.lines, line) && !builder::ended_for(&b.lines, &b.id, r)).then_some((line, r))
}

/// THE BRIEF MISSED AT THE GATE'S END, MADE (the module's doc): true where batch `b`'s builder was owed now.
///
/// # Errors
///
/// The `owed` line that could not be written.
pub(in crate::runner::run) fn brief(l: &Lane, b: &Batch) -> Result<bool, String> {
    let Some((line, r)) = unbriefed(l, b) else {
        return Ok(false);
    };
    let units: Vec<String> = entry_of(l, r)["units"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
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

/// Whether the gate that owed the early `fixup` line `early` has ended among `lines`: a `beside` or `run` line naming its attempt
/// file.
pub(super) fn ended(lines: &[Value], early: &Value) -> bool {
    early["attempt"].is_string()
        && lines.iter().any(|x| {
            ENDS.contains(&x["event"].as_str().unwrap_or_default())
                && x["attempt"] == early["attempt"]
        })
}
