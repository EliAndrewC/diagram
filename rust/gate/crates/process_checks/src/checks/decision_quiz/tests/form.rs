// The quiz's three forms: the writer's questions, a reader's answers, the grader's grades.

use super::super::form::{answers, grades, questions, read};
use super::super::Reader;
use super::QUESTIONS;

fn problems(text: &str, pilot: bool) -> String {
    questions(text, pilot).err().unwrap_or_default().join("\n")
}

#[test]
fn well_formed_questions_are_read_with_their_continuation_lines() {
    let qs = questions(QUESTIONS, false).unwrap();
    assert_eq!(qs.len(), 2);
    assert_eq!(qs[0].id, "Q1");
    assert_eq!(
        qs[0].text,
        "Why may the session not edit a file itself, as it once did?"
    );
    let r = read(QUESTIONS, &["question", "answer", "source"]);
    assert_eq!(
        r.sources,
        [
            "specs/open/features/461-x/tasks.md",
            "specs/open/features/461-x/request.md"
        ]
    );
    assert_eq!(r.sections[1].get("answer"), "Every git form.");
    assert_eq!(r.sections[1].get("missing"), "");
}

#[test]
fn a_question_file_lacking_its_parts_is_refused_each_named() {
    let said = problems("prose\n", false);
    assert!(said.contains("names no source read"), "{said}");
    assert!(said.contains("holds no question"), "{said}");
    let said = problems(
        "sources:\n- docs/process/SOME_RULE/history.md\n\nnot a list\n- not a source\n\n## Q1\nquestion: a?\n\n## Q1\nanswer: b\nsource: c\n",
        false,
    );
    assert!(said.contains("the sources list names history.md"), "{said}");
    assert!(said.contains("Q1 is a second question of that id"));
    assert!(said.contains("Q1 has no `answer:` line"), "{said}");
    assert!(said.contains("Q1 has no `source:` line"), "{said}");
    assert!(said.contains("Q1 has no `question:` line"), "{said}");
    assert!(!said.contains("not a source"), "{said}");
}

// Asserts DECISION_TESTED_BY_BLIND_QUIZ.key_from_sources.
#[test]
fn a_question_sourced_from_history_md_is_refused() {
    let text = QUESTIONS.replace(
        "source: 461 T129's task line",
        "source: its History.md entry",
    );
    assert!(problems(&text, false).contains("Q1's source names history.md"));
}

// Asserts DECISION_TESTED_BY_BLIND_QUIZ.key_from_sources.
#[test]
fn a_transcript_source_stands_on_the_pilot_or_as_an_answer_s_only_record() {
    let text = QUESTIONS.replace(
        "source: 461 T129's task line",
        "source: the transcript of 2026-12-01",
    );
    assert!(problems(&text, false).contains("Q1's source is a transcript"));
    assert!(questions(&text, true).is_ok());
    let only = QUESTIONS.replace(
        "source: 461 T129's task line",
        "source: ~/.claude/projects/x/s.jsonl, its only record",
    );
    assert!(questions(&only, false).is_ok());
}

#[test]
fn answers_are_complete_only_with_every_question_answered() {
    let qs = questions(QUESTIONS, false).unwrap();
    assert!(answers(
        "## Q1\nanswer: cannot tell\n\n## Q2\nanswer: all\nfrom: why.md\n",
        &qs
    )
    .is_ok());
    let said = answers("## Q1\nanswer:\n\n## Q9\nanswer: x\n", &qs)
        .unwrap_err()
        .join("\n");
    assert!(said.contains("Q1 has no `answer:` line"), "{said}");
    assert!(said.contains("Q2 is not answered"), "{said}");
    assert!(said.contains("Q9 is no question of the quiz"), "{said}");
}

// Asserts DECISION_TESTED_BY_BLIND_QUIZ.graded_on_key_alone.
#[test]
fn grades_are_one_of_three_for_each_reader() {
    let qs = questions(QUESTIONS, false).unwrap();
    let readers = [Reader::Blind, Reader::NoHistory];
    let g = grades(
        "## Q1\nreader: right\nno-history: cannot tell\nwhy: plain\n\n## Q2\nreader: confidently wrong\nno-history: right\n",
        &qs,
        &readers,
    )
    .unwrap();
    assert_eq!(
        g,
        vec![
            vec!["right", "cannot tell"],
            vec!["confidently wrong", "right"]
        ]
    );
    let said = grades("## Q1\nreader: mostly\nno-history: right\n", &qs, &readers)
        .unwrap_err()
        .join("\n");
    assert!(said.contains("Q1's reader grade is \"mostly\""), "{said}");
    assert!(said.contains("Q2 is not graded"), "{said}");
}
