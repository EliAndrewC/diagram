// `karo-gate check decision-quiz <IDENT> <ROOT>`, behind `make decision-quiz IDENT=`: the decision quiz of one ident, each run of
// the command taking it as far as it goes before an agent's work is wanted.
//
// The quiz tests whether a process decision's directory conveys enough about the decision and its rules for a later session not to
// misunderstand them. A question-writer writes questions and their answer key from the source: task lines, request.md and arbiter
// rulings first, transcripts only for the pilot or where one is an answer's only record. It never writes them from history.md, or
// the quiz would measure history.md against itself. About half the questions are scenarios on the rules themselves (given a
// situation, what the guard does, which escape applies, what to do instead), keyed to the rule's exit in the code citing it and to
// its task lines, never to the decision's own files; `form.rs` and `intake.rs` check this. Blind readers then answer from the
// ident's directory alone, each answering or saying it cannot tell: one with the directory whole, a control without history.md, and
// on the pilot alone a control with the full source. A separate grader scores each answer right, cannot tell or confidently wrong.
// The session dispatches these agents: this tool writes each one's bundle, names the defined type it is dispatched as ([`WRITER`],
// [`READER`], [`GRADER`]), takes in what it wrote and records the run.
//
// The steps:
//
// (1) With no `measurements/quiz/questions.md`, the writer's bundle is written, its source the `specs/` files naming the ident and
//     the tasks `trace.rs` traces from before it had a name; once the questions are written and well formed (`form.rs`), they are
//     taken in.
// (2) A run is started: `measurements/quiz/<UTC>Z/run.json` records the decision's files and the questions it read, by blob, and
//     its readers (`runs.rs`), and the readers' bundles are written.
// (3) Each reader's answers are taken in, once complete, as `answers-<reader>.md`; then the grader's bundle is written.
// (4) Its `grades.md` is taken in.
// (5) With `AGENTS=`, each agent's token counts (`tokens.tsv`, its transcript read as `make review-cost` reads one) and the scores
//     (`summary.md`) are recorded, which closes the run.
//
// A closed run is followed by another once a file of the decision or its questions change (`runs.rs`), the stored questions reused;
// a stored set short of scenarios is first given more (`intake.rs`). A run stands outside `measurements/results/` and no history.md
// entry lists it, since a quiz tests a record and informs no decision that an entry weighs. The questions, answers and grades are
// stored in parts within the md-size bar and read back whole (`parts.rs`).
//
// Every bundle is written outside the tree, under the git common directory (`karo-decision-quiz/<IDENT>/<role>/`), so that no
// reader's files sit beside the answer key and no copy of the directory is committed. A new-layout ident's `refs.json` is written
// again after each change to its directory, as `make process-refs` writes it, since the quiz's files are the ident's own files.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use karo_os::spawn;
use serde_json::{json, Value};

use super::process_coverage::ledger::ident_form;
use super::process_idents::DIR;
use super::Outcome;

mod blind;
pub(super) mod bundles;
pub mod form;
mod intake;
mod parts;
mod record;
mod runs;
mod trace;

use runs::owed;

pub const USAGE_LOG_TOOL: &str = "check-decision-quiz";

// The defined agent types the quiz's roles are dispatched as, each a file of `.claude/agents/` with its tools and the model and
// effort of its row in `.settings/agent-models.json`. The question-writer and the grader judge; every reader reads, with Read and Write
// alone, so that a blind reader cannot search the repository for its key. A `general-purpose` agent would carry the root CLAUDE.md and
// every tool, its model the dispatcher's choice each time.
pub const WRITER: &str = "decision-quiz-writer";
// The readers' type: the reader, the no-history control and the pilot's full-source control.
// PROCESS: DECISION_TESTED_BY_BLIND_QUIZ.readers_see_files_alone
pub const READER: &str = "decision-quiz-reader";
// PROCESS: DECISION_TESTED_BY_BLIND_QUIZ.graded_on_key_alone
pub const GRADER: &str = "decision-quiz-grader";

// A dispatch line's ask: the role, the type it is dispatched as, and its bundle.
fn dispatch(role: &str, kind: &str, bundle: &Path) -> String {
    format!(
        "dispatch the {role}, a `{kind}` agent, on {}",
        bundle.display()
    )
}

