//! `l7r-gate check history-quiz <IDENT> <ROOT>` behind `make history-quiz IDENT=` (feature 483 T16; spec US7 scenario 6, FR-028,
//! SC-017; plan D14): the history quiz of one ident's history.md, each run of the command taking it one step on.
//!
//! WHY: the GM, 2026-12-11, of the pilot's terse history.md: "that's only good if future sessions are able to learn what they need.
//! How would we test whether they are, do you think? Spin up a subagent and ask it to answer questions we believe are answerable by
//! understanding the history file?" So a question-writer writes questions and their answer key from the source - task lines,
//! request.md and arbiter rulings first, transcripts only for the pilot or as an answer's only record - never from history.md, or
//! the quiz would measure history.md against itself; blind readers answer them from the ident's directory alone (the directory
//! whole, a control without history.md, and on the pilot alone a control with the full source), each answering or saying it cannot
//! tell; a separate grader scores each answer right, cannot tell or confidently wrong. The agents are the session's dispatches, as
//! any check bundle's are: this tool writes each one's bundle, takes in what it wrote and records the run.
//!
//! The steps, one a run of the command: (1) with no `measurements/quiz/questions.md`, the writer's bundle (its source the `specs/`
//! files naming the ident and the tasks `trace.rs` traces from before it had a name), or its questions taken in
//! once written and well formed (`form.rs`); (2) a run started, `measurements/quiz/<UTC>Z/` holding `run.json` (the history.md and
//! questions.md it read, by blob, and its readers), and the readers' bundles written; (3) each reader's answers taken in, complete,
//! as `answers-<reader>.md`, then the grader's bundle; (4) its `grades.md` taken in; (5) with `AGENTS=`, each agent's token counts
//! (`tokens.tsv`, its transcript read as `make review-cost` reads one) and the scores (`summary.md`) recorded, closing the run. A run
//! is outside `results/` and no history.md entry lists it (US7 scenario 6's exception: a quiz tests history.md, a record, and informs
//! no decision an entry weighs). A closed run is followed by another only once history.md changes, its stored questions reused.
//! The questions, answers and grades are stored in parts within the md-size bar and read back whole (`parts.rs`, 483 T25).
//!
//! Every bundle is written outside the tree, under the git common directory (`l7r-history-quiz/<IDENT>/<role>/`), so no reader's
//! files sit beside the answer key and no copy of the directory is committed; each agent writes into its own bundle and the next run
//! of the command takes the file in. A new-layout ident's `refs.json` is written again after each change to its directory, as `make
//! process-refs` writes it, since the quiz's files are its own files.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};

use super::process_coverage::ledger::ident_form;
use super::process_idents::DIR;
use super::Outcome;

mod bundles;
pub mod form;
mod parts;
mod record;
mod trace;

pub(super) const USAGE_LOG_TOOL: &str = "check-history-quiz";

/// The pilot, the one ident whose quiz has the full-source control (spec FR-028: "on the pilot alone", for the GM's cost concern).
pub const PILOT: &str = "COORDINATOR_ONLY_ORCHESTRATES";

/// A reader of the quiz (spec US7 scenario 6).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reader {
    /// The blind reader: the ident's directory whole.
    Blind,
    /// The control: the directory without history.md.
    NoHistory,
    /// The pilot's second control: the directory and the full source.
    FullSource,
}

impl Reader {
    /// Its role's word: its bundle's directory, its grade's key, its answers' file.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Blind => "reader",
            Self::NoHistory => "no-history",
            Self::FullSource => "full-source",
        }
    }

    fn parse(word: &str) -> Option<Self> {
        [Self::Blind, Self::NoHistory, Self::FullSource]
            .into_iter()
            .find(|r| r.word() == word)
    }

    /// The readers of `ident`'s quiz.
    fn of(ident: &str) -> Vec<Self> {
        if ident == PILOT {
            vec![Self::Blind, Self::NoHistory, Self::FullSource]
        } else {
            vec![Self::Blind, Self::NoHistory]
        }
    }
}

/// One step's inputs: the tree, the ident, where its bundles go, the time a new run is named for, the agents to record and where
/// their transcripts are.
pub(super) struct Step<'a> {
    pub root: &'a Path,
    pub ident: &'a str,
    pub out: PathBuf,
    pub stamp: String,
    pub agents: Option<&'a str>,
    pub transcripts: PathBuf,
}

