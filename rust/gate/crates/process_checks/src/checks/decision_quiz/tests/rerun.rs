// A run names its readers, and a rerun takes the reader and the grader alone, owed by a change to any file of the decision.

use std::path::Path;

use super::super::{owed, step, Step};
use super::{answers_for, at, ident, quiz, transcript, QUESTIONS};
use crate::checks::process_idents::DIR;
use crate::checks::tests::{held, put};

fn with<'a>(s: Step<'a>, readers: &'a str) -> Step<'a> {
    Step {
        readers: Some(readers),
        ..s
    }
}

// A first run of `SOME_RULE` carried to its record, both readers answering and the grader grading.
fn first_run(root: &Path, out: &Path, stamp: &str) {
    put(out, "writer/questions.md", QUESTIONS);
    step(&at(root, "SOME_RULE", out, stamp, None)).unwrap();
    for r in ["reader", "no-history"] {
        answers_for(out, r);
    }
    step(&at(root, "SOME_RULE", out, stamp, None)).unwrap();
    put(out, "grader/grades.md", "## Q1\nreader: right\nno-history: cannot tell\n\n## Q2\nreader: right\nno-history: cannot tell\n");
    step(&at(root, "SOME_RULE", out, stamp, None)).unwrap();
    for id in ["a", "b", "c"] {
        transcript(out, id);
    }
    step(&at(
        root,
        "SOME_RULE",
        out,
        stamp,
        Some("reader=a no-history=b grader=c"),
    ))
    .unwrap();
}

// Asserts DECISION_TESTED_BY_BLIND_QUIZ.rerun_on_change.
#[test]
fn a_rerun_takes_the_reader_and_grader_alone_and_is_owed_by_any_file_of_the_decision() {
    let root = held("dq-rerun");
    let out = root.join("bundles");
    ident(&root, "SOME_RULE");
    let first = "2026-12-11T10-00-00Z";
    put(&out, "writer/questions.md", QUESTIONS);
    step(&at(&root, "SOME_RULE", &out, first, None)).unwrap();
    // an open run's readers stand: READERS= names a new run's
    let other = step(&with(at(&root, "SOME_RULE", &out, first, None), "reader")).unwrap_err();
    assert!(other.contains("names a new run's readers"), "{other}");
    step(&with(
        at(&root, "SOME_RULE", &out, first, None),
        "reader no-history",
    ))
    .unwrap();
    first_run(&root, &out, first);

    // nothing changed: no rerun; a measurement's run is not a file of the decision
    let second = "2026-12-12T10-00-00Z";
    put(
        &root,
        &format!("{DIR}/SOME_RULE/measurements/results/2026-12-09T08-13-54Z/counts.tsv"),
        "a\t2\n",
    );
    let same = step(&at(&root, "SOME_RULE", &out, second, None)).unwrap_err();
    assert!(same.contains("already quizzed these files"), "{same}");
    // ident.json changed: a rerun, the reader alone
    put(
        &root,
        &format!("{DIR}/SOME_RULE/ident.json"),
        "{\"a\": 1}\n",
    );
    let said = step(&at(&root, "SOME_RULE", &out, second, None)).unwrap();
    assert!(
        said.contains("1 reader(s)") && !said.contains("no-history"),
        "{said}"
    );
    let run = quiz(&root, "SOME_RULE").join(second);
    let record: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(run.join("run.json")).unwrap()).unwrap();
    assert_eq!(record["readers"], serde_json::json!(["reader"]));
    assert!(record["files"]["ident.json"].is_string() && record["files"]["history.md"].is_string());

    answers_for(&out, "reader");
    let said = step(&at(&root, "SOME_RULE", &out, second, None)).unwrap();
    let typed = said.contains("dispatch the grader, a `decision-quiz-grader` agent, on");
    assert!(typed, "{said}");
    let grader = std::fs::read_to_string(out.join("grader/bundle.md")).unwrap();
    assert!(grader.contains("reader: <grade>") && !grader.contains("no-history"));
    assert!(!out.join("grader/answers/no-history.md").exists());
    // the grader's grades land in the run, taken in from its bundle
    put(
        &out,
        "grader/grades.md",
        "## Q1\nreader: right\n\n## Q2\nreader: confidently wrong\n",
    );
    let said = step(&at(&root, "SOME_RULE", &out, second, None)).unwrap();
    assert!(run.join("grades.md").is_file());
    assert!(
        said.contains("AGENTS=\"writer=<agent id> reader=<agent id> grader=<agent id>\""),
        "{said}"
    );
    let said = step(&at(
        &root,
        "SOME_RULE",
        &out,
        second,
        Some("reader=a grader=c"),
    ))
    .unwrap();
    assert!(said.contains("recorded"), "{said}");
    let summary = std::fs::read_to_string(run.join("summary.md")).unwrap();
    assert!(
        summary.contains("FAIL - confidently wrong: Q2")
            && summary.contains("1 scenario, 1 history"),
        "{summary}"
    );
    assert!(!std::fs::read_to_string(run.join("tokens.tsv"))
        .unwrap()
        .contains("no-history"));

    // the questions changed: owed again
    let third = "2026-12-13T10-00-00Z";
    let stored = quiz(&root, "SOME_RULE").join("questions.md");
    std::fs::write(
        &stored,
        QUESTIONS.replace("Every git form.", "Each git form."),
    )
    .unwrap();
    let said = step(&at(&root, "SOME_RULE", &out, third, None)).unwrap();
    assert!(said.contains(&format!("{third}/ started")), "{said}");
}

