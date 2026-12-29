// THE WAITER A RESEARCH BRIEF NAMES: the task whose next step waits on the research, by which `make task-time` books its minutes. The page
// sessions' runner (`l7r_gate_pages`) and the guard of the `research-pass` dispatches (`research_switch_hooks`) both ask it here.

use crate::guards::event_log_hooks::blocks_line;
use karo_text::names::{is_key, STANDALONE};
use karo_text::py_text::{is_feature_task, is_standalone};

// What a research brief must say of the task that waits on its result, and the forms its line takes: the page sessions' runner and the
// research switch's guard both refuse with these words.
pub const SAY_WAITER: &str = "Put a line of its own in it: `Blocks: <feature> T<n>` or `Blocks: standalone S<n>` where that task's next step waits on the result, else `Blocks: none`";

// The task that waits on a piece of research, or `none`, from its brief's `Blocks:` line, where the line names one task by its feature. A
// brief with no line, or one that says it in other words, gives nothing: the report could book neither.
// PROCESS: GATE_TIME_ATTRIBUTED.research_waiter_named
#[must_use]
pub fn waiter(text: &str) -> Option<String> {
    blocks_line(text).filter(|said| {
        said == "none"
            || said.split_once(' ').is_some_and(|(of, task)| {
                (of == STANDALONE && is_standalone(task)) || (is_key(of) && is_feature_task(task))
            })
    })
}

#[cfg(test)]
mod tests;
