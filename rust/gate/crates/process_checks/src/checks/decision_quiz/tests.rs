// The decision quiz from its writer's bundle to its recorded run, on a scratch repository.

use karo_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};

use super::{cli, latest, readers_of, stamp_form, step, Reader, Step, PILOT};
use crate::checks::process_idents::DIR;
use crate::checks::tests::{held, put};

mod agents;
mod blind;
mod form;
mod parts;
mod rerun;
mod scenario;
mod trace;

// Two questions, their key's first answer a string no reader's bundle may hold.
const QUESTIONS: &str = "# SOME_RULE: the decision quiz

sources:
- specs/open/features/461-x/tasks.md
- specs/open/features/461-x/request.md

## Q1
question: Why may the session not edit a file itself,
  as it once did?
answer: KEY-ONE the GM wanted it to orchestrate.
source: 461 T129's task line

## Q2
kind: scenario
question: Which git writes are judged?
answer: Every git form.
source: 461 T148's task line
";

const HISTORY: &str = "- 2026-12-01: HISTORY-SAYS-SO.\n";

// An old-layout ident with its history, a run of its measure and a task line naming it.
fn ident(root: &Path, name: &str) {
    put(
        root,
        &format!("{DIR}/{name}/decision.md"),
        "# The decision\n",
    );
    put(root, &format!("{DIR}/{name}/history.md"), HISTORY);
    // an older part of its history, held from the control and the writer as history.md is
    put(
        root,
        &format!("{DIR}/{name}/history/01.md"),
        "- 2026-11-30: PART-SAYS-SO 461 T7.\n",
    );
    put(root, &format!("{DIR}/{name}/ident.json"), "{}\n");
    put(
        root,
        &format!("{DIR}/{name}/measurements/results/2026-12-09T08-13-54Z/counts.tsv"),
        "a\t1\n",
    );
    task_files(
        &root.join("specs/open/features/461-x"),
        &format!("- [x] T129 {name} built\n"),
    );
    put(
        root,
        "specs/open/features/461-x/request.md",
        &format!("> {name}, said the GM\n"),
    );
    put(
        root,
        "specs/open/features/461-x/arbiter.jsonl",
        &format!("{{\"ident\": \"{name}\"}}\n"),
    );
    put(
        root,
        "specs/open/features/461-x/plan.md",
        &format!("{name}\n"),
    );
}

fn at<'a>(
    root: &'a Path,
    ident: &'a str,
    out: &Path,
    stamp: &str,
    agents: Option<&'a str>,
) -> Step<'a> {
    // a blind writer's transcript naming the bundle, laid once so a test's own later one is the newest
    if !out
        .join("transcripts/p/s/subagents/agent-blind.jsonl")
        .exists()
    {
        blind::writer_transcript(out, "blind", super::WRITER, &[]);
    }
    Step {
        root,
        ident,
        out: out.to_path_buf(),
        stamp: stamp.to_owned(),
        agents,
        readers: None,
        writer: None,
        transcripts: out.join("transcripts"),
    }
}

// Every file under `dir`, its path and text.
fn texts(dir: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(texts(&path));
        } else {
            out.push((
                path.display().to_string(),
                std::fs::read_to_string(&path).unwrap(),
            ));
        }
    }
    out
}

// A finished agent's transcript: one call of known usage.
fn transcript(out: &Path, id: &str) {
    let line = |t: &str| {
        format!("{{\"timestamp\": \"2026-12-11T10:00:{t}Z\", \"requestId\": \"r1\", \"message\": {{\"role\": \"assistant\", \"usage\": {{\"input_tokens\": 10, \"cache_read_input_tokens\": 100, \"cache_creation_input_tokens\": 5, \"output_tokens\": 7}}}}}}\n")
    };
    put(
        out,
        &format!("transcripts/p/s/subagents/agent-{id}.jsonl"),
        &(line("00") + &line("30")),
    );
}

// A reader's answers to QUESTIONS' two, written in its bundle.
fn answers_for(out: &Path, reader: &str) {
    put(
        out,
        &format!("{reader}/answers.md"),
        "## Q1\nanswer: x\n\n## Q2\nanswer: y\n",
    );
}

fn quiz(root: &Path, name: &str) -> PathBuf {
    root.join(format!("{DIR}/{name}/measurements/quiz"))
}

