// `make task-add` asks of a task whose words speak of time, processor time or memory whether it is a speed-up, and of one whose words speak
// of tokens whether it saves them; it writes nothing until it is told, and counts what it asked and what was answered.

use super::super::speed_up::{
    asked, Answer, Ask, CLOSE_OUT, FAILED_TEST, SPEED_UP, TOKENS, WATCHDOG,
};
use super::own_file::{changed, file, put_lists, refused, world, KIND};
use crate::tests::env_of;

const TITLE: &str = "the hook answers in 40 seconds";

fn said(line: &str, types: &str, given: &str) -> Result<Answer, String> {
    told(&SPEED_UP, line, types, ("TASK_SPEEDUP", given))
}

fn told(ask: &Ask, line: &str, types: &str, given: (&str, &str)) -> Result<Answer, String> {
    asked(ask, (line, line), types, &env_of(&[given]), true)
}

// Would catch a word of tokens passed over, one asked for a compiler's or an escape's token, a no taken without its reason, a program's own
// filing refused, and the question of time answered by the one of tokens.
// Asserts TASK_IS_ITS_OWN_FILE.tokens_asked.
#[test]
fn the_words_of_tokens_are_asked_about_and_the_compiler_s_and_an_escape_s_are_not() {
    let none = ("TASK_TOKENS", "");
    for line in [
        "a notice of 489 tokens",
        "the prompt cache is missed",
        "a builder past its context cap",
        "one Token more",
    ] {
        let why = told(&TOKENS, line, "Hook", none).unwrap_err();
        let yes = "spends fewer tokens (one step, wait or turn less is that)? Yes: TYPE=\"Hook, Token-efficiency\". No: TOKENS=no:\"<why it saves no tokens>\". ";
        assert!(why.contains(yes), "{why}");
        let both = "Hook, token-efficiency";
        assert_eq!(told(&TOKENS, line, both, none), Ok(Answer::Yes), "{line}");
        assert_eq!(said(line, "Hook", ""), Ok(Answer::NotAsked), "{line}");
    }
    for line in [
        "the wait for a compiler token",
        "a guard's escape token",
        "git's --inter-hunk-context",
        "tokenized",
        "it takes 40 seconds",
    ] {
        let said = told(&TOKENS, line, "Hook", none);
        assert_eq!(said, Ok(Answer::NotAsked), "{line}");
    }
    let line = "a notice of 489 tokens";
    let no = |field, given| told(&TOKENS, line, "Hook", (field, given));
    let why = "no: a limit's own figure";
    assert_eq!(no("TASK_TOKENS", why), Ok(Answer::No));
    let bare = no("TASK_TOKENS", "no").unwrap_err();
    assert!(bare.contains("(TOKENS=\"no\" is not that: no, a colon,"));
    // a filer's word on time says nothing of tokens, a program's says both
    assert!(no("TASK_SPEEDUP", why).is_err());
    for program in [CLOSE_OUT, FAILED_TEST, WATCHDOG] {
        assert_eq!(no("TASK_SPEEDUP", program), Ok(Answer::Program));
    }
}

// Would catch a filing that takes a step, a wait or a turn off builders or agents not asked whether it saves tokens, as those of S2501, S2502,
// S2522 and S2531 were not, and one asked for the step of a test or the wait of a lock.
// Asserts TASK_IS_ITS_OWN_FILE.tokens_asked.
#[test]
fn a_step_a_wait_or_a_turn_less_is_asked_about_and_the_step_of_a_test_is_not() {
    let none = ("TASK_TOKENS", "");
    for line in [
        "the format step of make builder-checks spends 2.0 s",
        "the builders' step \"read: a.md\": take it out",
        "each took a step off",
        "its new tool, waiting for it and reading it",
        "the builder then waits on all of it",
        "a helper was started for nothing",
        "fewer turns a task",
        "the runner files it and wakes nobody",
    ] {
        let why = told(&TOKENS, line, "Lane", none).unwrap_err();
        assert!(why.contains("(one step, wait or turn less is that)"));
    }
    for line in [
        "the second step of the wizard",
        "a test waits for the lock",
        "a landing that waits on S118",
    ] {
        let said = told(&TOKENS, line, "Lane", none);
        assert_eq!(said, Ok(Answer::NotAsked), "{line}");
    }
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
        asked(&SPEED_UP, (TITLE, TITLE), "Hook", &env_of(&[]), false),
        Ok(Answer::NotAsked)
    );
}

