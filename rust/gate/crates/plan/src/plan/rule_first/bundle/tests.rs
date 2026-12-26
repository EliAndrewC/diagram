// The two files of the process rule where something is missing or little is said.

use std::collections::BTreeSet;

use super::super::super::bundle::rule_history::tests::answered;
use super::super::cut::Own;
use super::{write, Subject};

// Would catch a criterion that is not there passed over in silence, a new rule said to be on its card, a rule named twice printed twice, a
// copy named where the tree itself is searched, and the word for no known file given to the command as a file.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.reviewer_finds_the_rule_first.
#[test]
fn a_missing_criterion_or_card_is_said() {
    let tree = crate::checks::scratch("rule-bundle-tree");
    let out = crate::checks::scratch("rule-bundle");
    let line =
        "a [rule: adds B.new: a rule in a sentence; serves A.one] [touches: none]".to_owned();
    let subject = Subject {
        tree: &tree,
        tasks: &[("T01".to_owned(), line), ("T02".to_owned(), "b".to_owned())],
        answers: String::new(),
        marks: BTreeSet::from(["B.new".to_owned()]),
        earlier: String::new(),
        later: false,
        own: Own::default(),
    };
    let said = answered(|| write(&out, &subject));
    assert!(
        said.contains("for T01, T02.") && !said.contains("HISTORIES=") && !said.contains("FILES="),
    );
    let read = |f: &str| std::fs::read_to_string(out.join(f)).unwrap();
    assert!(read("rule-check.md").starts_with("NOT READ: "));
    let last = read("open-last.md");
    assert!(last.contains("## T02's `rule` field\n\nnone written"),);
    assert_eq!(
        last.matches("## The rule B.new\n\nIt stands on no card.")
            .count(),
        1,
    );
    assert!(last.contains("asked A.one "));
}
