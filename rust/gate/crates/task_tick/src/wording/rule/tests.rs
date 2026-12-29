// A process change that owes no plan review, at its hand-in and its tick.

use karo_gate_core::ci::fixtures::task_files;

use super::super::{hand_in_refusal, refusal};
use crate::tests::{held_repo, root_of};

const SECTION: &str = "## T01 x\n\n#### T01 Decisions\n\n**Wording only.** the words\n";

// Would catch a process change that skips the plan review handed in or ticked with its rule judged by nobody, and that hold put before a
// refusal of the section's own.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review.
#[test]
fn a_process_change_no_review_reads_is_held_until_its_rule_is_judged() {
    let dir = held_repo("wording-rule");
    let root = root_of(&dir);
    let started =
        "{\"feature\": \"9001-x\", \"task\": \"T01\", \"utc\": \"2029-12-31T00:00:00Z\"}\n";
    std::fs::write(root.join(".git/task-starts.jsonl"), started).unwrap();
    let d = root.join("specs/open/features/9001-x");
    // every rule judged, whatever the task is numbered
    let set =
        "{\"review-tier\": {\"state\": \"builder\"}, \"rule-judged-one-in\": {\"state\": \"1\"}}";
    karo_os::testkit::knobs::write(&root, set);
    task_files(
        &d,
        "# Tasks\n\n- [ ] T01 [kind: local/tooling] [rule: changes A.one] x\n",
    );
    let handed = |f: &str| hand_in_refusal(&root, &d, "T01", Some(SECTION), &[f.to_owned()]);
    let said = handed("specs/x.md");
    assert!(
        said.contains("is judged by `rule-check`")
            && said.ends_with(", then run make builder-done again"),
    );
    assert!(handed("src/a.rs").contains("wording only, but src/a.rs"));
    let ticked = refusal(&root, &d, "T01", Some(SECTION)).unwrap();
    assert!(ticked.ends_with(", then tick"), "{ticked}");
}
