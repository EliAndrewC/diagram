// PROCESS: `COORDINATOR_KEPT_AWAKE.research_idle`
//
// A research place standing empty while research waits for it, as the watchdog asks it (`idle` of `.settings/project/lane.toml`) and says it
// once past ten minutes watched. What counts as waiting is [`crate::places::look`]'s. The GM found such places four times by eye, since
// nothing named a research task or a pages tree.

use std::path::Path;

use serde_json::{json, Value};

use crate::places::start::tasks;
use crate::places::{name, Look, Work, BRIEF};

// What the watchdog knows the fault by.
pub const NAME: &str = "research";

// What `l` found, for the watchdog: its line, `{minutes}` standing for how long it has seen it, with the command that starts the first of the
// work, its brief in the tree `clone`; and the evidence.
#[must_use]
pub fn said(l: &Look, clone: &Path) -> Value {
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
        "{} of {} research places (make tiers, research-trees) are filled, and work has waited for the rest for {{minutes}} minutes: \
         {what}{more} - start it: make page-session BRIEF={}{tree} TASKS='{}' BLOCKS='{}'",
        l.live,
        l.count,
        clone.join(BRIEF).display(),
        tasks(&l.work[0]),
        l.waiter.as_deref().unwrap_or("none")
    );
    json!({
        "name": NAME,
        "line": line,
        "evidence": {"live": l.live, "count": l.count, "waiting": l.work.len()},
    })
}

#[cfg(test)]
mod tests;
