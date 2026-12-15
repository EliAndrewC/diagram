//! A HAND-IN'S DECISIONS LIST (feature 461 T171; FR-012 as amended 2026-11-28, late evening): at a review tier past the builder's
//! (`l7r_shared::tiers::ReviewTier`, the knob `review-tier` of `make tiers`) no builder writes a plan section or has it reviewed,
//! so the commit's message carries what the batched review reads in its place - a `Decisions:` line, then each choice the task line
//! and the plan did not dictate, one item a line with its why (`Decisions: none` where there was no such choice). At `builder` the
//! plan section and its review are owed as before and no list is asked. A fix-up's commit is the batch's, not a task's: none asked.

use l7r_shared::builder_queue::repairs;
use l7r_shared::tiers;

use super::{git, io, must, Asked, Hand};

/// Does `message` carry a Decisions list: a line `Decisions:` followed by an item (`- ` or `* `), or `Decisions: <words>` on one
/// line (`Decisions: none`).
pub(super) fn listed(message: &str) -> bool {
    let mut lines = message.lines().map(str::trim);
    while let Some(line) = lines.next() {
        let Some(rest) = line.strip_prefix("Decisions:") else {
            continue;
        };
        if !rest.trim().is_empty() {
            return true;
        }
        return lines
            .find(|l| !l.is_empty())
            .is_some_and(|l| l.starts_with("- ") || l.starts_with("* "));
    }
    false
}

/// THE HAND-IN'S REVIEW TIER (477 T313): the one its tasks' last brief line of the pool's log carries, by 477 T309's reading
/// (`l7r_gate_task::tick::briefed::of`, a line with no tier read by its time against 477 T308's brief), the tier in force only for
/// tasks no brief names - so a switch is never applied to work briefed before it. PROCESS: `ask:pre-review-switch-blocks-old-ticks`'s
/// ruling (specs/477-lane-builder-followups/arbiter.jsonl): a task briefed at develop-to-main and handed in after the switch to builder
/// was asked for a plan section its brief told its builder not to write.
/// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.builder_tier`
pub(super) fn tier(asked: &Asked) -> tiers::ReviewTier {
    l7r_gate_task::tick::briefed::of(asked.tree, asked.feature, asked.tasks)
}

/// The refusal of a hand-in whose commit carries no Decisions list at a review tier past the builder's - the tier its brief carried
/// ([`tier`]); none at `builder` or for a fix-up.
pub(super) fn refusal(asked: &Asked) -> Option<String> {
    let tier = tier(asked);
    if tier.at_builder() || asked.kind == repairs::FIXUP || listed(asked.message) {
        return None;
    }
    Some(format!("review-tier is {} (the task's brief line): the commit's message carries no Decisions: list, which the {} tier's review reads where a plan section stood - give MSG a body: MSG=\"$(printf '{}\\n\\nDecisions:\\n- <each choice the task line did not dictate>: <its why>')\" (or Decisions: none), then run make builder-done again", tier.word(), tier.word(), asked.note))
}

/// THE HAND-IN'S COMMIT, with the message the first pass was asked of: the scratch commit's (`git commit -C`, its author and time,
/// which the carried rule keys on) where it is the same, else `message` under the scratch commit's author and time. WHY: a resume
/// commits the scratch commit the first run made, so a builder refused for its Decisions list who ran again with one had the list
/// judged and the first run's message committed (461 T171's own test).
pub(super) fn commit(hand: &Hand, message: &str) -> Result<(i32, String), String> {
    let scratch = must(&hand.tree, &["log", "-1", "--format=%B", &hand.sha])?;
    if scratch.trim() == message.trim() {
        return git(&hand.tree, &["commit", "-q", "-C", &hand.sha]);
    }
    let author = must(
        &hand.tree,
        &["log", "-1", "--format=%an <%ae>%n%aI", &hand.sha],
    )?;
    let (who, when) = author
        .trim()
        .split_once('\n')
        .unwrap_or((author.trim(), ""));
    let file = hand.file("message");
    io(std::fs::write(&file, message))?;
    let (who, when) = (format!("--author={who}"), format!("--date={when}"));
    git(
        &hand.tree,
        &["commit", "-q", &who, &when, "-F", &file.to_string_lossy()],
    )
}

#[cfg(test)]
mod tests;