// The pilot, the one ident whose quiz has the full-source control: that control costs too much to run on every ident.
// PROCESS: DECISION_TESTED_BY_BLIND_QUIZ.readers_see_files_alone
pub const PILOT: &str = "COORDINATOR_ONLY_ORCHESTRATES";

// A reader of the quiz, by what its bundle lets it read.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reader {
    // The blind reader: the ident's directory whole.
    Blind,
    // The control: the directory without history.md.
    NoHistory,
    // The pilot's second control: the directory and the full source.
    FullSource,
}

impl Reader {
    const ALL: [Self; 3] = [Self::Blind, Self::NoHistory, Self::FullSource];

    // Its role's word: its bundle's directory, its grade's key, its answers' file.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Blind => "reader",
            Self::NoHistory => "no-history",
            Self::FullSource => "full-source",
        }
    }

    // The defined agent type its bundle is dispatched to: one for every reader, its bundle saying what it may read.
    #[must_use]
    pub fn agent(self) -> &'static str {
        match self {
            Self::Blind | Self::NoHistory | Self::FullSource => READER,
        }
    }

    fn parse(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.word() == word)
    }

    fn of(ident: &str) -> Vec<Self> {
        if ident == PILOT {
            vec![Self::Blind, Self::NoHistory, Self::FullSource]
        } else {
            vec![Self::Blind, Self::NoHistory]
        }
    }
}

// One step's inputs: the tree, the ident, where its bundles go, the time a new run is named for, the agents to record and where
// their transcripts are.
pub(super) struct Step<'a> {
    pub root: &'a Path,
    pub ident: &'a str,
    pub out: PathBuf,
    pub stamp: String,
    pub agents: Option<&'a str>,
    pub readers: Option<&'a str>,
    // The question-writer's agent (`WRITER=`), whose transcript `blind.rs` reads; none, the newest naming the writer's bundle.
    pub writer: Option<&'a str>,
    pub transcripts: PathBuf,
}

fn git(root: &Path, args: &[&str]) -> Option<String> {
    let done = spawn::output(Command::new("git").arg("-C").arg(root).args(args)).ok()?;
    done.status
        .success()
        .then(|| String::from_utf8_lossy(&done.stdout).trim().to_owned())
}

// A file's blob id as git would store it, the record of what a run read.
fn blob(root: &Path, path: &Path) -> String {
    git(root, &["hash-object", "--", &path.to_string_lossy()]).unwrap_or_default()
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    std::fs::create_dir_all(path.parent().unwrap_or(path))
        .and_then(|()| std::fs::write(path, text))
        .map_err(|e| format!("{} cannot be written: {e}", path.display()))
}

// A run's directory name, `YYYY-MM-DDTHH-MM-SSZ`, as `measurements/results/`'s runs are named.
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

// The latest run under `quiz`, by its name, with its `run.json`.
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

// A refusal's text with its problems, one a line.
fn problems(at: &str, list: &[String]) -> String {
    format!("{at}:\n  {}", list.join("\n  "))
}

// A new-layout ident's `refs.json` written again, as `make process-refs` writes it; an old-layout ident has none and is left.
fn refresh(root: &Path, ident: &str) -> String {
    let refs = super::process_idents::write_refs(root, ident);
    if refs.code == 0 {
        refs.stdout
    } else {
        String::new()
    }
}

