// What the task gate asks of the project whose tasks they are, by its list `.settings/project/tasks.toml`: `may-start`, `started`,
// `unstarted`, `all-wait`, `boxes`, `close-owed`, `filed` and `briefed`. Each is told what it judges as JSON, but `close-owed`, which is
// given the features' directories as words. A project that lists none is asked nothing.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.program_unstarted_said

use std::path::Path;

use karo_os::listed::by_name;
use karo_project::listed::TASKS;
use karo_records::features::lookup::place_of;
use serde_json::{json, Value};

use crate::place::Raise;

// What the program `name` says of `tasks` of `feature`: its text, "" where it has none to say or the project lists no such program; or the
// refusal it answers with exit 2.
//
// # Errors
// It gave no answer, or one that is neither: what it said of why.
pub fn ask(
    root: &Path,
    name: &str,
    feature: &str,
    tasks: &[(String, String)],
) -> Raise<Result<String, String>> {
    let tasks = tasks
        .iter()
        .map(|(id, text)| json!({"id": id, "text": text}));
    let input = json!({"feature": feature, "tasks": tasks.collect::<Vec<_>>()});
    let said = said(root, name, &[], &input.to_string())?;
    Ok(said.unwrap_or_else(|| Ok(String::new())))
}

// What the program `name` answers of `input`, as the JSON it prints; or its refusal. None where the project lists no such program.
//
// # Errors
// As [`ask`]'s, and an answer that is no JSON.
pub fn told(root: &Path, name: &str, input: &Value) -> Raise<Option<Result<Value, String>>> {
    match said(root, name, &[], &input.to_string())? {
        None => Ok(None),
        Some(Err(refused)) => Ok(Some(Err(refused))),
        Some(Ok(text)) => match serde_json::from_str(&text) {
            Ok(v) => Ok(Some(Ok(v))),
            Err(e) => Err(unread(name, &e)),
        },
    }
}

// The text the program `name` prints with the words `more` and `input`, or its refusal; None where the project lists no such program.
fn said(
    root: &Path,
    name: &str,
    more: &[&str],
    input: &str,
) -> Raise<Option<Result<String, String>>> {
    match by_name((root, root), (TASKS, name), more, input)? {
        None => Ok(None),
        Some(said) if said.code == 0 => Ok(Some(Ok(said.out))),
        Some(said) if said.code == 2 => Ok(Some(Err(said.err))),
        Some(said) => Err(format!(
            "the project's `{name}` failed, exit {}: {}",
            said.code,
            said.err.trim_end()
        )),
    }
}

fn unread(name: &str, why: &serde_json::Error) -> String {
    format!("the project's `{name}` gave no answer that reads: {why}")
}

// What each feature directory of `dirs` owes the project before it closes, in their order; nothing where the project lists no such
// program. The project is that of the tree the first stands in: the closing check hands over directories alone
// (`reviews::closing::ImplCheck`).
//
// # Errors
// As [`ask`]'s, a refusal, or an answer that is not one list a directory.
// PROCESS: RESEARCH_CLAIMS_CHECKED.closes_checked
pub fn close_owed(dirs: &[&Path]) -> Raise<Vec<Vec<String>>> {
    const NAME: &str = "close-owed";
    let real = dirs.iter().map(|d| {
        d.canonicalize()
            .map_err(|e| format!("{}: {e}", d.display()))
    });
    let real = real.collect::<Raise<Vec<_>>>()?;
    let Some(first) = real.first() else {
        return Ok(Vec::new());
    };
    let words: Vec<String> = real.iter().map(|d| d.display().to_string()).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let Some(said) = said(&place_of(first).0, NAME, &words, "")? else {
        return Ok(vec![Vec::new(); dirs.len()]);
    };
    let each: Vec<Vec<String>> = serde_json::from_str(&said?).map_err(|e| unread(NAME, &e))?;
    if each.len() != dirs.len() {
        let (got, want) = (each.len(), dirs.len());
        return Err(format!(
            "the project's `{NAME}` answered of {got} feature(s), asked of {want}"
        ));
    }
    Ok(each)
}

#[cfg(test)]
mod tests;
