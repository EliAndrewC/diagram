// THE RESEARCH SWITCH, SAID IN THE BRIEF of a task that may draw something: while research is deferred a new drawing decision is marked
// UNRESEARCHED (`docs/instructions/builder/common.md`, Research labels). The brief says it once, so that no builder runs `make switches` for one
// word. Nothing is said where research is open, the default, nor to a task of the tooling alone.
// PROCESS: RESEARCH_WAITS_ON_SWITCH.open_is_silent

use std::path::Path;

use l7r_os::change_kind;

const DEFERRED: &str = "Research switch: deferred.\n";

// Whether the task's `line` carries a kind of the tooling's domain.
fn of_tooling(line: &str) -> bool {
    let tag = change_kind::of(line).and_then(Result::ok);
    tag.is_some_and(|t| t.written().ends_with("/tooling"))
}

// The brief's line on the switch as `tree` holds it, for the tasks of `lines`; "" where there is nothing to say.
pub(super) fn line<T>(tree: &Path, lines: &[(T, String)]) -> &'static str {
    let draws = lines.iter().any(|(_, l)| !of_tooling(l));
    if draws && l7r_lane_facts::switches::research(tree).deferred() {
        DEFERRED
    } else {
        ""
    }
}

#[cfg(test)]
mod tests;