fn git(root: &Path, args: &[&str]) -> Option<String> {
    let done = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()?;
    done.status
        .success()
        .then(|| String::from_utf8_lossy(&done.stdout).trim().to_owned())
}

/// A file's blob id as git would store it, the record of what a run read.
fn blob(root: &Path, path: &Path) -> String {
    git(root, &["hash-object", "--", &path.to_string_lossy()]).unwrap_or_default()
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    std::fs::create_dir_all(path.parent().unwrap_or(path))
        .and_then(|()| std::fs::write(path, text))
        .map_err(|e| format!("{} cannot be written: {e}", path.display()))
}

/// A run's directory name, `YYYY-MM-DDTHH-MM-SSZ`, as `measurements/results/`'s runs are named (483 plan D2).
fn stamp_form(name: &str) -> bool {
    let b = name.as_bytes();
    b.len() == 20
        && b[10] == b'T'
        && b[19] == b'Z'
        && b.iter().enumerate().all(|(i, c)| {
            [10, 19].contains(&i)
                || c.is_ascii_digit()
                || (*c == b'-' && [4, 7, 13, 16].contains(&i))
        })
}

/// The latest run under `quiz`, by its name, with its `run.json`.
fn latest(quiz: &Path) -> Option<(String, PathBuf, Value)> {
    let name = std::fs::read_dir(quiz)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| stamp_form(n) && quiz.join(n).is_dir())
        .max()?;
    let dir = quiz.join(&name);
    let run = std::fs::read_to_string(dir.join("run.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(Value::Null);
    Some((name, dir, run))
}

/// A refusal's text with its problems, one a line.
fn problems(at: &str, list: &[String]) -> String {
    format!("{at}:\n  {}", list.join("\n  "))
}

/// A new-layout ident's `refs.json` written again, as `make process-refs` writes it; an old-layout ident has none and is left.
fn refresh(root: &Path, ident: &str) -> String {
    let refs = super::process_idents::write_refs(root, ident);
    if refs.code == 0 {
        refs.stdout
    } else {
        String::new()
    }
}

/// One step of the quiz (the module's header): what it did and what the session dispatches next.
pub(super) fn step(s: &Step<'_>) -> Result<String, String> {
    let (root, ident) = (s.root, s.ident);
    if !ident_form(ident) {
        return Err(format!("{ident} is not an ident - upper snake case, two words or more (docs/process/process-idents.md)"));
    }
    let rel = format!("{DIR}/{ident}");
    let dir = root.join(&rel);
    let history = dir.join("history.md");
    if !history.is_file() {
        return Err(format!("{rel}/ holds no history.md - the quiz tests an ident's history.md (spec US7 scenario 6)"));
    }
    let pilot = ident == PILOT;
    let quiz_rel = format!("{rel}/measurements/quiz");
    let quiz = root.join(&quiz_rel);
    let stored = quiz.join("questions.md");
    let mut said = String::new();
    let mut touched = false;
    if !stored.is_file() {
        let drafted = s.out.join("writer").join("questions.md");
        let Ok(text) = std::fs::read_to_string(&drafted) else {
            if s.agents.is_some() {
                return Err(format!("{ident}'s quiz has no run to record - AGENTS= closes a run once its grades are in"));
            }
            let bundle = bundles::writer(root, ident, &s.out, pilot)?;
            return Ok(format!(
                "history-quiz: {ident} has no questions - dispatch the question-writer on {}; then make history-quiz IDENT={ident} again\n",
                bundle.display()
            ));
        };
        form::questions(&text, pilot).map_err(|p| {
            problems(
                &format!(
                    "{} is not yet well formed - the question-writer mends it in its bundle",
                    drafted.display()
                ),
                &p,
            )
        })?;
        parts::write(&stored, &text)?;
        // before the readers' bundles copy the directory: its refs.json names what the questions name
        said.push_str(&refresh(root, ident));
        let _ = writeln!(
            said,
            "history-quiz: {quiz_rel}/questions.md taken in from {}",
            drafted.display()
        );
    }
    let text = parts::read(&stored).unwrap_or_default();
    let questions = form::questions(&text, pilot)
        .map_err(|p| problems(&format!("{quiz_rel}/questions.md is not well formed"), &p))?;
    let run = latest(&quiz).filter(|(_, d, _)| !d.join("summary.md").exists());
    let result = match run {
        None => start(s, &dir, &quiz, &quiz_rel, &questions, &mut touched),
        Some((name, run_dir, record)) => {
            let at = format!("{quiz_rel}/{name}");
            go_on(s, &at, &run_dir, &record, &stored, &questions, &mut touched)
        }
    };
    if touched {
        said.push_str(&refresh(root, ident));
    }
    result.map(|next| said + &next)
}

/// A new run started, its readers' bundles written - refused where the last run read this same history.md.
fn start(
    s: &Step<'_>,
    dir: &Path,
    quiz: &Path,
    quiz_rel: &str,
    questions: &[form::Question],
    touched: &mut bool,
) -> Result<String, String> {
    let ident = s.ident;
    if s.agents.is_some() {
        return Err(format!("{ident}'s quiz has no open run to record - AGENTS= closes a run once its grades are in"));
    }
    let history = blob(s.root, &dir.join("history.md"));
    if let Some((name, _, record)) = latest(quiz) {
        if record.get("history_md").and_then(Value::as_str) == Some(history.as_str()) {
            return Err(format!("{quiz_rel}/{name} already quizzed this history.md - a rerun only when its history.md changes (spec US7 scenario 6)"));
        }
    }
    let run_rel = format!("{quiz_rel}/{}", s.stamp);
    let run_dir = quiz.join(&s.stamp);
    if run_dir.exists() {
        return Err(format!("{run_rel}/ already stands - run again in a second"));
    }
    let readers = Reader::of(ident);
    let text = parts::read(&quiz.join("questions.md")).unwrap_or_default();
    let record = json!({
        "history_md": history,
        "questions_md": parts::blob(s.root, &text),
        "readers": readers.iter().map(|r| r.word()).collect::<Vec<_>>(),
    });
    write(&run_dir.join("run.json"), &format!("{record}\n"))?;
    *touched = true;
    let sources = form::read(&text, &[]).sources;
    let mut said = format!(
        "history-quiz: {run_rel}/ started - {} question(s), {} reader(s)\n",
        questions.len(),
        readers.len()
    );
    for reader in readers {
        let bundle = bundles::reader(ident, dir, &s.out, reader, questions, &sources)?;
        let _ = writeln!(
            said,
            "history-quiz: dispatch the {} on {}",
            reader.word(),
            bundle.display()
        );
    }
    let _ = writeln!(
        said,
        "history-quiz: then make history-quiz IDENT={ident} again"
    );
    Ok(said)
}

/// `run.json`'s readers, the pilot's three or another ident's two where it names none it knows.
fn readers_of(record: &Value, ident: &str) -> Vec<Reader> {
    let named: Vec<Reader> = record
        .get("readers")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|w| Reader::parse(w.as_str()?))
        .collect();
    if named.is_empty() {
        Reader::of(ident)
    } else {
        named
    }
}

