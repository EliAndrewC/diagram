// PROCESS: FEATURE_TASK_CAP.task_cap
// PROCESS: FEATURE_TASK_CAP.full_left_open
//
// `make task-add` refuses a feature's [`TASK_CAP`]-th task, and any task of a Closed feature, and says where the task goes instead. A
// feature at its cap is not closed: it stays open until its own tasks are done and only stops taking new ones, so the refusal names its
// successor, or how to claim one, and never proposes closing it. A filing by hand is given the standalone form of its own command
// beside that ([`or_standalone`]), since a builder can claim no successor.

use std::path::Path;

use karo_records::features::TASK_CAP;

use super::closed::{elsewhere, refusal as closed, NONE_NAMED};
use super::id::count;
use crate::{reply, Reply};

// The refusal of a filing into the feature at `d`; `None` where it may be filed. A count that cannot be read refuses nothing here,
// since taking the id ([`super::id::next_id`]) reads the same files and raises on them.
pub(super) fn refusal(d: &Path) -> Option<Reply> {
    refusal_at(d, TASK_CAP)
}

// [`refusal`] at a cap of `cap`, apart so that a test can set it.
pub(super) fn refusal_at(d: &Path, cap: usize) -> Option<Reply> {
    let text = std::fs::read_to_string(d.join("spec.md")).unwrap_or_default();
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let (head, open) = if let Some(head) = closed(d, &text) {
        (head, String::new())
    } else {
        let held = count(d).ok().filter(|n| n + 1 >= cap)?;
        (
            format!("task-add: refused, nothing written - {name} holds {held} tasks (every id it has filed, open, done or withdrawn), so this would be its {}: TASK_CAP is {cap} (489 D2, FR-001)", ordinal(held + 1)),
            format!(". {name} stays open: it takes no more tasks and closes when its own are done (the GM, 2026-12-19)"),
        )
    };
    let instead = elsewhere(d, &text).unwrap_or_else(|| NONE_NAMED.to_owned());
    Some(reply(
        String::new(),
        format!("{head}. {instead}{open}\n"),
        2,
    ))
}

// `full`, a feature's refusal, with `line`, the command that files the task as a standalone one, under it where there is one.
// PROCESS: FEATURE_TASK_CAP.standalone_named
pub(super) fn or_standalone(mut full: Reply, line: Option<String>) -> Reply {
    if let Some(line) = line {
        full.stderr += &format!("Or file it as a standalone task, which no cap counts:\n{line}\n");
    }
    full
}

// `n` as an English ordinal: 100th, 101st, 112th, 122nd.
pub(super) fn ordinal(n: usize) -> String {
    let suffix = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}