// One step of the quiz (the module's header): what it did and what the session dispatches next.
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
    let citing = bundles::citing(&dir);
    if !stored.is_file() {
        let drafted = s.out.join("writer").join("questions.md");
        let Ok(text) = std::fs::read_to_string(&drafted) else {
            if s.agents.is_some() {
                return Err(format!("{ident}'s quiz has no run to record - AGENTS= closes a run once its grades are in"));
            }
            let bundle = bundles::writer(root, ident, &s.out, pilot, None)?;
            return Ok(format!(
                "decision-quiz: {ident} has no questions - {}; then make decision-quiz IDENT={ident} again\n",
                dispatch("question-writer", WRITER, &bundle)
            ));
        };
        blind::check(s)?;
        intake::check(&text, pilot, ident, &citing).map_err(|p| {
            problems(
                &format!(
                    "{} is not yet well formed - the question-writer mends it in its bundle",
                    drafted.display()
                ),
                &p,
            )
        })?;
        parts::write(&stored, &text)?;
        let _ = std::fs::remove_file(&drafted);
        // before the readers' bundles copy the directory: its refs.json names what the questions name
        said.push_str(&refresh(root, ident));
        let _ = writeln!(
            said,
            "decision-quiz: {quiz_rel}/questions.md taken in from {}",
            drafted.display()
        );
    }
    // the stored set read as questions, once as it stands and again after more are merged beside it
    let parse = |text: &str| {
        form::questions(text, pilot)
            .map_err(|p| problems(&format!("{quiz_rel}/questions.md is not well formed"), &p))
    };
    let mut text = parts::read(&stored).unwrap_or_default();
    let mut questions = parse(&text)?;
    let run = latest(&quiz).filter(|(_, d, _)| !d.join("summary.md").exists());
    if run.is_none() && form::short(&questions).is_some() {
        let at = (stored.as_path(), quiz_rel.as_str());
        match intake::more(s, pilot, &citing, at, &text, &questions)? {
            intake::More::Asked(next) => return Ok(said + &next),
            intake::More::Taken(took) => said.push_str(&took),
        }
        said.push_str(&refresh(root, ident));
        text = parts::read(&stored).unwrap_or_default();
        questions = parse(&text)?;
    }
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

// A new run started with its readers, their bundles written - refused where no file of the decision and none of its questions
// changed since the last run (`runs.rs`).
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
    let last = latest(quiz);
    let readers = runs::chosen(s.readers, ident, last.is_none())?;
    let text = parts::read(&quiz.join("questions.md")).unwrap_or_default();
    let record = json!({
        "files": runs::files(s.root, dir),
        "history_md": blob(s.root, &dir.join("history.md")),
        "questions_md": parts::blob(s.root, &text),
        "readers": readers.iter().map(|r| r.word()).collect::<Vec<_>>(),
    });
    // PROCESS: DECISION_TESTED_BY_BLIND_QUIZ.rerun_on_change
    if let Some((name, _, _)) = last.filter(|(_, _, before)| !owed(before, &record)) {
        return Err(format!("{quiz_rel}/{name} already quizzed these files - a rerun once a file of the decision (its CLAUDE.md, why.md, history.md, ident.json, decision.md or measurements/CLAUDE.md) or its questions change (spec US8 scenario 3)"));
    }
    let run_rel = format!("{quiz_rel}/{}", s.stamp);
    let run_dir = quiz.join(&s.stamp);
    if run_dir.exists() {
        return Err(format!("{run_rel}/ already stands - run again in a second"));
    }
    write(&run_dir.join("run.json"), &format!("{record}\n"))?;
    // a new run's grader starts empty: an earlier run's grades.md left in its bundle would be taken in as this run's
    let _ = std::fs::remove_dir_all(s.out.join("grader"));
    *touched = true;
    let sources = form::read(&text, &[]).sources;
    let mut said = format!(
        "decision-quiz: {run_rel}/ started - {} question(s), {} reader(s)\n",
        questions.len(),
        readers.len()
    );
    for reader in readers {
        let bundle = bundles::reader(ident, dir, &s.out, reader, questions, &sources)?;
        let _ = writeln!(
            said,
            "decision-quiz: {}",
            dispatch(reader.word(), reader.agent(), &bundle)
        );
    }
    let _ = writeln!(
        said,
        "decision-quiz: then make decision-quiz IDENT={ident} again"
    );
    Ok(said)
}

// `run.json`'s readers, the pilot's three or another ident's two where it names none it knows.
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