// Asserts DECISION_TESTED_BY_BLIND_QUIZ.key_from_sources, DECISION_TESTED_BY_BLIND_QUIZ.readers_see_files_alone and DECISION_TESTED_BY_BLIND_QUIZ.rerun_on_change.
#[test]
fn a_quiz_runs_from_its_writer_to_its_recorded_run_and_reruns_on_a_changed_history_with_its_reader_alone(
) {
    let root = held("hq-flow");
    let out = root.join("bundles");
    ident(&root, "SOME_RULE");
    let first = "2026-12-11T10-00-00Z";

    // (1) the writer's bundle: the sources by kind, in order; the agents not yet recordable
    let said = step(&at(&root, "SOME_RULE", &out, first, None)).unwrap();
    let typed = said.contains("dispatch the question-writer, a `decision-quiz-writer` agent, on");
    assert!(typed, "{said}");
    let bundle = std::fs::read_to_string(out.join("writer/bundle.md")).unwrap();
    let order: Vec<usize> = [
        "specs/open/features/461-x/tasks/closed/F461.T129.md",
        "specs/open/features/461-x/request.md",
        "specs/open/features/461-x/arbiter.jsonl",
        "specs/open/features/461-x/plan.md",
    ]
    .iter()
    .map(|f| bundle.find(f).unwrap())
    .collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{bundle}");
    assert!(bundle.contains("only record") && !bundle.contains("HISTORY-SAYS-SO"));
    assert!(!bundle.contains("- 461 T7:"), "{bundle}");
    let early = step(&at(&root, "SOME_RULE", &out, first, Some("reader=a"))).unwrap_err();
    assert!(early.contains("has no run to record"), "{early}");

    // a draft not well formed is refused, left in the bundle
    put(&out, "writer/questions.md", "## Q1\nquestion: a?\n");
    let bad = step(&at(&root, "SOME_RULE", &out, first, None)).unwrap_err();
    assert!(bad.contains("is not yet well formed") && bad.contains("names no source read"));
    assert!(!quiz(&root, "SOME_RULE").join("questions.md").exists());

    // (2) taken in, a run started with the two readers' bundles
    put(&out, "writer/questions.md", QUESTIONS);
    let said = step(&at(&root, "SOME_RULE", &out, first, None)).unwrap();
    assert!(
        said.contains("questions.md taken in")
            && said.contains(&format!("{first}/ started - 2 question(s), 2 reader(s)")),
    );
    assert!(
        said.contains("dispatch the reader, a `decision-quiz-reader` agent, on")
            && said.contains("dispatch the no-history, a `decision-quiz-reader` agent, on")
            && !said.contains("full-source"),
    );
    let run = quiz(&root, "SOME_RULE").join(first);
    let record: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(run.join("run.json")).unwrap()).unwrap();
    assert_eq!(
        record["readers"],
        serde_json::json!(["reader", "no-history"])
    );
    for (path, text) in texts(&out.join("reader"))
        .into_iter()
        .chain(texts(&out.join("no-history")))
    {
        assert!(!text.contains("KEY-ONE") && !text.contains("461 T129"));
        assert!(!path.contains("/quiz"), "{path}");
    }
    assert!(out.join("reader/ident/history.md").exists());
    assert!(out
        .join("reader/ident/measurements/results/2026-12-09T08-13-54Z/counts.tsv")
        .exists());
    assert!(!out.join("no-history/ident/history.md").exists());
    assert!(out.join("reader/ident/history/01.md").exists());
    assert!(!out.join("no-history/ident/history/01.md").exists());
    // the bundle names each file ident/ holds, ident.json's triggers among them, never the held-back
    let told = std::fs::read_to_string(out.join("reader/bundle.md")).unwrap();
    for file in [
        "decision.md",
        "history.md",
        "ident.json",
        "measurements/results/2026-12-09T08-13-54Z/counts.tsv",
    ] {
        assert!(told.contains(&format!("- ident/{file}\n")), "{told}");
    }
    let control = std::fs::read_to_string(out.join("no-history/bundle.md")).unwrap();
    let listed = control.contains("- ident/ident.json\n") && !control.contains("ident/history.md");
    assert!(listed, "{control}");
    let blind = std::fs::read_to_string(out.join("reader/questions.md")).unwrap();
    assert!(blind.contains("## Q2\nquestion: Which git writes are judged?"));

    answers_then_grades(&root, &out, first);
    recorded(&root, &out, first, &run);

    // a rerun only once history.md changes, its questions reused
    let again = step(&at(&root, "SOME_RULE", &out, "2026-12-12T10-00-00Z", None)).unwrap_err();
    assert!(again.contains("already quizzed these files"), "{again}");
    put(
        &root,
        &format!("{DIR}/SOME_RULE/history.md"),
        "- 2026-12-12: changed.\n",
    );
    let said = step(&at(&root, "SOME_RULE", &out, "2026-12-12T10-00-00Z", None)).unwrap();
    assert!(said.contains("2026-12-12T10-00-00Z/ started") && !said.contains("taken in"));
    // a rerun's readers: the reader alone
    let alone = said.contains("1 reader(s)") && !said.contains("no-history");
    assert!(alone, "{said}");
    // a new run's bundles start empty
    let stale = out.join("reader/answers.md");
    assert!(!stale.exists());
}

