// THE RESEARCH SWITCH, SAID IN THE BRIEF of a task that may draw something: while research is deferred a new drawing decision is marked
// UNRESEARCHED (`docs/instructions/builder/common.md`, Research labels). The brief says it once, so that no builder runs `make switches` for one
// word. Nothing is said where research is open, the default, nor to a task of the tooling alone.
// PROCESS: RESEARCH_WAITS_ON_SWITCH.open_is_silent

use std::io::Read;
use std::path::Path;

use karo_maps_shared::switches::research;
use karo_os::change_kind;

use crate::{reply, start, Reply};

const DEFERRED: &str = "Research switch: deferred.\n";

// Whether the task's `line` carries a kind of the tooling's domain.
fn of_tooling(line: &str) -> bool {
    let tag = change_kind::of(line).and_then(Result::ok);
    tag.is_some_and(|t| t.written().ends_with("/tooling"))
}

// What the brief of the tasks told says of the switch as the tree at `cwd` holds it; nothing where there is nothing to say.
pub(crate) fn briefed(cwd: &Path, stdin: &mut dyn Read) -> Reply {
    start::answered(cwd, stdin, |told| {
        let draws = told.tasks.iter().any(|(_, l)| !of_tooling(l));
        let says = draws && research(&told.root).deferred();
        let said = if says { DEFERRED } else { "" };
        Ok(reply(said.to_owned(), String::new(), 0))
    })
}

#[cfg(test)]
mod tests;
