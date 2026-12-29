// What a task's start, its unstart and a set-down ask of the project whose tasks they are, by its list `.settings/project/tasks.toml`:
// `may-start`, `started`, `unstarted` and `all-wait`. Each is told `{"feature", "tasks": [{"id", "text"}]}`, a task's `text` its line and
// block. A project that lists none is asked nothing.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.program_unstarted_said

use std::path::Path;

use l7r_os::listed::by_name;
use l7r_project::listed::TASKS;
use serde_json::json;

use crate::tick::Raise;

// What the program `name` says of `tasks` of `feature`: its text, "" where it has none to say or the project lists no such program; or the
// refusal it answers with exit 2.
//
// # Errors
// It gave no answer, or one that is neither: what it said of why.
pub(crate) fn ask(
    root: &Path,
    name: &str,
    feature: &str,
    tasks: &[(String, String)],
) -> Raise<Result<String, String>> {
    let tasks = tasks
        .iter()
        .map(|(id, text)| json!({"id": id, "text": text}));
    let input = json!({"feature": feature, "tasks": tasks.collect::<Vec<_>>()}).to_string();
    match by_name((root, root), (TASKS, name), &[], &input)? {
        None => Ok(Ok(String::new())),
        Some(said) if said.code == 0 => Ok(Ok(said.out)),
        Some(said) if said.code == 2 => Ok(Err(said.err)),
        Some(said) => Err(format!(
            "the project's `{name}` failed, exit {}: {}",
            said.code,
            said.err.trim_end()
        )),
    }
}

#[cfg(test)]
pub(crate) mod tests;