// An open run taken on: answers and grades taken in, the next bundle written, or the run recorded.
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
    if let Some(words) = s.readers {
        if runs::named(words)? != readers {
            let words: Vec<&str> = readers.iter().map(|r| r.word()).collect();
            return Err(format!("{at} is open with its readers ({}) - READERS= names a new run's readers: leave it off, or name the same", words.join(" ")));
        }
    }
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
            let _ = writeln!(said, "decision-quiz: {at}/answers-{word}.md taken in");
            continue;
        }
        let mut bundle = s.out.join(reader.word()).join("bundle.md");
        if !bundle.exists() {
            let sources = form::read(&text, &[]).sources;
            bundle = bundles::reader(ident, &dir, &s.out, *reader, questions, &sources)?;
        }
        owed.push(format!(
            "decision-quiz: {}\n",
            dispatch(reader.word(), reader.agent(), &bundle)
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
            return Ok(said
                + &format!(
                    "decision-quiz: {}; then make decision-quiz IDENT={ident} again\n",
                    dispatch("grader", GRADER, &bundle)
                ));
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
        let _ = writeln!(said, "decision-quiz: {at}/grades.md taken in");
    }
    Ok(said + &record_run(s, at, run_dir, questions, &readers, touched)?)
}

// A graded run recorded with `AGENTS=` (its `tokens.tsv` and `summary.md`), or the line asking for them.
fn record_run(
    s: &Step<'_>,
    at: &str,
    run_dir: &Path,
    questions: &[form::Question],
    readers: &[Reader],
    touched: &mut bool,
) -> Result<String, String> {
    let ident = s.ident;
    let grades = run_dir.join("grades.md");
    let Some(agents) = s.agents else {
        let roles: Vec<String> = ["writer"]
            .into_iter()
            .chain(readers.iter().map(|r| r.word()))
            .chain(["grader"])
            .map(|r| format!("{r}=<agent id>"))
            .collect();
        return Ok(format!("decision-quiz: {at} graded - record it: make decision-quiz IDENT={ident} AGENTS=\"{}\" (writer= where this run's questions were written for it)\n", roles.join(" ")));
    };
    let text = parts::read(&grades).unwrap_or_default();
    let marks = form::grades(&text, questions, readers)
        .map_err(|p| problems(&format!("{at}/grades.md is not complete"), &p))?;
    let tokens = record::tokens(agents, readers, &s.transcripts)?;
    write(&run_dir.join("tokens.tsv"), &tokens.tsv)?;
    write(
        &run_dir.join("summary.md"),
        &record::summary(ident, at, (readers, questions), &marks, &tokens),
    )?;
    *touched = true;
    Ok(format!(
        "decision-quiz: {at} recorded - tokens.tsv and summary.md written; commit the run\n"
    ))
}

// Where the bundles go with no `--out`: under the git common directory, outside every tree.
fn default_out(root: &Path, ident: &str) -> Result<PathBuf, String> {
    let common = git(
        root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )
    .ok_or_else(|| format!("{} is in no git repository", root.display()))?;
    // PROCESS: NONE - where a quiz's bundles are written
    Ok(PathBuf::from(common).join("karo-decision-quiz").join(ident))
}

const USAGE: &str = "usage: karo-gate check decision-quiz <IDENT> <ROOT> [--readers \"reader [no-history] [full-source]\"] [--agents \"<role>=<agent id> ...\"] [--writer <agent id>] [--out <dir>] [--transcripts <dir>]\n";

// `check decision-quiz <IDENT> <ROOT> ...`.
#[must_use]
pub fn cli(args: &[String]) -> Outcome {
    let mut words: Vec<&str> = Vec::new();
    let (mut agents, mut readers, mut writer, mut out, mut transcripts) =
        (None, None, None, None, None);
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        match a.as_str() {
            "--agents" => agents = rest.next().map(String::as_str),
            "--readers" => readers = rest.next().map(String::as_str),
            "--writer" => writer = rest.next().map(String::as_str),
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
        Err(why) => return Outcome::refuse(format!("check-decision-quiz: {why}\n")),
    };
    let transcripts = transcripts.unwrap_or_else(|| {
        PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".claude/projects")
    });
    let stamp = karo_gate_core::record::repo::utc_now().replace(':', "-");
    let s = Step {
        root,
        ident,
        out,
        stamp,
        agents: agents.filter(|a| !a.is_empty()),
        readers: readers.filter(|r| !r.is_empty()),
        writer: writer.filter(|w| !w.is_empty()),
        transcripts,
    };
    match step(&s) {
        Ok(said) => Outcome::out(said),
        Err(why) => Outcome::refuse(format!("check-decision-quiz: {why}\n")),
    }
}

#[cfg(test)]
mod tests;
