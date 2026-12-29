// The boxes under a task's line, which the project whose task it is judges: the program `boxes` of its list (`karo_gate_task_base::project`)
// is told `{"task", "text", "lines"}`, the task, its line and block, and the lines of it that hold boxes. It answers `{"open", "held",
// "lines", "answered"}`: why the task may not be ticked with its boxes left as they are, and why not even where the tick ticks them, "" for
// neither; each line with its boxes ticked; and whether a box stands answered in place of a tick. A project that lists no such program has
// each open box ticked and none refused.

use std::path::Path;

use karo_gate_task_base::project::told;
use serde_json::{json, Value};

pub(crate) use karo_gate_task_base::project::ask;

use crate::tick::{text, Raise};

const OPEN: &str = "- [ ]";

// What the project says of a task's boxes; of one with no box open, nothing.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Boxes {
    open: String,
    held: String,
    // each line that holds boxes, and what it is once they are ticked
    lines: Vec<(String, String)>,
    pub(crate) answered: bool,
}

impl Boxes {
    // Why the task may not be ticked, "" where it may; `ticks` says that the tick ticks its boxes.
    pub(crate) fn refusal(&self, ticks: bool) -> &str {
        if ticks {
            &self.held
        } else {
            &self.open
        }
    }

    // `line` with its boxes ticked, its line end kept; one that holds none, as it stands.
    pub(crate) fn ticked(&self, line: &str) -> String {
        let bare = text::bare(line);
        let its = self.lines.iter().find(|(open, _)| open == bare);
        its.map_or(line.to_owned(), |(_, done)| {
            format!("{done}{}", &line[bare.len()..])
        })
    }
}

// The boxes of `task` in the tasks' `text`, asked of the project of `root` where one is open.
//
// # Errors
// The project's program gave no answer, or one that is not of these lines.
// PROCESS: RESEARCH_WAITS_ON_SWITCH.boxes_answered
pub(crate) fn boxes(root: &Path, text: &str, task: &str) -> Raise<Boxes> {
    let block = text::block(text, task);
    let lines = block.iter().skip(1).copied();
    let lines: Vec<&str> = lines.filter(|l| text::is_boxes_line(l)).collect();
    if !lines.iter().any(|l| l.contains(OPEN)) {
        return Ok(Boxes::default());
    }
    let input = json!({"task": task, "text": block.join("\n"), "lines": lines});
    let paired = |done: Vec<String>| {
        let open = lines.iter().map(|l| (*l).to_owned());
        open.zip(done).collect()
    };
    let Some(said) = told(root, "boxes", &input)? else {
        let done = lines.iter().map(|l| l.replace(OPEN, "- [x]"));
        return Ok(Boxes {
            lines: paired(done.collect()),
            ..Boxes::default()
        });
    };
    let said = said?;
    let of = |key: &str| said[key].as_str().map(str::to_owned);
    let done = said["lines"].as_array().map(|all| {
        let all = all.iter().filter_map(Value::as_str);
        all.map(str::to_owned).collect::<Vec<_>>()
    });
    match (of("open"), of("held"), done, said["answered"].as_bool()) {
        (Some(open), Some(held), Some(done), Some(answered)) if done.len() == lines.len() => {
            Ok(Boxes {
                open,
                held,
                lines: paired(done),
                answered,
            })
        }
        _ => Err(format!("the project's `boxes` answered {said} of {input}")),
    }
}

#[cfg(test)]
pub(crate) mod tests;
