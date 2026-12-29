// What the project whose tree is judged adds to the arbiter's work: the programs it lists in `.settings/project/bundles.toml`, each started
// at the top of that tree with an object of JSON on its input. The arbiter is built on none of them. By their names in the list:
//
// - `subject-files`: the files that the checks of a round's `subject` read, a line each. `unit-files`: those of a review's `unit`.
// - `round-cause`: a section of the bundle on what owes a capped round, from its `check`, `subject`, `files` and `rounds`, the dispatches
//   kept, oldest first; it may write files of its own to `out`, the bundle's folder.
// - `question`: sections on a question; `texts` holds its words, then each file it cites.
// - `question-unstated`: why the question `why`, citing `files` (`name`, `text`), is refused, or nothing.
// - `accept-round`: an accept of a round of `check` on `subject` recorded as its answer, `result`; a line for each thing answered.
// - `accept-review`: an accept that stands as the verdict of `review`, one of the project's own; what it prints is told.
//
// A project that lists none of a name adds nothing. One that is listed and gives no answer is an error, and the bundle or the ruling that
// asked is refused, with nothing written; but `accept-review` is asked once the ruling stands, so its failure is told with exit 1.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.never_read_as_unset, MISSING_SETTINGS_RECORD_SAID.program_unstarted_said
// PROCESS: MAP_DECISIONS_MARKED_APART.marked_stay_behind

use std::path::Path;

use l7r_project::listed::read;
use serde_json::Value;

// The kind of list, `.settings/project/<kind>.toml`.
const BUNDLES: &str = "bundles";

// What the program `name` prints for the tree at `root`, given `on`; `None` where the project lists none of that name.
//
// # Errors
// The list cannot be read, or the program could not be started or failed.
pub fn asked(root: &Path, name: &str, on: &Value) -> Result<Option<String>, String> {
    let all = read(root, BUNDLES)?;
    let Some(listed) = all.iter().find(|l| l.name == name) else {
        return Ok(None);
    };
    let said = l7r_os::listed::start(root, listed, &on.to_string())?;
    if said.ok() {
        Ok(Some(said.out))
    } else {
        Err(listed.failed(said.err.trim()))
    }
}

// The lines [`asked`] gives; none where the project lists no such program.
//
// # Errors
// [`asked`]'s.
pub fn lines(root: &Path, name: &str, on: &Value) -> Result<Vec<String>, String> {
    let said = asked(root, name, on)?.unwrap_or_default();
    Ok(said.lines().map(str::to_owned).collect())
}

// The section [`asked`] gives, none where it is blank.
//
// # Errors
// [`asked`]'s.
pub fn section(root: &Path, name: &str, on: &Value) -> Result<Option<String>, String> {
    Ok(asked(root, name, on)?.filter(|s| !s.trim().is_empty()))
}

#[cfg(test)]
pub(super) mod tests;
