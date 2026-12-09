//! 477 T328, RED FIRST: a builder's plan section carries its feature's plan.md past the md-size bar on the base - its own
//! section, or the sections landed there since its tree was handed out - and the hand-in rolls the plan over into its `plan/`
//! parts (477 T238's `plan_parts`) before the first pass, so the commit holds plan.md within the bar and every section read back
//! whole. Old code: committed past the bar, for the next lane gate's md-size red (477's plan.md at 48,580 bytes, 2026-12-09).

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_shared::speckit::archive::{plan_parts, MD_BOUND};

use super::{clear, commit, handed, handed_out, landed, pool, DONE};

const PLAN: &str = "specs/9001-x/plan.md";

/// Task `n`'s open section, about 2,600 bytes.
fn section(n: usize) -> String {
    format!(
        "### T{n:02} (an open section)\n\n{}\n",
        "An open section's line, its task not yet built.\n".repeat(54)
    )
}

#[test]
fn a_hand_in_rolls_a_plan_its_section_carries_past_the_bar_over_into_its_parts() {
    let (_dir, root, tree) = pool("hand-in-plan-roll");
    let plan: String = std::iter::once("# Plan\n\n".to_owned())
        .chain((1..=7).map(section))
        .collect();
    assert!(plan.len() < MD_BOUND, "{}", plan.len());
    commit(
        &root,
        "the plan",
        &[(PLAN, &plan), ("specs/9001-x/tasks.md", "- [ ] T01 one\n")],
    );
    handed_out(&root, &tree);
    // the builder fills its section, the plan past the bar
    let filled = format!(
        "{plan}### T01 Approach (checklist part A)\n\n{}\n",
        "Filled.\n".repeat(400)
    );
    assert!(filled.len() > MD_BOUND, "{}", filled.len());
    put(&tree, PLAN, &filled);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    landed(&said);
    assert!(said.stdout.contains("hand-in: specs/9001-x/plan.md was past the 20000-byte md-size bar, so it rolled over (make plan-split, 477 T328): its oldest open sections moved whole into specs/9001-x/plan/01-"), "{}", said.stdout);
    let size = git(&root, &["cat-file", "-s", &format!("{DONE}:{PLAN}")]);
    assert!(size.parse::<usize>().unwrap() <= MD_BOUND, "{size}");
    let whole = plan_parts::full_with(&|rel: &str| {
        Some(git(&root, &["show", &format!("{DONE}:specs/9001-x/{rel}")]) + "\n")
    });
    assert!(whole.contains("### T07 (an open section)"), "{whole}");
    let filled_in = whole.contains("### T01 Approach (checklist part A)");
    assert!(filled_in, "{whole}");
}