/// An open run taken on: answers and grades taken in, the next bundle written, or the run recorded.
fn go_on(
    s: &Step<'_>,
    at: &str,
    run_dir: &Path,
    record: &Value,
    stored: &Path,
    questions: &[form::Question],
    touched: &mut bool,
) -> Result<String, String> {
    let ident = s.ident;
    let text = parts::read(stored).unwrap_or_default();
    if record.get("questions_md").and_then(Value::as_str)
        != Some(parts::blob(s.root, &text).as_str())
    {
        return Err(format!("questions.md changed since {at} began - its answers are graded on the questions they answered: put it and its parts back (git checkout -- {}), or remove {at}/ and run again", stored.with_file_name("questions*.md").display()));
    }
    let readers = readers_of(record, ident);
    let dir = s.root.join(DIR).join(ident);
    let mut said = String::new();
    let mut owed = Vec::new();
    for reader in &readers {
        let kept = run_dir.join(format!("answers-{}.md", reader.word()));
        if kept.exists() {
            continue;
        }
        let written = s.out.join(reader.word()).join("answers.md");
        if let Ok(text) = std::fs::read_to_string(&written) {
            form::answers(&text, questions).map_err(|p| {
                problems(
                    &format!(
                        "{} is not complete - the {} answers each question in its bundle",
                        written.display(),
                        reader.word()
                    ),
                    &p,
                )
            })?;
            parts::write(&kept, &text)?;
            *touched = true;
            let word = reader.word();
            let _ = writeln!(said, "history-quiz: {at}/answers-{word}.md taken in");
            continue;
        }
        let mut bundle = s.out.join(reader.word()).join("bundle.md");
        if !bundle.exists() {
            let sources = form::read(&text, &[]).sources;
            bundle = bundles::reader(ident, &dir, &s.out, *reader, questions, &sources)?;
        }
        owed.push(format!(
            "history-quiz: dispatch the {} on {}\n",
            reader.word(),
            bundle.display()
        ));
    }
    let closing = s.agents.is_some();
    if !owed.is_empty() {
        if closing {
            return Err(format!("{at} still owes {} reader(s)' answers - AGENTS= closes a run once its grades are in", owed.len()));
        }
        return Ok(said + &owed.concat());
    }
    let grades = run_dir.join("grades.md");
    if !grades.exists() {
        let written = s.out.join("grader").join("grades.md");
        let Ok(text) = std::fs::read_to_string(&written) else {
            if closing {
                return Err(format!(
                    "{at} has no grades yet - AGENTS= closes a run once its grades are in"
                ));
            }
            let bundle = bundles::grader(ident, stored, run_dir, &s.out, &readers)?;
            return Ok(said + &format!("history-quiz: dispatch the grader on {}; then make history-quiz IDENT={ident} again\n", bundle.display()));
        };
        form::grades(&text, questions, &readers).map_err(|p| {
            problems(
                &format!(
                    "{} is not complete - the grader grades each answer in its bundle",
                    written.display()
                ),
                &p,
            )
        })?;
        parts::write(&grades, &text)?;
        *touched = true;
        let _ = writeln!(said, "history-quiz: {at}/grades.md taken in");
    }
    let Some(agents) = s.agents else {
        let roles: Vec<String> = ["writer"]
            .into_iter()
            .chain(readers.iter().map(|r| r.word()))
            .chain(["grader"])
            .map(|r| format!("{r}=<agent id>"))
            .collect();
        return Ok(said + &format!("history-quiz: {at} graded - record it: make history-quiz IDENT={ident} AGENTS=\"{}\" (writer= where this run's questions were written for it)\n", roles.join(" ")));
    };
    let text = parts::read(&grades).unwrap_or_default();
    let marks = form::grades(&text, questions, &readers)
        .map_err(|p| problems(&format!("{at}/grades.md is not complete"), &p))?;
    let tokens = record::tokens(agents, &readers, &s.transcripts)?;
    write(&run_dir.join("tokens.tsv"), &tokens.tsv)?;
    write(
        &run_dir.join("summary.md"),
        &record::summary(ident, at, &readers, &marks, &tokens),
    )?;
    *touched = true;
    Ok(said
        + &format!(
            "history-quiz: {at} recorded - tokens.tsv and summary.md written; commit the run\n"
        ))
}

