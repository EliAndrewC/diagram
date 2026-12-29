// WHAT THE PROJECT HAS WAIT: its program `parked` (`.settings/project/tasks.toml`) prints a line for each kind of task not to be started,
// `<how its title opens><tab><why>`, and no pick names such a task. WHY OPENINGS AND NOT THE TASKS THEMSELVES: a ranking reads the tasks of
// many features, and one start of the program answers for all of them.
//
// A program that gave no answer is said and logged, and nothing is held for it: the start of such a task is refused all the same, by the
// project's `may-start`.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.program_unstarted_said

use std::path::Path;
use std::rc::Rc;

use karo_os::listed::start_in_hook;
use karo_os::log::{self, Entry};
use karo_project::listed::{read, TASKS};
use serde_json::Value;

// How a task left out because of the project opens its reason ([`super::policy::awaits`] reads it back).
pub const HELD: &str = "the project holds it: ";

// What the project has wait, as it answered once.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Parked(Vec<(String, String)>);

impl Parked {
    // What `text`, the program's answer, holds.
    //
    // # Errors
    // A line that names no opening or no reason.
    fn told(text: &str) -> Result<Self, String> {
        let one = |line: &str| match line.split_once('\t') {
            Some((opens, why)) if !opens.trim().is_empty() && !why.trim().is_empty() => {
                Ok((opens.to_owned(), why.trim().to_owned()))
            }
            _ => Err(format!("`{line}` is not `<opening><tab><why>`")),
        };
        text.lines().map(one).collect::<Result<_, _>>().map(Self)
    }

    // Why the project has the task of the title `title` wait; none where it may start.
    #[must_use]
    pub fn why(&self, title: &str) -> Option<&str> {
        let title = untagged(title);
        let held = self.0.iter().find(|(opens, _)| open_with(title, opens));
        held.map(|(_, why)| why.as_str())
    }
}

// `title` after the `[tag]`s before its words.
fn untagged(title: &str) -> &str {
    let mut rest = title.trim_start();
    while let Some((_, after)) = rest.strip_prefix('[').and_then(|r| r.split_once("] ")) {
        rest = after.trim_start();
    }
    rest
}

// Whether `title` opens with the words of `opens`, however spaced, the last of them whole.
fn open_with(title: &str, opens: &str) -> bool {
    let mut rest = title;
    for word in opens.split_whitespace() {
        let Some(after) = rest.trim_start().strip_prefix(word) else {
            return false;
        };
        rest = after;
    }
    !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_')
}

// What the project of the tree at `root` has wait, asked once a [`super::memo::Scope`].
#[must_use]
pub fn of(root: &Path) -> Rc<Parked> {
    super::memo::kept("parked", root, || {
        Rc::new(asked(root).unwrap_or_else(|why| {
            let detail = format!("no task is passed over as the project's to hold: {why}");
            eprintln!("{detail}");
            let _ = log::write(&Entry {
                guard: "parked-stage",
                event: "error",
                detail: &detail,
                rule: "no-answer",
                context: None,
                input: &Value::Null,
                session_name: "",
            });
            Parked::default()
        }))
    })
}

fn asked(root: &Path) -> Result<Parked, String> {
    let all = read(root, TASKS)?;
    let Some(one) = all.iter().find(|l| l.name == "parked") else {
        return Ok(Parked::default());
    };
    let said = start_in_hook(root, one, "")?;
    if !said.ok() {
        return Err(one.failed(said.err.trim()));
    }
    Parked::told(&said.out).map_err(|why| one.failed(&why))
}

#[cfg(test)]
mod tests;
