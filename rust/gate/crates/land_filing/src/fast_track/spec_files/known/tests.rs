// The copy lookup's edges: a file beside the plan that is no plan part, a part holding a longer heading, and a git grep that fails.

use super::{base, holding};
use karo_gate_core::ci::fixtures::git;

use super::super::super::tests::{on, tiers};

const PLAN: &str = "specs/open/features/451-x/plan.md";

#[test]
fn a_copy_is_read_from_plan_parts_alone_by_its_whole_heading_and_a_failing_grep_is_said() {
    let (_d, root) = tiers("fast-track-known-copies");
    let start = git(&root, &["rev-parse", "HEAD"]);
    let at = on(
        &root,
        &start,
        &[
            (PLAN, "# Plan\n\n### T2 (b)\n\ntwo\n"),
            ("specs/open/features/451-x/spec.md", "### T1 (a)\n"),
            (
                "specs/open/features/451-x/plan/01-t1.md",
                "# part\n\n### T1 (a) longer\n\nlonger\n",
            ),
            (
                "specs/open/features/451-x/plan/02-t1.md",
                "# part\n\n### T1 (a)\n\none\n",
            ),
        ],
    );
    let got = holding(&root, &at, "specs/open/features/451-x/", PLAN, "### T1 (a)").unwrap();
    assert_eq!(got, ["# part\n\n### T1 (a)\n\none\n"]);
    let why = holding(
        &root,
        "no-such-commit",
        "specs/open/features/451-x/",
        PLAN,
        "### T1 (a)",
    )
    .unwrap_err();
    let said = why.starts_with("git grep at no-such-commit failed");
    assert!(said, "{why}");
    // the side lacking T1 holds it in its part: the other side's words are the base's
    let ours = "# Plan\n\n### T1 (a)\n\none\n";
    let theirs = "# Plan\n\n### T2 (b)\n\ntwo\n";
    let got = base(&root, PLAN, "# Plan\n\n", [(&at, ours), (&at, theirs)]).unwrap();
    assert_eq!(got, "# Plan\n\n### T1 (a)\n\none\n");
}