// Asserts DECISION_TESTED_BY_BLIND_QUIZ.readers_see_files_alone.
#[test]
fn a_run_s_readers_are_the_known_three_and_a_first_run_keeps_its_control() {
    let root = held("dq-readers");
    let out = root.join("bundles");
    ident(&root, "SOME_RULE");
    put(&out, "writer/questions.md", QUESTIONS);
    let s = "2026-12-11T10-00-00Z";
    for (readers, why) in [
        ("reader bogus", "READERS= names \"bogus\""),
        ("no-history", "leaves out reader"),
        ("reader no-history full-source", "the pilot's alone"),
        ("reader", "a first run keeps the no-history control"),
    ] {
        let refused = step(&with(at(&root, "SOME_RULE", &out, s, None), readers)).unwrap_err();
        assert!(refused.contains(why), "{readers}: {refused}");
    }
    let said = step(&with(
        at(&root, "SOME_RULE", &out, s, None),
        "reader,no-history",
    ))
    .unwrap();
    assert!(said.contains("2 reader(s)"), "{said}");
    // a rerun may still name the control
    let quiz = quiz(&root, "SOME_RULE");
    std::fs::write(quiz.join(s).join("summary.md"), "closed\n").unwrap();
    put(
        &root,
        &format!("{DIR}/SOME_RULE/history.md"),
        "- 2026-12-12: changed.\n",
    );
    let said = step(&with(
        at(&root, "SOME_RULE", &out, "2026-12-11T10-00-01Z", None),
        "reader no-history",
    ))
    .unwrap();
    assert!(said.contains("2 reader(s)"), "{said}");
}

// Asserts DECISION_TESTED_BY_BLIND_QUIZ.rerun_on_change.
#[test]
fn a_run_recorded_before_its_files_were_kept_is_followed_by_a_rerun() {
    let files = serde_json::json!({"history.md": "h1"});
    let now = serde_json::json!({"files": files, "questions_md": "q1"});
    // a record that keeps no files: whether they changed cannot be told, so a rerun is owed
    assert!(owed(
        &serde_json::json!({"history_md": "h1", "questions_md": "q1"}),
        &now
    ));
    assert!(!owed(&now, &now));
    assert!(owed(
        &serde_json::json!({"files": {"history.md": "h0"}, "questions_md": "q1"}),
        &now
    ));
    assert!(owed(
        &serde_json::json!({"files": files, "questions_md": "q0"}),
        &now
    ));
}
