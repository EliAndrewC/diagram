//! A quiz file past the md-size bar is stored in parts, each within it, read back whole (483 T25: the pilot's first run stored a
//! 22,678-byte questions.md and a 20,629-byte answers file, and every lane batch went red on md-size).

use std::path::Path;

use super::super::parts::{blob, read, split, write};
use super::{at, ident, quiz, transcript};
use crate::checks::process_idents::DIR;
use crate::checks::tests::{put, repo};

const CAP: usize = 20_000;

/// A field `bytes` long, its continuation lines indented.
fn long(word: &str, bytes: usize) -> String {
    let line = format!("  {word} {}\n", "x".repeat(60));
    line.repeat(bytes / line.len())
}

/// Every .md under `dir` within the bar.
fn within(dir: &Path) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            within(&p);
        } else if p.extension().is_some_and(|x| x == "md") {
            let n = std::fs::metadata(&p).unwrap().len();
            assert!(n <= CAP as u64, "{} is {n} bytes", p.display());
        }
    }
}

#[test]
fn a_quiz_past_the_bar_is_stored_in_parts_and_its_run_goes_on_reading_them_whole() {
    let root = repo("hq-parts");
    let out = root.join("bundles");
    ident(&root, "SOME_RULE");
    let first = "2026-12-11T10-00-00Z";
    let questions = format!(
        "sources:\n- specs/461-x/tasks.md\n\n## Q1\nquestion: Why?\n{}answer: KEY-ONE.\nsource: 461 T129\n\n## Q2\nkind: scenario\nquestion: Which?\n{}answer: KEY-TWO.\nsource: 461 T148\n",
        long("q1", 12_000),
        long("q2", 12_000),
    );
    put(&out, "writer/questions.md", &questions);
    let said = step_ok(&root, &out, first, None);
    assert!(said.contains("questions.md taken in"), "{said}");
    let q = quiz(&root, "SOME_RULE");
    within(&q);
    assert!(q.join("questions-2.md").is_file());
    assert_eq!(read(&q.join("questions.md")).unwrap(), questions);
    assert!(std::fs::read_to_string(out.join("reader/questions.md"))
        .unwrap()
        .contains("## Q2\nquestion: Which?"));

    let answers = format!(
        "## Q1\nanswer: READER-ONE\n{}\n## Q2\nanswer: READER-TWO\n{}",
        long("a1", 12_000),
        long("a2", 12_000),
    );
    put(&out, "reader/answers.md", &answers);
    put(
        &out,
        "no-history/answers.md",
        "## Q1\nanswer: cannot tell\n\n## Q2\nanswer: cannot tell\n",
    );
    let said = step_ok(&root, &out, first, None);
    let typed = said.contains("dispatch the grader, a `decision-quiz-grader` agent, on");
    assert!(
        said.contains("answers-reader.md taken in") && typed,
        "{said}"
    );
    let run = q.join(first);
    within(&q);
    assert!(run.join("answers-reader-2.md").is_file());
    assert_eq!(
        std::fs::read_to_string(out.join("grader/questions.md")).unwrap(),
        questions
    );
    assert_eq!(
        std::fs::read_to_string(out.join("grader/answers/reader.md")).unwrap(),
        answers
    );
    put(&out, "grader/grades.md", "## Q1\nreader: right\nno-history: cannot tell\n\n## Q2\nreader: right\nno-history: cannot tell\n");
    for id in ["w", "a", "b", "c"] {
        transcript(&out, id);
    }
    step_ok(&root, &out, first, None);
    let said = step_ok(
        &root,
        &out,
        first,
        Some("writer=w reader=a no-history=b grader=c"),
    );
    assert!(said.contains("recorded"), "{said}");
    assert!(std::fs::read_to_string(run.join("summary.md"))
        .unwrap()
        .contains("| reader | 2 | 0 | 0 |"));
    // a rerun reads the stored questions whole
    put(
        &root,
        &format!("{DIR}/SOME_RULE/history.md"),
        "- 2026-12-12: changed.\n",
    );
    let said = step_ok(&root, &out, "2026-12-12T10-00-00Z", None);
    assert!(said.contains("started - 2 question(s)"), "{said}");
}

fn step_ok(root: &Path, out: &Path, stamp: &str, agents: Option<&str>) -> String {
    super::super::step(&at(root, "SOME_RULE", out, stamp, agents)).unwrap()
}

#[test]
fn a_split_cuts_before_a_heading_else_after_a_line_else_at_the_bar_and_joins_back_whole() {
    // within the bar: one part
    assert_eq!(split("a\n", 10), vec!["a\n"]);
    // before the last heading that fits
    let text = "## Q1\naaa\n## Q2\nbbb\n## Q3\nccc\n";
    let parts = split(text, 22);
    assert_eq!(parts, vec!["## Q1\naaa\n## Q2\nbbb\n", "## Q3\nccc\n"]);
    // no heading within reach: after the last whole line
    assert_eq!(
        split("aaaa\nbbbb\ncccc\n", 12),
        vec!["aaaa\nbbbb\n", "cccc\n"]
    );
    // one line past the bar: at the bar, on a character's boundary
    let wide = "ééééé";
    let parts = split(wide, 5);
    assert!(parts.iter().all(|p| p.len() <= 5), "{parts:?}");
    assert_eq!(parts.concat(), wide);
}

#[test]
fn a_write_removes_parts_a_longer_text_left_and_a_blob_is_git_s_own() {
    let root = repo("hq-parts-write");
    let file = root.join("q/questions.md");
    let long_text = format!(
        "## Q1\n{}## Q2\n{}## Q3\n{}",
        long("a", 15_000),
        long("b", 15_000),
        long("c", 15_000)
    );
    write(&file, &long_text).unwrap();
    assert!(root.join("q/questions-3.md").is_file());
    write(&file, "## Q1\nshort\n").unwrap();
    assert!(!root.join("q/questions-2.md").exists() && !root.join("q/questions-3.md").exists());
    assert_eq!(read(&file).unwrap(), "## Q1\nshort\n");
    assert!(read(&root.join("q/none.md")).is_none());
    std::fs::write(root.join("whole.md"), &long_text).unwrap();
    let git = std::process::Command::new("git")
        .arg("-C")
        .arg(&root)
        .args(["hash-object", "whole.md"])
        .output()
        .unwrap();
    assert_eq!(
        blob(&root, &long_text),
        String::from_utf8_lossy(&git.stdout).trim()
    );
    // a part that cannot be written is said
    std::fs::write(root.join("file"), "").unwrap();
    assert!(write(&root.join("file/x.md"), "a")
        .unwrap_err()
        .contains("cannot be written"));
}
