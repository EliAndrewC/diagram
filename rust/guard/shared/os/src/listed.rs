// The programs a project hands over (`l7r_project::listed`), started: each at the top of the tree it judges, with what it judges on its
// input - a tool call's event as the hook got it, or the changed files, a path a line - and its exit, output and errors its answer. What an
// answer means is its caller's to say. One that gave none is an error, never an answer, so no caller can take it as passed.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.program_unstarted_said

use std::path::Path;

use l7r_project::listed::{self, Listed};

use crate::tool::{ask_whole, Said};

// `listed` started for the tree at `root`, `input` on its input; its answer without its trailing newlines.
//
// # Errors
// It could not be started, by us or by the shell or launcher its line names, or ended with no exit code of its own.
pub fn start(root: &Path, listed: &Listed, input: &str) -> Result<Said, String> {
    match asked(root, listed, &[], input)? {
        said if said.unbuilt() => Err(unstarted(listed, &said)),
        said => Ok(Said {
            code: said.code,
            out: said.out.trim_end_matches('\n').to_owned(),
            err: said.err.trim_end_matches('\n').to_owned(),
        }),
    }
}

// `listed` started in the folder `at` with the words `more` after its own, for a caller that hands its answer on: it is byte for byte what the program printed. The launcher's code
// for a program not built is such an answer, which a hook that asks knows ([`Said::unbuilt`]).
//
// # Errors
// As [`start`]'s.
pub fn asked(at: &Path, listed: &Listed, more: &[&str], input: &str) -> Result<Said, String> {
    let (program, mut words) = listed.program();
    words.extend(more);
    let said = ask_whole(at, &program, &words, input);
    let said =
        said.map_err(|e| listed.failed(&format!("it could not be started: {program}: {e}")))?;
    match said.code {
        // a shell's codes for a program that cannot be run and for one not found
        126 | 127 => Err(unstarted(listed, &said)),
        -1 => Err(listed.failed("a signal ended it before it answered")),
        _ => Ok(said),
    }
}

// What is said of a program that its shell or the gate's launcher could not start.
fn unstarted(listed: &Listed, said: &Said) -> String {
    listed.failed(&format!(
        "it could not be started: exit {}: {}",
        said.code,
        said.err.trim_end()
    ))
}

// The program `name` of the list of `kind` that the project of the tree at `root` has, started in the folder `at` with the words `more`
// and `input`; None where the project lists none of that name. Its answer is byte for byte what it printed.
//
// # Errors
// The list cannot be read ([`listed::read`]), or the program gave no answer, one that is not built among them.
pub fn by_name(
    (root, at): (&Path, &Path),
    (kind, name): (&str, &str),
    more: &[&str],
    input: &str,
) -> Result<Option<Said>, String> {
    let all = listed::read(root, kind)?;
    let Some(one) = all.iter().find(|l| l.name == name) else {
        return Ok(None);
    };
    match asked(at, one, more, input)? {
        said if said.unbuilt() => Err(unstarted(one, &said)),
        said => Ok(Some(said)),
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

// [`by_name`] in the tree's top, with no input, for a caller that has its words as it was given them.
//
// # Errors
// As [`by_name`]'s.
pub fn named(root: &Path, listed: (&str, &str), more: &[String]) -> Result<Option<Said>, String> {
    let more: Vec<&str> = more.iter().map(String::as_str).collect();
    by_name((root, root), listed, &more, "")
}

#[cfg(test)]
mod tests;
