// The earlier attempts at a rule in a plan review's bundle.

use karo_gate_core::ci::fixtures::put;
use karo_os::tempdir::TempDir;

use super::{left_out, printed};

// Would catch a history that could not be read passed off as a rule never tried before, and an entry whose text the reviewer must open.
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
        "## Tried (S5)\n\n- **Taken**: `one`.\n- **Reopens**: a case.\n\n## Of another (S6)\n\nleft shut\n",
    );
    // the entry to read first stands whole, one that is near by its heading alone
    let said = of("A.one");
    assert!(said.contains("- A: Tried (S5) [names the rule] docs/process/A/history.md:1\n- **Taken**: `one`.\n- **Reopens**: a case.\n"));
    assert!(
        said.contains("- A: Of another (S6) [the same decision]") && !said.contains("left shut")
    );
    let left = left_out(&tree, "A.one", ("S1", ""), &[]).unwrap();
    assert_eq!(left.first, ["A: Tried (S5) docs/process/A/history.md:1"]);
}
