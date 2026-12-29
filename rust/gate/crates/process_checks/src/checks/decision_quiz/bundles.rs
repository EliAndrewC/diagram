// The quiz's bundles, each a directory `<out>/<role>/` holding `bundle.md`, the agent's instructions, and what it may read; the
// agent writes its one file there. The writer's names the source to read; a reader's holds a copy of the ident's directory without
// the quiz (and the control's without history.md) and the questions without their key; the grader's holds the key and every
// reader's answers.

use std::path::{Path, PathBuf};

use karo_records::features::rulings;
use serde_json::Value;

use super::form::{blind, scenarios, wanted, Question, GRADES};
use super::{git, write, Reader};
use crate::checks::process_idents::DIR;

// How many questions the writer is asked for.
// PROCESS: DECISION_TESTED_BY_BLIND_QUIZ.half_scenarios
const QUESTIONS: usize = 10;

// `<out>/<role>/`, emptied for a new bundle.
fn fresh(out: &Path, role: &str) -> PathBuf {
    let dir = out.join(role);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

// The files of `specs/` naming `ident` as a whole word, by kind of source in the writer's order of reading: task lines, the GM's
// words, arbiter rulings, the rest.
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
        let list = name.starts_with("tasks") || file.contains("/tasks-done/");
        // a task that is a file of its own stands in `tasks/`, or in `tasks/closed/` once finished
        let k = if list || file.contains("/tasks/") {
            0
        } else if file.contains("/request") {
            1
        } else if name == rulings::OLD || file.contains("/rulings/") {
            2
        } else {
            3
        };
        kinds[k].push(format!("- {file}"));
    }
    kinds
}

// Whether `file`, naming a rule of a decision, is code: under `rust/` or `scripts/` and no `.md`.
pub(crate) fn code(file: &str) -> bool {
    (file.starts_with("rust/") || file.starts_with("scripts/"))
        && !Path::new(file)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("md"))
}