// Would catch a refusal that quotes words its page no longer has.
// Asserts TASK_IS_ITS_OWN_FILE.speed_up_asked, TASK_IS_ITS_OWN_FILE.tokens_asked.
#[test]
fn the_line_it_quotes_stands_in_its_page() {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let page = "docs/process/question-lists/types.md";
    let text = std::fs::read_to_string(here.join(page)).unwrap();
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let shorter = "making its message shorter is both Hook and Token-efficiency";
    assert!(text.contains(shorter));
    let why = told(&TOKENS, "one token", "Hook", ("TASK_TOKENS", "")).unwrap_err();
    assert!(why.contains(&format!("\"{shorter}\" ({page})")), "{why}");
    let quoted = "making a hook faster is both Hook and Speed-up";
    assert!(text.contains(quoted));
    let why = said(TITLE, "Hook", "").unwrap_err();
    assert!(why.contains(&format!("\"{quoted}\" ({page})")), "{why}");
    assert!(why.contains("its line says \"seconds\""), "{why}");
}

// The `speed-up:` and `tokens:` rules counted for the title `of`, a row's whole detail, in the crate's scratch guard log, sorted.
fn counted(of: &str) -> Vec<String> {
    let rows = std::fs::read_dir(karo_os::log::dir()).into_iter().flatten();
    let rows = rows.map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap_or_default());
    let rows = rows.filter(|row| row.contains(&format!("\"{of}\"")));
    let rules = ["speed-up", "tokens"]
        .map(|ask| ["asked", "no", "program", "yes"].map(|r| format!("{ask}:{r}")));
    let rules = rules.concat();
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
    let rule = ("TASK_RULE", "none: a test's own filing");
    let lane = [KIND, ("TASK_TYPE", "Lane"), ("TASK_SORT", "changed"), rule];
    // no other test's, nor an earlier run's
    let title = format!("the page of run {} opens in 40 seconds", std::process::id());
    let title = title.as_str();
    let before = changed(&root);
    let yes =
        "does it make something faster or cheaper? Yes: TYPE=\"Lane, Speed-up\" and FIGURE=. No: SPEEDUP=no:";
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
        rule,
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

// Would catch a filing that speaks of time and of tokens told of one of them alone, the questions on tokens left out of its file, and a filer
// who has said no still told that it looks like one that saves them.
// Asserts TASK_IS_ITS_OWN_FILE.tokens_asked.
#[test]
fn a_filing_on_time_and_tokens_is_asked_both_and_given_the_questions_on_tokens() {
    let (_dir, root) = world("tokens-asked");
    put_lists(&root);
    let title = format!("run {} of 40 seconds reads 9k tokens", std::process::id());
    let title = title.as_str();
    let rule = ("TASK_RULE", "none: a test's own filing");
    let lane = [KIND, rule, ("TASK_TYPE", "Lane"), ("TASK_SORT", "changed")];
    for asked in ["No: SPEEDUP=no:", "No: TOKENS=no:"] {
        refused(&root, &[], title, &lane, asked);
    }
    let noes = [
        ("TASK_SPEEDUP", "no: a run's length alone"),
        ("TASK_TOKENS", "no: a run's size alone"),
    ];
    let (said, _) = file(&root, &[], title, &[&lane[..], &noes].concat());
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let yes = [
        KIND,
        rule,
        ("TASK_TYPE", "Lane, Token-efficiency"),
        ("TASK_SORT", "changed"),
        noes[0],
    ];
    let (said, _) = file(&root, &[], title, &yes);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let filed = std::fs::read_to_string(root.join("specs/open/standalone-tasks/S2.md")).unwrap();
    assert!(filed.contains("\n### S2 Questions: Token-efficiency, any work ("));
    assert!(
        filed.contains("**Whose tokens are they, and how often are they read?** (when: before)")
    );
    let rules = counted(title);
    assert_eq!(rules.iter().filter(|r| *r == "tokens:asked").count(), 2);
    assert!(rules.contains(&"tokens:no".to_owned()) && rules.contains(&"tokens:yes".to_owned()));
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
