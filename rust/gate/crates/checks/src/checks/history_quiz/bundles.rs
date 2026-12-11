//! The quiz's bundles (483 T16, plan D14), each a directory `<out>/<role>/` holding `bundle.md`, the agent's instructions, and what
//! it may read; the agent writes its one file there. The writer's names the source to read, the readers' a copy of the ident's
//! directory without the quiz (and the control's without history.md) and the questions without their key, the grader's the key and
//! every reader's answers.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::form::{blind, Question, GRADES};
use super::{git, write, Reader, PILOT};
use crate::checks::process_idents::DIR;

/// How many questions the writer is asked for (plan D14).
const QUESTIONS: usize = 10; // PROCESS: GUESS

/// `<out>/<role>/`, emptied for a new bundle.
fn fresh(out: &Path, role: &str) -> PathBuf {
    let dir = out.join(role);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// The files of `specs/` naming `ident` as a whole word, by kind of source in the writer's order of reading: task lines, the GM's
/// words, arbiter rulings, the rest.
fn sources(root: &Path, ident: &str) -> [Vec<String>; 4] {
    let mut kinds: [Vec<String>; 4] = Default::default();
    let found = git(
        root,
        &[
            "grep",
            "-l",
            "-w",
            "--untracked",
            "-e",
            ident,
            "--",
            "specs",
        ],
    )
    .unwrap_or_default();
    for file in found.lines() {
        let name = file.rsplit('/').next().unwrap_or(file);
        let k = if name.starts_with("tasks") || file.contains("/tasks-done/") {
            0
        } else if file.contains("/request") {
            1
        } else if name == "arbiter.jsonl" {
            2
        } else {
            3
        };
        kinds[k].push(format!("- {file}"));
    }
    kinds
}

/// The question-writer's bundle: the sources to read, in order, and the form to write (spec US7 scenario 6, plan D14).
pub(super) fn writer(root: &Path, ident: &str, out: &Path, pilot: bool) -> Result<PathBuf, String> {
    let dir = fresh(out, "writer");
    let [tasks, request, arbiter, other] = sources(root, ident);
    let traced = super::trace::traced(root, ident);
    let list = |l: &[String]| {
        if l.is_empty() {
            "- none found".to_owned()
        } else {
            l.join("\n")
        }
    };
    let transcripts = if pilot {
        "This is the pilot: its transcripts may be read where the files above leave a question open, a decision proposed again \
         after it was settled first above all."
    } else {
        "Read a transcript only where it is an answer's only record - a decision proposed again after it was settled first - and \
         say so in that question's source: \"only record\"."
    };
    let text = format!(
        "# {ident}: the question-writer's bundle\n\n\
         You write the history quiz of {DIR}/{ident}/history.md (spec US7 scenario 6) - WITHOUT reading history.md. Write about \
         {QUESTIONS} questions a later session needs answered to work under the decision: why each choice was made, what was weighed \
         and turned down and why, what reopens it, and above all a choice someone proposed again after it was settled. Each \
         question's answer must be one the source settles. Write them, and their answer key, from the source alone - never from \
         history.md, or the quiz measures history.md against itself. You may read the ident's other files to word a question, but \
         take no answer from them.\n\n\
         Read in this order, the cheap sources first:\n\n\
         ## 1. The task lines naming it\n\n{}\n\n## 2. The GM's words (request.md)\n\n{}\n\n## 3. Arbiter rulings\n\n{}\n\n\
         ## Other files naming it\n\n{}\n\n\
         ## Before it had a name\n\n{}\n\n\
         The tasks above were traced from the commits and text of the code citing it and from its own files but history.md: its \
         early decisions, made before the ident existed, name it nowhere. Read each one's task line, and its plan section where the \
         line leaves the why open.\n\n## Transcripts\n\n{transcripts}\n\n\
         ## What to write\n\n\
         Write {} in this form, then report:\n\n\
         ```\nsources:\n- <each path you read, one a line>\n\n## Q1\nquestion: <the question>\nanswer: <the key: what a right answer \
         says>\nsource: <where the answer is: the task and file, the request's note, the ruling, or the transcript>\n```\n\n\
         The session runs make history-quiz IDENT={ident} again to take it in, refused with each problem while it is not well formed.\n",
        list(&tasks),
        list(&request),
        list(&arbiter),
        list(&other),
        list(&traced),
        dir.join("questions.md").display(),
    );
    write(&dir.join("bundle.md"), &text)?;
    Ok(dir.join("bundle.md"))
}

/// Whether `rel`, a path inside the ident's directory, is held back from `reader`: the quiz always, history.md from the control.
fn held_back(rel: &Path, reader: Reader) -> bool {
    rel.starts_with("measurements/quiz")
        || (reader == Reader::NoHistory && rel == Path::new("history.md"))
}

/// `refs.json` as `reader` sees it: no reference its held-back files name.
fn refs_seen(text: &str, ident: &str, reader: Reader) -> String {
    let Ok(mut refs) = serde_json::from_str::<Value>(text) else {
        return text.to_owned();
    };
    let own = format!("{DIR}/{ident}/");
    if let Some(names) = refs.get_mut("names").and_then(Value::as_array_mut) {
        names.retain(|n| {
            let file = n.get("file").and_then(Value::as_str).unwrap_or("");
            !held_back(Path::new(file.strip_prefix(&own).unwrap_or(file)), reader)
        });
    }
    serde_json::to_string_pretty(&refs).unwrap_or_default() + "\n"
}

/// The ident's directory copied for `reader` into `to`, what it may not see left out.
fn copy(from: &Path, base: &Path, to: &Path, ident: &str, reader: Reader) -> Result<(), String> {
    for entry in std::fs::read_dir(from).into_iter().flatten().flatten() {
        let path = entry.path();
        let rel = path.strip_prefix(base).unwrap_or(&path);
        if held_back(rel, reader) {
            continue;
        }
        if path.is_dir() {
            copy(&path, base, to, ident, reader)?;
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let text = if rel == Path::new("refs.json") {
            refs_seen(&text, ident, reader)
        } else {
            text
        };
        write(&to.join(rel), &text)?;
    }
    Ok(())
}

/// A reader's bundle: the directory it may read, the questions without their key, and its instructions.
pub(super) fn reader(
    ident: &str,
    dir: &Path,
    out: &Path,
    reader: Reader,
    questions: &[Question],
    sources: &[String],
) -> Result<PathBuf, String> {
    let to = fresh(out, reader.word());
    copy(dir, dir, &to.join("ident"), ident, reader)?;
    write(&to.join("questions.md"), &blind(ident, questions))?;
    let what = match reader {
        Reader::Blind => "ident/ holds the decision's directory as it stands.".to_owned(),
        Reader::NoHistory => "ident/ holds the decision's directory as it stands, but its history.md.".to_owned(),
        Reader::FullSource => format!(
            "ident/ holds the decision's directory as it stands; you may also read the source it was decided from, each of these \
             where it stands:\n\n{}\n",
            sources.iter().map(|s| format!("- {s}")).collect::<Vec<_>>().join("\n")
        ),
    };
    let reads = if reader == Reader::FullSource {
        "Read this bundle's files and those sources, nothing else"
    } else {
        "Read this bundle's files alone - not the repository, not git, not the web"
    };
    let text = format!(
        "# {ident}: the history quiz, the {word}'s bundle\n\n\
         You answer the history quiz of {ident} (spec US7 scenario 6). {what}\n\n\
         {reads}. Answer each question of questions.md from what you read. Where it does not settle a question, write `cannot tell` - \
         never guess past what it says: a confident wrong answer is graded worse than cannot tell. Write {answers} in this form, \
         every question under its own id, then report:\n\n\
         ```\n## Q1\nanswer: <your answer, or: cannot tell>\nfrom: <the file you read it in>\n```\n",
        word = reader.word(),
        answers = to.join("answers.md").display(),
    );
    write(&to.join("bundle.md"), &text)?;
    Ok(to.join("bundle.md"))
}

/// The grader's bundle: the key and each reader's answers, never the ident's directory.
pub(super) fn grader(
    ident: &str,
    stored: &Path,
    run_dir: &Path,
    out: &Path,
    readers: &[Reader],
) -> Result<PathBuf, String> {
    let to = fresh(out, "grader");
    write(
        &to.join("questions.md"),
        &std::fs::read_to_string(stored).unwrap_or_default(),
    )?;
    for r in readers {
        let text = std::fs::read_to_string(run_dir.join(format!("answers-{}.md", r.word())))
            .unwrap_or_default();
        write(&to.join("answers").join(format!("{}.md", r.word())), &text)?;
    }
    let lines: Vec<String> = readers
        .iter()
        .map(|r| format!("{}: <grade>", r.word()))
        .collect();
    let note = if ident == PILOT {
        " full-source read the source itself: its score is the ceiling the others are read against."
    } else {
        ""
    };
    let text = format!(
        "# {ident}: the history quiz, the grader's bundle\n\n\
         You grade the history quiz of {ident} (spec US7 scenario 6). questions.md holds each question with its answer key and \
         source; answers/ holds each reader's answers, one file a reader ({}).{note} Grade each answer against the key alone, one of \
         {}: right where it says what the key says (other words, the same substance), cannot tell where the reader said so, \
         confidently wrong where it answered and the key contradicts it or it misses the key's substance. Write {} in this form, \
         every question under its own id, then report:\n\n```\n## Q1\n{}\nwhy: <a line where a grade is not plain>\n```\n",
        readers.iter().map(|r| r.word()).collect::<Vec<_>>().join(", "),
        GRADES.join(", "),
        to.join("grades.md").display(),
        lines.join("\n"),
    );
    write(&to.join("bundle.md"), &text)?;
    Ok(to.join("bundle.md"))
}
