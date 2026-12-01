//! NO NEW TREE PAST THE PROCESS SLOTS' HARD LINE (463 T108): a handout that would give a tree to a task holding none is refused
//! while the container's `pids.current` is past `l7r_shared::pids::REFUSE_FRAC` of its `pids.max`. At 2026-12-01 17:24Z the
//! container reached its 2,048 limit: five hook suites failed to fork (EAGAIN) and an unbounded backup push then deadlocked the
//! correctness tier for 77 minutes. A builder's check run fans out to about 450 to 500 tasks (463 T069), so one more builder past
//! the line would reach the limit. The sampler's softer line (`DOWN_FRAC`) steps the builder count down first; this is the floor
//! under it, which no stepped count reaches when the sampler is not running. A tree the tasks already hold is handed back as ever.
//! Unread or unlimited (`pids.max` of `max`) is no reading, never refused. No escape: the reading clears itself as runs end, and a
//! fork that fails is the cost of passing it.

use std::fmt::Write as _;

use l7r_shared::pids;

use super::{refused, Env};
use crate::Reply;

/// The refusal while the slots under `env.cgroup` are past the hard line, naming what holds them; none otherwise.
pub(super) fn refusal(env: &Env) -> Option<Reply> {
    let slots = pids::read(&env.cgroup).filter(|s| s.over(pids::REFUSE_FRAC))?;
    let mut why = format!(
        "builder-tree: refused - no tree handed out: the container's process slots are at {} of {} tasks (pids.current of pids.max), past {} of the limit ({}); a builder's check run forks about 500 more, and at the limit every fork fails (2026-12-01 17:24Z, 463 T108)\n",
        slots.current,
        slots.max.unwrap_or(0),
        pids::REFUSE_FRAC,
        slots.line(pids::REFUSE_FRAC).unwrap_or(0)
    );
    let top = pids::top(&env.proc, pids::TOP);
    let _ = writeln!(
        why,
        "builder-tree: the most threads: {}",
        if top.is_empty() {
            "unread".to_owned()
        } else {
            pids::said(&top)
        }
    );
    why.push_str("builder-tree: wait for a running check or build to end and ask again (make sampler shows the count each sample), or end what holds them\n");
    Some(refused(why))
}
