use super::super::super::template::stub_block;
use super::super::tests::{numbers, root};
use super::super::{held, holds_any, refusal, shown, COST, PROMPT, TRIAL};
use super::CHANGE;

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
    let dir = l7r_os::tempdir::TempDir::new("questions-change");
    let half = block.replacen(PROMPT, "no rule: a file split", 1);
    std::fs::write(dir.path().join("plan.md"), format!("# Plan\n{half}")).unwrap();
    assert!(!stub_block("T07", half.trim_start()));
    for done in [false, true] {
        assert_eq!(refusal(dir.path(), "T07", None, done), None);
    }
}
