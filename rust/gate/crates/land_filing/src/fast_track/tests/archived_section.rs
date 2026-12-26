// The fast track's merge-tree (the promotion's merge under `staging`, a filing's lay onto `develop`) on a plan section one side
// archived and the other edited: it is archived, and the edit carried into its part in the tree written. A reopened task's second copy,
// beside the older one both sides hold, is read as archived too.

use super::super::super::branches::DEVELOP;
use super::{git, on, tiers};

const PLAN: &str = "specs/open/features/451-x/plan.md";
const OLD: &str = "specs/open/features/451-x/archive/plan-done/001-T2-T2.md";
const T2: &str = "specs/open/features/451-x/archive/plan-done/002-T2-T2.md";
const T3: &str = "specs/open/features/451-x/archive/plan-done/003-T3-T3.md";
const HEAD: &str = "# Plan\n\n### T1 (a)\n\none\n\n";

fn part(section: &str) -> String {
    format!("# part\n\n<!-- plan-archive: archived 2026-12-13 -->\n{section}")
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.archived_section_wins.
#[test]
fn a_section_one_side_archived_and_the_other_edited_is_archived_by_the_merge_tree_its_edit_in_the_part(
) {
    let (_d, root) = tiers("fast-track-archived-section");
    let d = git(&root, &["rev-parse", DEVELOP]);
    let two = "### T2 (b)\n\ntwo\n\n";
    let three = "### T3 (c)\n\nthree\n";
    // T2 reopened: an older copy archived before, on both sides
    let base = on(
        &root,
        &d,
        &[
            (PLAN, &format!("{HEAD}{two}{three}")),
            (OLD, &part("### T2 (b)\n\nolder\n")),
        ],
    );
    // staging: T2 edited, T3 archived; the commit taken in: T2 archived again, T3 edited
    let ours = on(
        &root,
        &base,
        &[
            (PLAN, &format!("{HEAD}### T2 (b)\n\ntwo, edited\n\n")),
            (T3, &part(three)),
        ],
    );
    let theirs = on(
        &root,
        &base,
        &[
            (PLAN, &format!("{HEAD}### T3 (c)\n\nthree, edited\n")),
            (T2, &part(two)),
        ],
    );
    let merged = super::super::spec_files::merged(&root, &ours, &theirs)
        .unwrap()
        .unwrap();
    let at = |path: &str| git(&root, &["show", &format!("{merged}:{path}")]);
    assert_eq!(at(PLAN), "# Plan\n\n### T1 (a)\n\none");
    assert_eq!(at(T2), part("### T2 (b)\n\ntwo, edited\n").trim_end());
    assert_eq!(at(T3), part("### T3 (c)\n\nthree, edited\n").trim_end());
    assert_eq!(at(OLD), part("### T2 (b)\n\nolder\n").trim_end());
}

// A part that holds the archived heading twice cannot take the open side's words: the merge-tree's settling says so with the plan's
// path, and writes no tree.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.archived_section_wins.
#[test]
fn a_part_holding_the_archived_heading_twice_is_said_with_the_plan_s_path() {
    let (_d, root) = tiers("fast-track-archived-twice");
    let d = git(&root, &["rev-parse", DEVELOP]);
    let base = on(&root, &d, &[(PLAN, &format!("{HEAD}### T2 (b)\n\ntwo\n"))]);
    let ours = on(
        &root,
        &base,
        &[(PLAN, &format!("{HEAD}### T2 (b)\n\ntwo, edited\n"))],
    );
    let twice = part("### T2 (b)\n\ntwo\n\n### T2 (b)\n\nagain\n");
    let theirs = on(&root, &base, &[(PLAN, HEAD), (T2, &twice)]);
    let said = super::super::spec_files::merged(&root, &ours, &theirs).unwrap();
    let why = said.unwrap_err();
    assert!(
        why.starts_with(PLAN) && why.contains("holds the heading `### T2 (b)` twice"),
        "{why}"
    );
}
