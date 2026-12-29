use super::super::super::template::stub_block;
use super::super::tests::{numbers, root};
use karo_os::tempdir::TempDir;
use karo_records::features::change_block::{PAGE, TITLES};

use super::super::{held, holds_any, refusal, shown, CHANGED, COST, PROMPT, TRIAL};
use super::CHANGE;
use super::{change_block, changes_a_rule, noted_wanted, NOTED_TASKS};

// Would catch: the process change's block unread by the code that reads the lists, asked for at the tick, where only
// `make decide` asks it, or put to the reviewer.
#[test]
fn the_block_on_a_process_change_is_shown_and_not_yet_asked_for() {
    // Asserts PROCESS_CHANGE_NAMES_ITS_RULE.block_asked.
    let filed = CHANGE.attached(&root(), ("Lane", &[]), true).unwrap();
    assert!(CHANGE.carried(&filed));
    let block = filed.replace("{T}", "T07");
    let head = "### T07 Questions: Process change, any work (docs/process/tooling-checklist.md)";
    assert!(block.contains(head), "{block}");
    assert_eq!(numbers(&block), (1..7).collect::<Vec<_>>());
    assert!(!block.contains(TRIAL) && !block.contains(COST));
    assert!(holds_any(&block) && !held(&block));
    let seen = shown(&root(), &block);
    assert_eq!(seen.matches("   - **SETTLED BY**: ").count(), 6);
    assert!(!seen.contains("| a plain bug |"), "{seen}");
    // nobody has answered it: part of the stub; answered in part, nothing refuses the rest
    assert!(stub_block("T07", block.trim_start()));
    let dir = karo_os::tempdir::TempDir::new("questions-change");
    let half = block.replacen(PROMPT, "no rule: a file split", 1);
    std::fs::write(dir.path().join("plan.md"), format!("# Plan\n{half}")).unwrap();
    assert!(!stub_block("T07", half.trim_start()));
    for done in [false, true] {
        assert_eq!(refusal(dir.path(), "T07", None, done), None);
    }
}

// Would catch a question reworded on its page while the usage log still looks for the old words, and so counts none of its cost.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.block_asked.
#[test]
fn the_usage_log_knows_the_six_by_their_titles() {
    let block = change_block(&root(), "changes A.one").unwrap();
    assert_eq!(PAGE, CHANGE.page());
    assert_eq!(block.matches(". **").count(), TITLES.len());
    assert!(TITLES.iter().all(|t| block.contains(t)));
}

// Would catch the question on past cases asked of work that only serves a rule, or not filed with work that adds or changes one.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.past_cases_counted.
#[test]
fn past_cases_are_asked_where_a_rule_is_added_or_changed() {
    for (rule, asked, last) in [
        ("serves A.one", false, 6),
        ("none: a file split alone", false, 6),
        ("unsettled", false, 6),
        ("changes A.one", true, 7),
        ("serves A.one; adds A.two: it is so always", true, 7),
    ] {
        assert_eq!(changes_a_rule(rule), asked, "{rule}");
        let block = change_block(&root(), rule).unwrap();
        assert_eq!(numbers(&block), (1..=last).collect::<Vec<_>>(), "{rule}");
        assert!(CHANGE.carried(&block));
    }
}

// Would catch the six questions asked for ever what they altered, or no longer asked once twenty tasks were filed and none had said it.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.first_tasks_say_what_changed.
#[test]
fn what_the_six_altered_is_asked_until_twenty_have_said_it() {
    let dir = TempDir::new("questions-noted");
    let home = dir.path().join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&home).unwrap();
    let asked = CHANGE.attached(&root(), ("", &[]), true).unwrap();
    assert_eq!(asked.matches(CHANGED).count(), 1);
    assert!(!asked.contains(COST));
    let filled = format!("{CHANGED}none\n");
    let put = |n: usize, text: &str| {
        let file = format!("---\nid: S{n}\ntitle: a task\ntype: Lane\n---\n\n{text}");
        std::fs::write(home.join(format!("S{n}.md")), file).unwrap();
    };
    for n in 1..=NOTED_TASKS {
        put(n, &asked);
        put(100 + n, if n == 1 { "" } else { &filled });
    }
    assert!(noted_wanted(dir.path()));
    put(101, &filled);
    assert!(!noted_wanted(dir.path()));
}
