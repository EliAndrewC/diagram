// PROCESS: `COORDINATOR_KEPT_AWAKE.research_idle`
//
// A research place standing empty while research waits for it, said as the status line's faults are (`super::line`): once past ten minutes
// watched, and again only where it ended and came back. What counts as waiting is `crate::research::look`'s. The GM found such places four
// times by eye, since nothing named a research task or a pages tree.

use std::path::Path;

use serde_json::{json, Value};

use crate::research::start::tasks;
use crate::research::{name, Look, Work, BRIEF};

// The finding's kind in the watchdog's log.
pub const KIND: &str = "research-idle";

// The line of what `l` found standing for `minutes`, with the command that starts the first of it, its brief in the tree `clone`; and the
// evidence.
#[must_use]
pub fn said(l: &Look, clone: &Path, minutes: f64) -> (String, Value) {
    let (what, tree) = match &l.work[0] {
        Work::Unfiled(t) => (
            format!(
                "{} holds finished work staging lacks, and nobody is in it",
                t.display()
            ),
            format!(" TREE={}", name(t)),
        ),
        Work::Task(t) => (
            format!("{t}, an open research task, can start"),
            String::new(),
        ),
    };
    let more = match l.work.len() - 1 {
        0 => String::new(),
        n => format!(" (and {n} more)"),
    };
    let line = format!(
        "{} of {} research places (make tiers, research-trees) are filled, and work has waited for the rest for {minutes:.0} minutes: \
         {what}{more} - start it: make page-session BRIEF={}{tree} TASKS='{}' BLOCKS='{}'",
        l.live,
        l.count,
        clone.join(BRIEF).display(),
        tasks(&l.work[0]),
        l.waiter.as_deref().unwrap_or("none")
    );
    (
        line,
        json!({"live": l.live, "count": l.count, "waiting": l.work.len()}),
    )
}