/// Where the bundles go with no `--out`: under the git common directory, outside every tree.
fn default_out(root: &Path, ident: &str) -> Result<PathBuf, String> {
    let common = git(
        root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )
    .ok_or_else(|| format!("{} is in no git repository", root.display()))?;
    // PROCESS: NONE - where a quiz's bundles are written
    Ok(PathBuf::from(common).join("l7r-history-quiz").join(ident))
}

const USAGE: &str = "usage: l7r-gate check history-quiz <IDENT> <ROOT> [--agents \"<role>=<agent id> ...\"] [--out <dir>] [--transcripts <dir>]\n";

/// `check history-quiz <IDENT> <ROOT> ...`.
pub(super) fn cli(args: &[String]) -> Outcome {
    let mut words: Vec<&str> = Vec::new();
    let (mut agents, mut out, mut transcripts) = (None, None, None);
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        match a.as_str() {
            "--agents" => agents = rest.next().map(String::as_str),
            "--out" => out = rest.next().map(PathBuf::from),
            "--transcripts" => transcripts = rest.next().map(PathBuf::from),
            _ if a.starts_with("--") => return Outcome::usage(USAGE),
            _ => words.push(a),
        }
    }
    let [ident, root] = words[..] else {
        return Outcome::usage(USAGE);
    };
    let root = Path::new(root);
    let out = match out.map_or_else(|| default_out(root, ident), Ok) {
        Ok(o) => o,
        Err(why) => return Outcome::refuse(format!("check-history-quiz: {why}\n")),
    };
    let transcripts = transcripts.unwrap_or_else(|| {
        PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".claude/projects")
    });
    let stamp = l7r_gate_core::record::repo::utc_now().replace(':', "-");
    let s = Step {
        root,
        ident,
        out,
        stamp,
        agents: agents.filter(|a| !a.is_empty()),
        transcripts,
    };
    match step(&s) {
        Ok(said) => Outcome::out(said),
        Err(why) => Outcome::refuse(format!("check-history-quiz: {why}\n")),
    }
}

#[cfg(test)]
mod tests;
