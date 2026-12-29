// A FEATURE WITHDRAWN WITH NO TASK EVER FILED (S1814): 459's closing waited for a report of work never done. The filing takes it on the
// GM's words, writes no report and holds nothing back.

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_land_filing::file_staged::file_beside;

use super::{World, STAGING};

// Asserts FEATURE_CLOSES_WITH_REPORT.withdrawn_unbuilt.
#[test]
fn a_feature_withdrawn_with_no_task_is_filed_with_no_report() {
    let w = World::new("flow-withdrawn-unbuilt");
    let c = &w.coordinator;
    let spec = "# Feature 902\n\n**Status**: Withdrawn 2026-12-25 on the GM's word\n**Approved**: the GM, 2026-12-01, \"please build it\"\n**Affects**: tooling\n";
    put(c, "specs/closed/features/902-gone/spec.md", spec);
    let words = "# Request\n\n> 902 looks invalid\n";
    put(c, "specs/closed/features/902-gone/request.md", words);
    git(c, &["add", "-A"]);
    git(c, &["commit", "-qm", "902: withdrawn"]);
    let said = file_beside(c, &git(c, &["rev-parse", "HEAD"]));
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    assert!(!said.stdout.contains("held back"), "{}", said.stdout);
    let at = format!("{STAGING}:specs/closed/features/902-gone");
    let files = git(&w.root, &["ls-tree", "--name-only", &at]);
    assert_eq!(files, "request.md\nspec.md");
}