// Steps (3) and (4) of the flow above: the readers' answers, then the grades, taken in.
fn answers_then_grades(root: &Path, out: &Path, first: &str) {
    // (3) a reader still owed is named again, its bundle written again where it went
    std::fs::remove_file(out.join("no-history/bundle.md")).unwrap();
    let said = step(&at(root, "SOME_RULE", out, first, None)).unwrap();
    assert!(
        said.contains("dispatch the reader, a `decision-quiz-reader` agent, on")
            && said.contains("dispatch the no-history, a `decision-quiz-reader` agent, on")
    );
    assert!(out.join("no-history/bundle.md").exists());
    let owed = step(&at(root, "SOME_RULE", out, first, Some("reader=a"))).unwrap_err();
    assert!(owed.contains("still owes 2 reader(s)' answers"), "{owed}");
    put(out, "reader/answers.md", "## Q1\nanswer: cannot tell\n");
    let incomplete = step(&at(root, "SOME_RULE", out, first, None)).unwrap_err();
    assert!(incomplete.contains("is not complete") && incomplete.contains("Q2 is not answered"));
    put(
        out,
        "reader/answers.md",
        "## Q1\nanswer: READER-ONE\n\n## Q2\nanswer: every form\n",
    );
    let said = step(&at(root, "SOME_RULE", out, first, None)).unwrap();
    assert!(
        said.contains("answers-reader.md taken in")
            && said.contains("dispatch the no-history, a `decision-quiz-reader` agent, on"),
    );
    put(
        out,
        "no-history/answers.md",
        "## Q1\nanswer: cannot tell\n\n## Q2\nanswer: cannot tell\n",
    );
    let said = step(&at(root, "SOME_RULE", out, first, None)).unwrap();
    assert!(
        said.contains("answers-no-history.md taken in")
            && said.contains("dispatch the grader, a `decision-quiz-grader` agent, on"),
    );
    let grader = texts(&out.join("grader"));
    assert!(
        grader.iter().any(|(_, t)| t.contains("KEY-ONE"))
            && grader.iter().any(|(_, t)| t.contains("READER-ONE"))
    );
    assert!(grader.iter().all(|(p, _)| !p.contains("/ident/")));
    let ungraded = step(&at(root, "SOME_RULE", out, first, Some("reader=a"))).unwrap_err();
    assert!(ungraded.contains("has no grades yet"), "{ungraded}");

    // (4) the grades taken in once complete
    put(out, "grader/grades.md", "## Q1\nreader: right\n");
    let bad = step(&at(root, "SOME_RULE", out, first, None)).unwrap_err();
    assert!(bad.contains("no-history grade is \"\"") && bad.contains("Q2 is not graded"));
    put(out, "grader/grades.md", "## Q1\nreader: confidently wrong\nno-history: cannot tell\n\n## Q2\nreader: right\nno-history: cannot tell\n");
    let said = step(&at(root, "SOME_RULE", out, first, None)).unwrap();
    assert!(said.contains("grades.md taken in") && said.contains("AGENTS=\"writer=<agent id> reader=<agent id> no-history=<agent id> grader=<agent id>\""), "{said}");
}

