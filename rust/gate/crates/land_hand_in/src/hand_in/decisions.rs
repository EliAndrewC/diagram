// A hand-in's Decisions list. At a review tier past the builder's (`l7r_lane_facts::knobs::ReviewTier`, the knob `review-tier` of `make
// tiers`) no builder writes a plan section or has it reviewed, so the commit's message carries what the batched review reads in its
// place: a `Decisions:` line, then each choice the task line and the plan did not dictate, one item a line with its why
// (`Decisions: none` where there was no such choice). At `builder` the plan section and its review are owed and no list is asked. A
// fix-up's commit is the batch's and not a task's, so none is asked of it.

use l7r_lane_facts::knobs;
use l7r_queue::builder_queue::repairs;

use super::formatted::formatted;
use super::{git, io, must, Asked, Hand};

// Does `message` carry a Decisions list: a line `Decisions:` followed by an item (`- ` or `* `), or `Decisions: <words>` on one
// line (`Decisions: none`).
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

// The hand-in's review tier: the one the last brief line of its tasks in the pool's log carries
// (`l7r_gate_task_tick::tick::briefed::of`), the tier in force only for tasks no brief names. A switch of the knob is never applied
// to work briefed before it: a builder told to write no plan section would be refused for the lack of one.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.builder_tier`
pub fn tier(asked: &Asked) -> knobs::ReviewTier {
    l7r_gate_task_tick::tick::briefed::of(asked.tree, asked.feature, asked.tasks)
}

// The refusal of a hand-in whose commit carries no Decisions list at a review tier past the builder's - the tier its brief carried
// ([`tier`]); none at `builder` or for a fix-up.
pub fn refusal(asked: &Asked) -> Option<String> {
    let tier = tier(asked);
    if tier.at_builder() || asked.kind == repairs::FIXUP || listed(asked.message) {
        return None;
    }
    Some(format!("review-tier is {} (the task's brief line): the commit's message carries no Decisions: list, which the {} tier's review reads where a plan section stood - give MSG a body: MSG=\"$(printf '{}\\n\\nDecisions:\\n- <each choice the task line did not dictate>: <its why>')\" (or Decisions: none), then run make builder-done again", tier.word(), tier.word(), asked.note))
}

// The hand-in's commit, with the message the first pass was asked of. Where that is the scratch commit's own it is taken with its
// author and time (`git commit -C`), which the carried rule keys on; else `message` is written under the same author and time. A
// resume keeps the scratch commit the first run made, so a builder who ran again with a corrected `MSG=` would otherwise have the
// new message judged and the old one committed.
pub fn commit(hand: &Hand, message: &str) -> Result<(i32, String), String> {
    let mut args = vec!["commit", "-q"];
    if formatted(hand)? {
        args.push("--no-verify");
    }
    let scratch = must(&hand.tree, &["log", "-1", "--format=%B", &hand.sha])?;
    if scratch.trim() == message.trim() {
        args.extend(["-C", &hand.sha]);
        return git(&hand.tree, &args);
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
    let file = file.to_string_lossy();
    args.extend([who.as_str(), &when, "-F", &file]);
    git(&hand.tree, &args)
}

#[cfg(test)]
mod tests;
