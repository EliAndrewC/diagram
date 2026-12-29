use std::path::Path;

use karo_gate_core::ci::fixtures::put;

use super::landed;
use super::own_file::{file, put_lists, read, world, KIND, STANDALONE};

// Would catch: a tooling filing without the block on a process change, one that holds it twice, and a map task asked of our process.
#[test]
fn a_tooling_filing_carries_the_block_on_a_process_change() {
    // Asserts PROCESS_CHANGE_NAMES_ITS_RULE.block_asked.
    let (_dir, root) = world("own-file-change");
    put_lists(&root);
    let page = karo_gate_plan::plan::questions::CHANGE.page();
    let tree = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .unwrap();
    let text = std::fs::read_to_string(tree.join(page)).unwrap();
    put(&root, page, &text);
    landed(&root);
    let line = "- [ ] S1 [kind: local/tooling] x";
    let change = |line: &str, text: &str| super::super::change::block(&root, line, text);
    let block = change(line, "").unwrap();
    assert!(block.starts_with("\n### {T} Questions: Process change, any work ("));
    assert_eq!(change(line, &block).unwrap(), "");
    // Asserts PROCESS_CHANGE_NAMES_ITS_RULE.past_cases_counted.
    let past = "7. **How many past cases would it have caught?**";
    let changed = "- [ ] S1 [kind: local/tooling] [rule: changes A.one] x";
    assert!(!block.contains(past) && change(changed, "").unwrap().contains(past));
    assert_eq!(change("- [ ] S1 [kind: local/map] x", "").unwrap(), "");
    let env = [KIND, ("TASK_TYPE", "Lane"), ("TASK_SORT", "new")];
    let (said, _) = file(&root, &[], "mend it", &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let task = read(&root, &format!("{STANDALONE}/S1.md"));
    assert_eq!(task.text.matches("Questions: Process change,").count(), 1);
    assert!(task
        .others
        .contains(&("questions".to_owned(), "Aim, Lane".to_owned())));
    put(&root, page, "# no questions\n");
    assert!(change(line, "").unwrap_err().contains(page));
}