// Step (5) of the flow above: the run recorded, each agent's tokens and the scores.
fn recorded(root: &Path, out: &Path, first: &str, run: &Path) {
    // (5) recorded: each agent's tokens and the scores
    let wrong = step(&at(root, "SOME_RULE", out, first, Some("reader"))).unwrap_err();
    assert!(wrong.contains("AGENTS= names \"reader\""), "{wrong}");
    let short = step(&at(
        root,
        "SOME_RULE",
        out,
        first,
        Some("reader=a no-history=b"),
    ))
    .unwrap_err();
    assert!(short.contains("names no agent for grader"), "{short}");
    // grades edited after they were taken in are refused at the record
    let kept = run.join("grades.md");
    let before = std::fs::read_to_string(&kept).unwrap();
    std::fs::write(&kept, "## Q1\nreader: right\n").unwrap();
    let edited = step(&at(
        root,
        "SOME_RULE",
        out,
        first,
        Some("writer=w reader=a no-history=b grader=c"),
    ))
    .unwrap_err();
    assert!(edited.contains("grades.md is not complete"), "{edited}");
    std::fs::write(&kept, before).unwrap();
    let lost = step(&at(
        root,
        "SOME_RULE",
        out,
        first,
        Some("reader=a no-history=b grader=c"),
    ))
    .unwrap_err();
    assert!(lost.contains("no transcript for the reader's agent a"));
    for id in ["w", "a", "b", "c"] {
        transcript(out, id);
    }
    let said = step(&at(
        root,
        "SOME_RULE",
        out,
        first,
        Some("writer=w reader=a no-history=b grader=c"),
    ))
    .unwrap();
    assert!(said.contains("recorded - tokens.tsv and summary.md written"));
    let tokens = std::fs::read_to_string(run.join("tokens.tsv")).unwrap();
    assert!(
        tokens.contains("writer\tw\t1\t115\t100\t5\t7\t122\t30\n")
            && tokens.contains("grader\tc\t"),
    );
    let summary = std::fs::read_to_string(run.join("summary.md")).unwrap();
    assert!(
        summary.contains("| reader | 1 | 0 | 1 |")
            && summary.contains("| no-history | 0 | 2 | 0 |"),
    );
    assert!(summary.contains("| grader | c | 115 | 7 | 122 |"));
}

#[test]
fn an_open_run_refuses_changed_questions_and_a_second_start_in_one_second() {
    let root = held("hq-changed");
    let out = root.join("bundles");
    ident(&root, "SOME_RULE");
    // a refs.json no reader can parse is copied as it stands; a file that is no text is not copied
    put(&root, &format!("{DIR}/SOME_RULE/refs.json"), "not json\n");
    std::fs::write(
        root.join(format!("{DIR}/SOME_RULE/measurements/blob.bin")),
        [0xff, 0xfe],
    )
    .unwrap();
    put(&out, "writer/questions.md", QUESTIONS);
    step(&at(&root, "SOME_RULE", &out, "2026-12-11T10-00-00Z", None)).unwrap();
    assert_eq!(
        std::fs::read_to_string(out.join("reader/ident/refs.json")).unwrap(),
        "not json\n"
    );
    assert!(!out.join("reader/ident/measurements/blob.bin").exists());
    let opened = step(&at(
        &root,
        "SOME_RULE",
        &out,
        "2026-12-11T10-00-00Z",
        Some("reader=a"),
    ))
    .unwrap_err();
    assert!(opened.contains("still owes"), "{opened}");
    let stored = quiz(&root, "SOME_RULE").join("questions.md");
    std::fs::write(&stored, QUESTIONS.replace("Every git form.", "Some.")).unwrap();
    let changed = step(&at(&root, "SOME_RULE", &out, "2026-12-11T10-00-00Z", None)).unwrap_err();
    assert!(changed.contains("questions.md changed since"), "{changed}");
    std::fs::write(&stored, "## Q1\n").unwrap();
    let broken = step(&at(&root, "SOME_RULE", &out, "2026-12-11T10-00-00Z", None)).unwrap_err();
    assert!(broken.contains("questions.md is not well formed"));
    // a run whose summary stands is closed; a start in its own second is refused, and AGENTS= with no open run
    std::fs::write(&stored, QUESTIONS).unwrap();
    let run = quiz(&root, "SOME_RULE").join("2026-12-11T10-00-00Z");
    std::fs::write(run.join("summary.md"), "closed\n").unwrap();
    std::fs::write(run.join("run.json"), "{}\n").unwrap();
    let same = step(&at(&root, "SOME_RULE", &out, "2026-12-11T10-00-00Z", None)).unwrap_err();
    assert!(same.contains("already stands"), "{same}");
    let none = step(&at(
        &root,
        "SOME_RULE",
        &out,
        "2026-12-11T10-00-01Z",
        Some("reader=a"),
    ))
    .unwrap_err();
    assert!(none.contains("has no open run to record"), "{none}");
}