// The code files citing the decision, each once, from its directory's `refs.json` (`make process-refs`): where a scenario
// question's key is found. They are each `citations` file, and each `rules` file (one naming a rule as `<IDENT>.<rule>`) that is
// code, since a doc or a spec naming a rule holds no exit. None where the directory has no readable refs.json. For the quiz's
// bundles alone: the check of a decision's tests reads the tree itself (`process_idents/refs.rs`'s `code`), since in a builder's
// tree the stored lists lack a citation just added.
pub(crate) fn citing(dir: &Path) -> Vec<String> {
    let refs: Value = std::fs::read_to_string(dir.join("refs.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(Value::Null);
    let mut files: Vec<String> = Vec::new();
    let list = |key: &str| {
        refs.get(key)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    let cited = list("citations")
        .into_iter()
        .filter_map(|c| c.get("file")?.as_str().map(str::to_owned));
    let ruled = list("rules").into_iter().filter_map(|c| {
        c.get("file")?
            .as_str()
            .filter(|f| code(f))
            .map(str::to_owned)
    });
    for f in cited.chain(ruled) {
        if !files.contains(&f) {
            files.push(f);
        }
    }
    files
}

// What the writer is asked to write: a whole set, or (`stored`, a set short of scenarios) more scenarios beside it.
fn ask(ident: &str, stored: Option<&[Question]>, to: &Path) -> String {
    let form = |id: &str| {
        format!(
            "```\nsources:\n- <each path you read, one a line>\n\n## {id}\nkind: <scenario or history>\nquestion: <the question>\nanswer: \
             <the key: what a right answer says>\nsource: <where the answer is: for a scenario the citing file and its exit's line \
             and the task; else the task and file, the request's note, the ruling, or the transcript>\n```"
        )
    };
    let Some(stored) = stored else {
        return format!(
            "Write about {QUESTIONS} questions, about half of them scenario questions (`kind: scenario`) and the rest history \
             (`kind: history`), to {} in this form, then report:\n\n{}",
            to.display(),
            form("Q1")
        );
    };
    let s = scenarios(stored);
    let h = stored.len() - s;
    let next = stored
        .iter()
        .filter_map(|q| q.id.strip_prefix('Q')?.parse::<usize>().ok())
        .max()
        .unwrap_or(0)
        + 1;
    format!(
        "The stored set holds {s} scenario and {h} history question(s), below without their keys. Write about {} more scenario \
         questions (at least {}), none asking what a stored one asks, numbered on from Q{next}, to {} with their own `sources:` \
         list, in this form, then report; they are added beside the stored ones:\n\n{}\n\n## The stored questions\n\n{}",
        h.saturating_sub(s).max(1),
        wanted(h, s),
        to.display(),
        form(&format!("Q{next}")),
        blind(ident, stored)
    )
}

// The question-writer's bundle: the sources to read, in order, and the form to write; with `stored`, a set short of scenarios, more
// scenarios are asked for beside it.
// PROCESS: DECISION_TESTED_BY_BLIND_QUIZ.key_from_sources
// PROCESS: DECISION_TESTED_BY_BLIND_QUIZ.writer_saw_no_file
pub(super) fn writer(
    root: &Path,
    ident: &str,
    out: &Path,
    pilot: bool,
    stored: Option<&[Question]>,
) -> Result<PathBuf, String> {
    let dir = fresh(out, "writer");
    let [tasks, request, arbiter, other] = sources(root, ident);
    let traced = super::trace::traced(root, ident);
    let own = root.join(DIR).join(ident);
    let code = citing(&own);
    // a read inside the decision's directory would attach its CLAUDE.md, which the quiz tests, so refs.json is handed over as a
    // copy
    let refs = match std::fs::read_to_string(own.join("refs.json")) {
        Ok(text) => {
            let copy = dir.join("refs.json");
            write(&copy, &text)?;
            format!(
                " Its generated refs.json is copied beside this bundle, at {}.",
                copy.display()
            )
        }
        Err(_) => String::new(),
    };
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
         You write the decision quiz of {DIR}/{ident}/ (spec US7 scenario 6, US8 scenarios 1-2): does the decision's directory \
         convey the decision and its rules well enough not to be misunderstood. Read no file of {DIR}/{ident}/, refs.json \
         included: its files are what the quiz tests, a key written from them measures them against themselves, and reading \
         any file there attaches the directory's CLAUDE.md to you.{refs} Each question's answer must be one the source settles; write the questions and their key from the source alone.\n\n\
         ## Scenario questions\n\n\
         About half test the rules themselves: given a situation, what the guard does, which escape applies, and what to do \
         instead. Key each to the rule's exit in the code - one of the files citing the decision, with the exit's line as you find \
         it there - and its task line, and name that file in its source. The files citing it:\n\n{}\n\n\
         ## History questions\n\n\
         The rest ask what a later session needs to work under the decision: why each choice was made, what was weighed and \
         turned down and why, what reopens it, and above all a choice someone proposed again after it was settled.\n\n\
         Read in this order, the cheap sources first:\n\n\
         ## 1. The task lines naming it\n\n{}\n\n## 2. The GM's words (request.md)\n\n{}\n\n## 3. Arbiter rulings\n\n{}\n\n\
         ## Other files naming it\n\n{}\n\n\
         ## Before it had a name\n\n{}\n\n\
         The tasks above were traced from the commits and text of the code citing it and from its own files but history.md: its \
         early decisions, made before the ident existed, name it nowhere. Read each one's task line, and its plan section where the \
         line leaves the why open.\n\n## Transcripts\n\n{transcripts}\n\n\
         ## What to write\n\n{}\n\n\
         The session runs make decision-quiz IDENT={ident} again to take it in, refused with each problem while it is not well formed.\n",
        list(&code.iter().map(|c| format!("- {c}")).collect::<Vec<_>>()),
        list(&tasks),
        list(&request),
        list(&arbiter),
        list(&other),
        list(&traced),
        ask(ident, stored, &dir.join("questions.md")),
    );
    write(&dir.join("bundle.md"), &text)?;
    Ok(dir.join("bundle.md"))
}

// Whether `rel`, a path inside the ident's directory, is held back from `reader`: the quiz always, history.md and its parts from
// the control.
// PROCESS: DECISION_TESTED_BY_BLIND_QUIZ.readers_see_files_alone
fn held_back(rel: &Path, reader: Reader) -> bool {
    rel.starts_with("measurements/quiz")
        || (reader == Reader::NoHistory && crate::checks::process_idents::history::holds(rel))
}

// `refs.json` as `reader` sees it: no reference its held-back files name.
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

// The ident's directory copied for `reader` into `to`, what it may not see left out, each file copied added to `copied`.
fn copy(
    from: &Path,
    base: &Path,
    to: &Path,
    ident: &str,
    reader: Reader,
    copied: &mut Vec<String>,
) -> Result<(), String> {
    for entry in std::fs::read_dir(from).into_iter().flatten().flatten() {
        let path = entry.path();
        let rel = path.strip_prefix(base).unwrap_or(&path);
        if held_back(rel, reader) {
            continue;
        }
        if path.is_dir() {
            copy(&path, base, to, ident, reader, copied)?;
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
        copied.push(rel.display().to_string());
    }
    Ok(())
}

// A reader's bundle: the directory it may read, the questions without their key, and its instructions.
pub(super) fn reader(
    ident: &str,
    dir: &Path,
    out: &Path,
    reader: Reader,
    questions: &[Question],
    sources: &[String],
) -> Result<PathBuf, String> {
    let to = fresh(out, reader.word());
    let mut copied = Vec::new();
    copy(dir, dir, &to.join("ident"), ident, reader, &mut copied)?;
    // each file is named, or a reader that opened only some of them takes what it never opened for missing and answers "cannot
    // tell"
    copied.sort();
    let files = copied.iter().fold(String::new(), |mut all, f| {
        all.push_str("- ident/");
        all.push_str(f);
        all.push('\n');
        all
    });
    write(&to.join("questions.md"), &blind(ident, questions))?;
    let what = match reader {
        Reader::Blind => "ident/ holds the decision's directory as it stands.".to_owned(),
        Reader::NoHistory => "ident/ holds the decision's directory as it stands, but its history.md.".to_owned(),
        Reader::FullSource => format!(
            "ident/ holds the decision's directory as it stands; you may also read the source it was decided from, each of these \
             where it stands:\n\n{}\n",
            // a source inside the decision's directory is read in ident/: where it stands, reading it would attach the directory's
            // CLAUDE.md
            sources
                .iter()
                .filter(|s| !s.starts_with(&format!("{DIR}/{ident}/")))
                .map(|s| format!("- {s}"))
                .collect::<Vec<_>>()
                .join("\n")
        ),
    };
    let reads = if reader == Reader::FullSource {
        "Read this bundle's files and those sources, nothing else"
    } else {
        "Read this bundle's files alone - not the repository, not git, not the web"
    };
    let text = format!(
        "# {ident}: the decision quiz, the {word}'s bundle\n\n\
         You answer the decision quiz of {ident} (spec US7 scenario 6). {what}\n\n\
         Its files, each to be read before you answer:\n\n{files}\n\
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

// The grader's bundle: the key and each reader's answers, never the ident's directory.
// PROCESS: DECISION_TESTED_BY_BLIND_QUIZ.graded_on_key_alone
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
        &super::parts::read(stored).unwrap_or_default(),
    )?;
    for r in readers {
        let text = super::parts::read(&run_dir.join(format!("answers-{}.md", r.word())))
            .unwrap_or_default();
        write(&to.join("answers").join(format!("{}.md", r.word())), &text)?;
    }
    let lines: Vec<String> = readers
        .iter()
        .map(|r| format!("{}: <grade>", r.word()))
        .collect();
    let note = if readers.contains(&Reader::FullSource) {
        " full-source read the source itself: its score is the ceiling the others are read against."
    } else {
        ""
    };
    let text = format!(
        "# {ident}: the decision quiz, the grader's bundle\n\n\
         You grade the decision quiz of {ident} (spec US7 scenario 6). questions.md holds each question with its answer key and \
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
