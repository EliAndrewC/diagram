// `make task-add` asks of a task whose words speak of time, processor time or memory whether it is a speed-up, writes nothing until it is
// told, and counts what it asked and what was answered.

use super::super::speed_up::{asked, Answer, CLOSE_OUT, FAILED_TEST};
use super::own_file::{changed, file, put_lists, refused, world, KIND};
use crate::tests::env_of;

const TITLE: &str = "the hook answers in 40 seconds";

fn said(line: &str, types: &str, given: &str) -> Result<Answer, String> {
    asked(
        (line, line),
        types,
        &env_of(&[("TASK_SPEEDUP", given)]),
        true,
    )
}

// Would catch a word of time or memory passed over, and a task asked for a word that is neither.
// Asserts TASK_IS_ITS_OWN_FILE.speed_up_asked.
#[test]
fn the_words_of_time_processor_and_memory_are_asked_about_and_no_other() {
    for line in [
        "it takes 40 seconds",
        "ten minutes a day",
        "within a minute",
        "a SLOW page",
        "the hook runs slowly",
        "a faster loop",
        "the processor stands idle",
        "it fills the memory",
        "389 MB held",
        "grew to 3.8GB",
        "a run of 60.85 s",
        "answers in 250 ms",
        "under a second",
        "a 20-second wait",
        "[benefit: 2 min/day, GUESS] a hook",
    ] {
        assert!(said(line, "Hook", "").is_err(), "{line}");
        assert_eq!(said(line, "Hook, Speed-up", ""), Ok(Answer::Yes), "{line}");
    }
    for line in [
        "a second builder on one task",
        "the 1990s",
        "breakfast",
        "minutely",
        "[benefit: unknown, GUESS] a hook",
        "T12 of S1576",
    ] {
        assert_eq!(said(line, "Hook", ""), Ok(Answer::NotAsked), "{line}");
    }
}

// Would catch an answer taken with no reason, and a filer who gave a wrong one not told what was wrong with it.
// Asserts TASK_IS_ITS_OWN_FILE.speed_up_asked.
#[test]
fn a_no_wants_its_reason() {
    for given in ["no:it mends a wrong count", "No : it mends a wrong count"] {
        assert_eq!(said(TITLE, "Hook", given), Ok(Answer::No), "{given}");
    }
    for given in [
        "no",
        "no:",
        "no: because",
        "yes",
        "none: it mends a count",
        "é",
    ] {
        let why = said(TITLE, "Hook", given).unwrap_err();
        let shown = format!("(SPEEDUP=\"{given}\" is not that: no, a colon,");
        assert!(why.contains(&shown), "{why}");
    }
    assert!(!said(TITLE, "Hook", " ").unwrap_err().contains("not that"));
    // a program's filing has no one to ask
    assert_eq!(
        asked((TITLE, TITLE), "Hook", &env_of(&[]), false),
        Ok(Answer::NotAsked)
    );
}

// Would catch a refusal that quotes words its page no longer has.
// Asserts TASK_IS_ITS_OWN_FILE.speed_up_asked.
#[test]
fn the_line_it_quotes_stands_in_its_page() {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let page = "docs/process/question-lists/types.md";
    let text = std::fs::read_to_string(here.join(page)).unwrap();
    let quoted = "making a hook faster is both Hook and Speed-up";
    assert!(text.contains(quoted));
    let why = said(TITLE, "Hook", "").unwrap_err();
    assert!(why.contains(&format!("\"{quoted}\" ({page})")), "{why}");
    assert!(why.contains("its line says \"seconds\""), "{why}");
}

// The `speed-up:` rules counted for the title `of`, a row's whole detail, in the crate's scratch guard log, sorted.
fn counted(of: &str) -> Vec<String> {
    let rows = std::fs::read_dir(l7r_os::log::dir()).into_iter().flatten();
    let rows = rows.map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap_or_default());
    let rows = rows.filter(|row| row.contains(&format!("\"{of}\"")));
    let rules = ["asked", "no", "program", "yes"].map(|r| format!("speed-up:{r}"));
    let mut found: Vec<String> = rows
        .filter_map(|row| {
            rules
                .iter()
                .find(|r| row.contains(&format!("\"{r}\"")))
                .cloned()
        })
        .collect();
    found.sort();
    found
}

// Would catch a filing written before the answer, a filing refused for something else counted as answered, and a filer who has said no
// still told that it looks like a speed-up.
// Asserts TASK_IS_ITS_OWN_FILE.speed_up_asked, TASK_IS_ITS_OWN_FILE.type_owed.
#[test]
fn nothing_is_written_until_it_is_told_and_each_answer_is_counted() {
    let (_dir, root) = world("speed-up-asked");
    put_lists(&root);
    let lane = [KIND, ("TASK_TYPE", "Lane"), ("TASK_SORT", "changed")];
    // no other test's, nor an earlier run's
    let title = format!("the page of run {} opens in 40 seconds", std::process::id());
    let title = title.as_str();
    let before = changed(&root);
    let yes =
        "does it make something faster or cheaper? Yes: TYPE=\"Lane, Speed-up\". No: SPEEDUP=no:";
    refused(&root, &[], title, &lane, yes);
    assert_eq!(changed(&root), before);
    assert_eq!(counted(title), ["speed-up:asked"]);

    let no = ("TASK_SPEEDUP", "no:it answers wrongly");
    let (said, _) = file(&root, &[], title, &[&lane[..], &[no]].concat());
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    // its tags changed by the answer, the title it is joined by is the same
    let both = [
        ("TASK_KIND", "speed/tooling"),
        ("TASK_BLOCKING", "0"),
        ("TASK_BENEFIT", "2 min/day, GUESS"),
        ("TASK_TYPE", "Lane, Speed-up"),
        ("TASK_SORT", "changed"),
    ];
    let (said, _) = file(&root, &[], title, &both);
    assert_eq!(said.code, 0, "{}", said.stderr);
    // a close-out's own no is no filer's, nor the no of promotion's runner
    for program in [CLOSE_OUT, FAILED_TEST] {
        let own = ("TASK_SPEEDUP", program);
        let (said, _) = file(&root, &[], title, &[&lane[..], &[own]].concat());
        assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    }
    // one with no such word is not asked, nor counted
    let (said, _) = file(&root, &[], "the page opens", &lane);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        counted(title),
        [
            "speed-up:asked",
            "speed-up:no",
            "speed-up:program",
            "speed-up:program",
            "speed-up:yes"
        ]
    );
}

// Would catch the question never put to a filing.
// Asserts TASK_IS_ITS_OWN_FILE.subject_asked.
#[test]
fn such_a_filing_writes_nothing() {
    let (_dir, root) = world("subject-asked");
    let before = changed(&root);
    let alone = [KIND, ("TASK_TYPE", "Speed-up")];
    let why = "says what is done and not on what";
    refused(&root, &[], "the page opens at once", &alone, why);
    assert_eq!(changed(&root), before);
}