// Asserts DECISION_TESTED_BY_BLIND_QUIZ.readers_see_files_alone.
#[test]
fn the_pilot_alone_takes_the_full_source_control_and_a_new_layout_ident_its_refs_written_again() {
    let root = held("hq-pilot");
    let out = root.join("bundles");
    let dir = format!("{DIR}/{PILOT}");
    put(
        &root,
        &format!("{dir}/CLAUDE.md"),
        "The summary.\n\nThe rule.\n",
    );
    put(&root, &format!("{dir}/why.md"), "Why.\n");
    put(
        &root,
        &format!("{dir}/history.md"),
        "- 2026-12-08: chosen in 483 T06.\n",
    );
    put(&root, &format!("{dir}/ident.json"), "{}\n");
    let said = step(&at(&root, PILOT, &out, "2026-12-11T10-00-00Z", None)).unwrap();
    let bundle = std::fs::read_to_string(out.join("writer/bundle.md")).unwrap();
    assert!(
        said.contains("question-writer")
            && bundle.contains("This is the pilot")
            && bundle.contains("- none found"),
    );
    put(
        &out,
        "writer/questions.md",
        &QUESTIONS
            .replace(
                "source: 461 T129's task line",
                "source: the transcript of 2026-12-01",
            )
            .replace(
                "- specs/open/features/461-x/request.md",
                &format!("- specs/open/features/461-x/request.md\n- {dir}/why.md"),
            ),
    );
    let said = step(&at(&root, PILOT, &out, "2026-12-11T10-00-00Z", None)).unwrap();
    assert!(
        said.contains("3 reader(s)")
            && said.contains("dispatch the full-source, a `decision-quiz-reader` agent, on")
    );
    assert!(said.contains("refs.json"), "{said}");
    let refs = std::fs::read_to_string(root.join(format!("{dir}/refs.json"))).unwrap();
    assert!(refs.contains("measurements/quiz/questions.md") && refs.contains("461 T148"));
    let seen = std::fs::read_to_string(out.join("reader/ident/refs.json")).unwrap();
    assert!(!seen.contains("quiz") && seen.contains("483 T06"), "{seen}");
    let control = std::fs::read_to_string(out.join("no-history/ident/refs.json")).unwrap();
    assert!(!control.contains("483 T06"), "{control}");
    let full = std::fs::read_to_string(out.join("full-source/bundle.md")).unwrap();
    assert!(
        full.contains("- specs/open/features/461-x/request.md")
            && full.contains("and those sources")
    );
    // a source inside the decision's directory is read in ident/, never where it stands
    assert!(!full.contains(&format!("- {dir}/why.md")), "{full}");
    for r in ["reader", "no-history", "full-source"] {
        put(
            &out,
            &format!("{r}/answers.md"),
            "## Q1\nanswer: x\n\n## Q2\nanswer: y\n",
        );
    }
    step(&at(&root, PILOT, &out, "2026-12-11T10-00-00Z", None)).unwrap();
    let grader = std::fs::read_to_string(out.join("grader/bundle.md")).unwrap();
    assert!(grader.contains("full-source: <grade>") && grader.contains("the ceiling"));
    // recorded with no writer named: its questions were written for an earlier run
    put(&out, "grader/grades.md", "## Q1\nreader: right\nno-history: right\nfull-source: right\n\n## Q2\nreader: right\nno-history: right\nfull-source: right\n");
    for id in ["a", "b", "c", "d"] {
        transcript(&out, id);
    }
    step(&at(
        &root,
        PILOT,
        &out,
        "2026-12-11T10-00-00Z",
        Some("reader=a no-history=b full-source=c grader=d"),
    ))
    .unwrap();
    let tokens =
        std::fs::read_to_string(quiz(&root, PILOT).join("2026-12-11T10-00-00Z/tokens.tsv"))
            .unwrap();
    assert!(!tokens.contains("writer") && tokens.contains("full-source\tc\t"));
}

