// The cap (489 T02; D2, D3; FR-001 to FR-003, FR-010, FR-013): `make task-add` refuses a feature's [`TASK_CAP`]-th task and any
// task in a Closed feature, under the filing lock and before anything is written, naming where the task goes instead.

use std::path::Path;

use l7r_shared::speckit::TASK_CAP;

use super::closed::{elsewhere, refusal as closed, NONE_NAMED};
use super::id::count;
use crate::{reply, Reply};

// The refusal of a filing into the feature at `d` holding `cap` or more tasks after it, or Closed; `None` where it may be filed. A
// count that cannot be read refuses nothing here: the id's own read ([`super::id::next_id`]) raises on it.
pub(super) fn refusal(d: &Path) -> Option<Reply> {
    refusal_at(d, TASK_CAP)
}

// [`refusal`] at a cap of `cap` (FR-003: a changed setting moves the cap and nothing else).
pub(super) fn refusal_at(d: &Path, cap: usize) -> Option<Reply> {
    let text = std::fs::read_to_string(d.join("spec.md")).unwrap_or_default();
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let (head, routes) = match closed(d, &text) {
        Some(head) => (head, String::new()),
        None => {
            let held = count(d).ok().filter(|n| n + 1 >= cap)?;
            (
                format!("task-add: refused, nothing written - {name} holds {held} tasks (every id it has filed, open, done or withdrawn), so this would be its {}: TASK_CAP is {cap} (489 D2, FR-001)", ordinal(held + 1)),
                format!(", by one of the GM's two routes (489 FR-013): close {name} and move its open tasks into the successor (489 US2) - the preferred one; or leave {name} to close on its own - only when every open task of it is being worked or is on the lane's run list"),
            )
        }
    };
    let instead = elsewhere(d, &text).unwrap_or_else(|| format!("{NONE_NAMED}{routes}"));
    Some(reply(String::new(), format!("{head}. {instead}\n"), 2))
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
