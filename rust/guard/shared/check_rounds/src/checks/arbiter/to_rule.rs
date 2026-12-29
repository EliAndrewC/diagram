// The owed triggers that are the coordinating session's to rule: the prompt's ARBITER OWED line names them, and anything that starts an
// arbiter for the session reads this same list, so neither rules what the other leaves.

use std::path::Path;

use serde_json::Value;

use karo_records::features::tasks::{all_ticked, TextsAt};
use karo_text::names::{LANE_DIR, LANE_LOG, STAGING};

use super::{ask_number, common_dir, owed, plan_tree, record_round, task_id, text, Env, Queues};
use super::{PLAN_ROUND, TASK};

const DEVELOP: &str = "refs/heads/develop";

// Each such trigger with its row, in the owed file's order. Left out, as another's to rule or as nobody's:
//
// - a builder's own reversal (its row's `by`): it holds only that builder's dispatches (`blocking_for`);
// - a plan review's trigger while a builder's tree holds its task ([`plan_tree`]): that builder asks for its ruling itself;
// - every round on a research page ([`page_round`]): the session at work on that page rules it, and while it is unruled the page's next
//   check is refused, so it is met where it matters whether or not a queue runs. About 110 of them stood at each prompt of 2026-12-24;
// - a pop-up's round while its page queue runs ([`Queues`]), named once that queue ends;
// - a trigger whose work is closed ([`closed`]): no ruling on it could change anything. Its row stays, so a task opened again
//   by an ejection is named again.
//
// That is asked last, since only it asks git.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.owed_trigger_named
#[must_use]
pub fn to_rule(root: &Path, env: Env) -> Vec<(String, Value)> {
    let queues = Queues::of(root, env);
    let mut staging = TextsAt::new(root, STAGING);
    owed(root)
        .into_iter()
        .filter(|(_, v)| text(v, "kind") != "reversal" || text(v, "by").is_empty())
        .filter(|(t, v)| plan_tree(root, t, v).is_none())
        .filter(|(_, v)| !page_round(v) && !queues.hold(v))
        .filter(|(t, v)| !closed(root, &mut staging, t, v))
        .collect()
}

// Whether the owed `row` is a check round on a research page (`q:NNNN`).
fn page_round(row: &Value) -> bool {
    record_round(row)
        && text(row, "unit")
            .split_once('|')
            .is_some_and(|(_, subject)| subject.starts_with("q:"))
}

// The tasks a trigger names, with the number of their feature: a plan round's one, or every one of an ask's, in the feature its subject
// names, else the one it was filed under. No task for any other trigger.
fn named(trigger: &str, row: &Value) -> (String, Vec<String>) {
    let number = |name: &str| name.split('-').next().unwrap_or_default().to_owned();
    if let Some(c) = PLAN_ROUND.captures(trigger).ok().flatten() {
        return (number(&c[1]), vec![c[2].to_owned()]);
    }
    if !trigger.starts_with("ask:") {
        return (String::new(), Vec::new());
    }
    let ids = TASK.captures_iter(trigger).map_while(Result::ok);
    (
        ask_number(trigger).unwrap_or_else(|| number(text(row, "feature"))),
        ids.map(|c| task_id(&c[1])).collect(),
    )
}

// Whether no ruling on `trigger` could change anything. A lane's ask is about a change already handed in, whose task is ticked on
// `staging` by the hand-in itself, so its task's box says nothing:
//
// - `ask:lane-...`, the tripwire's hold of a change ejected again: never closed here, since the lane files that change's repair only once
//   the ask is ruled;
// - `ask:tier-...`, the correctness tier stuck on a change: closed once `develop` holds that change ([`passed`]);
// - any other: closed once every task it names is ticked on `staging`. A branch that cannot be read ticks nothing.
fn closed(root: &Path, staging: &mut TextsAt, trigger: &str, row: &Value) -> bool {
    if trigger.starts_with("ask:lane-") {
        return false;
    }
    if trigger.starts_with("ask:tier-") {
        return passed(root, trigger);
    }
    let (feature, tasks) = named(trigger, row);
    all_ticked(staging, &tasks, &feature)
}

// Whether `develop` holds the change the tier was stuck on when it asked `trigger`: the `stuck` commit of the lane log's newest owed line
// of that trigger. No such line, as for an ask made by hand, or a commit git cannot place, is not passed.
fn passed(root: &Path, trigger: &str) -> bool {
    let common = common_dir(root);
    let log = common.join(LANE_DIR).join(LANE_LOG);
    // the log runs to tens of megabytes and a dozen of its lines name a stuck change
    let log = karo_base::kept_file::text_kept(&log, &common, &["\"stuck\""]);
    let stuck = log
        .lines()
        .rev()
        .filter(|l| l.contains(trigger))
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find(|v| text(v, "trigger") == trigger && !text(v, "stuck").is_empty());
    stuck.is_some_and(|v| {
        let args = ["merge-base", "--is-ancestor", text(&v, "stuck"), DEVELOP];
        karo_os::tool::ask(root, "git", &args, "").ok()
    })
}

#[cfg(test)]
mod tests;