#[test]
fn an_ident_with_no_history_or_no_ident_name_is_refused() {
    let root = held("hq-refused");
    let out = root.join("bundles");
    let bad = step(&at(&root, "lower", &out, "s", None)).unwrap_err();
    assert!(bad.contains("is not an ident"), "{bad}");
    let bare = step(&at(&root, "SOME_RULE", &out, "s", None)).unwrap_err();
    assert!(bare.contains("holds no history.md"), "{bare}");
}

#[test]
fn the_helpers_read_run_names_and_records_as_written() {
    assert!(stamp_form("2026-12-11T10-00-00Z"));
    assert!(
        !stamp_form("2026-12-11T10:00:00Z")
            && !stamp_form("2026-12-11")
            && !stamp_form("2026-12-11X10-00-00Z")
    );
    let root = held("hq-helpers");
    std::fs::create_dir_all(root.join("2026-12-11T10-00-00Z")).unwrap();
    std::fs::write(root.join("2026-12-12T10-00-00Z"), "a file, no run").unwrap();
    let (name, _, record) = latest(&root).unwrap();
    assert_eq!(name, "2026-12-11T10-00-00Z");
    assert!(record.is_null());
    assert_eq!(readers_of(&record, PILOT).len(), 3);
    assert_eq!(
        readers_of(&serde_json::json!({"readers": ["no-history", "x"]}), PILOT),
        [Reader::NoHistory]
    );
}

#[test]
fn the_command_line_steps_the_quiz_and_names_its_usage() {
    let root = held("hq-cli");
    ident(&root, "SOME_RULE");
    let r = root.display().to_string();
    let out = root.join("b").display().to_string();
    let words = |w: &[&str]| w.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(cli(&words(&["SOME_RULE"])).code, 2);
    assert_eq!(cli(&words(&["SOME_RULE", &r, "--bogus"])).code, 2);
    let done = cli(&words(&[
        "SOME_RULE",
        &r,
        "--out",
        &out,
        "--agents",
        "",
        "--writer",
        "",
        "--readers",
        "",
        "--transcripts",
        &out,
    ]));
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(done.stdout.contains("question-writer"));
    // no --out: the bundles under the git common directory
    let done = cli(&words(&["SOME_RULE", &r]));
    assert!(done
        .stdout
        .contains(".git/karo-decision-quiz/SOME_RULE/writer/bundle.md"));
    let refused = cli(&words(&["lower", &r, "--out", &out]));
    assert!(refused.code == 1 && refused.stderr.starts_with("check-decision-quiz: "));
    let nowhere = crate::checks::scratch("hq-nogit");
    let lost = cli(&words(&["SOME_RULE", &nowhere.display().to_string()]));
    assert!(lost.code == 1 && lost.stderr.contains("is in no git repository"));
}

// A file whose directory cannot be made is refused with its path.
#[test]
fn a_file_that_cannot_be_written_is_named() {
    let root = held("hq-write");
    put(&root, "plain", "a file\n");
    let said = super::write(&root.join("plain/under.md"), "x").unwrap_err();
    assert!(said.contains("plain/under.md cannot be written"), "{said}");
}

// A run whose `run.json` names no blind reader (a hand-edited readers list) is summed with no bar line: the bar is the blind
// reader's answers alone.
// Asserts DECISION_TESTED_BY_BLIND_QUIZ.graded_on_key_alone.
#[test]
fn a_run_without_the_blind_reader_states_no_bar() {
    let questions = [super::form::Question {
        id: "Q1".to_owned(),
        text: "Why?".to_owned(),
        kind: super::form::Kind::History,
    }];
    let tokens = super::record::Tokens {
        rows: Vec::new(),
        tsv: String::new(),
    };
    let graded = [vec![super::form::GRADES[2]]];
    let said = super::record::summary(
        "SOME_RULE",
        "q/2026-12-12T00-00-00Z",
        (&[Reader::NoHistory], &questions),
        &graded,
        &tokens,
    );
    assert!(said.contains("| no-history |"), "{said}");
    assert!(!said.contains("The bar"), "{said}");
}
