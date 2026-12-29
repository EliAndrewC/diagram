// The programs a project hands over (`l7r_project::listed`), started: each at the top of the tree it judges, with what it judges on its
// input - a tool call's event as the hook got it, or the changed files, a path a line - and its exit, output and errors its answer. What an
// answer means is its caller's to say. One that gave none is an error, never an answer, so no caller can take it as passed.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.program_unstarted_said

use std::path::Path;

use l7r_project::listed::{self, Listed};

use crate::tool::{ask_started, Said, UNBUILT};

// `listed` started for the tree at `root`, `input` on its input.
//
// # Errors
// It could not be started, by us or by the shell or launcher its line names, or ended with no exit code of its own.
pub fn start(root: &Path, listed: &Listed, input: &str) -> Result<Said, String> {
    let (program, words) = listed.program(root);
    let unstarted = |why: &str| listed.failed(&format!("it could not be started: {why}"));
    let said = ask_started(root, &program, &words, input);
    let said = said.map_err(|e| unstarted(&format!("{program}: {e}")))?;
    match said.code {
        // a shell's codes for a program that cannot be run and for one not found, and the gate launcher's for one not built
        126 | 127 | UNBUILT => Err(unstarted(&format!("exit {}: {}", said.code, said.err))),
        -1 => Err(listed.failed("a signal ended it before it answered")),
        _ => Ok(said),
    }
}

// One program of a list, and what it answered or why it gave no answer.
pub type Answered = (Listed, Result<Said, String>);

// Every program of `kind` that the project of the tree at `root` lists, started in the list's order with the same `input`; one that gives
// no answer stops none after it.
//
// # Errors
// The list cannot be read ([`listed::read`]).
pub fn each(root: &Path, kind: &str, input: &str) -> Result<Vec<Answered>, String> {
    let all = listed::read(root, kind)?.into_iter();
    let all = all.map(|l| {
        let answer = start(root, &l, input);
        (l, answer)
    });
    Ok(all.collect())
}

#[cfg(test)]
mod tests;
