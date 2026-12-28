// The earlier attempts at a rule in a plan review's bundle.

use l7r_gate_core::ci::fixtures::put;
use l7r_os::tempdir::TempDir;

use super::{left_out, printed};

// Would catch a history that could not be read passed off as a rule never tried before.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed.
#[test]
fn a_tree_with_no_decisions_says_its_histories_were_not_read() {
    let tree = TempDir::new("bundle-rule-history");
    let of = |cited| printed(&tree, &tree, cited, &[]);
    let none = "NOT READ: `make rule-history RULE=A.one` found no decisions here.";
    assert!(of("A.one").starts_with(none));
    assert_eq!(left_out(&tree, "A.one", ("S1", ""), &[]), None);
    put(
        &tree,
        "docs/process/A/history.md",
        "## Tried (S5)\n\n`one`\n",
    );
    assert!(of("A.one").contains("- A: Tried (S5) [names the rule]"));
    let left = left_out(&tree, "A.one", ("S1", ""), &[]).unwrap();
    assert_eq!(left.first, ["A: Tried (S5) docs/process/A/history.md:1"]);
}
