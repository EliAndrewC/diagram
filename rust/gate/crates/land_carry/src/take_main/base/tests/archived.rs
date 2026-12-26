// A section that one side archived at its tick while the other edited it: `develop` ticked a task and moved its section to an archive
// part, and main held the section open with a builder's change. A merge that stopped here would keep a snapshot of `develop` from being
// brought onto main. So the archived section wins, the open side's words are carried into its archive part, and the merge does not
// stop.

use super::super::super::super::branches::DEVELOP;
use super::{commit_to, git, merged, world, Based, MAIN_REF};

const PLAN: &str = "specs/open/features/451-x/plan.md";
const DEV_PART: &str = "specs/open/features/451-x/archive/plan-done/001-T2-T2.md";
const MAIN_PART: &str = "specs/open/features/451-x/archive/plan-done/002-T3-T3.md";

const T1: &str = "### T1 (a)\n\none\n\n";
const STUB: &str = "### T2 (<why>)\n\nstub\n\n### T2 Approach (checklist part A)\n\n1. <goal>\n\n";
const FILLED: &str =
    "### T2 (the reason)\n\nfilled\n\n### T2 Approach (checklist part A)\n\n1. goal\n\n";
const T3: &str = "### T3 (c)\n\nthree\n";

// An archive part holding `sections` as `make archive-split` writes one.
fn part(sections: &str) -> String {
    format!(
        "# 451-x - plan-done.md, part 1\n\n<!-- plan-archive: archived 2026-12-13 -->\n{sections}"
    )
}

fn marker(range: &str) -> String {
    format!(
        "<!-- plan-archive: {range} moved to plan-done.md, 2026-12-13 (feature 375 FR-044) -->\n"
    )
}

fn read(tree: &std::path::Path, rel: &str) -> String {
    std::fs::read_to_string(tree.join(rel)).unwrap()
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.archived_section_wins.
#[test]
fn a_section_one_side_archived_and_the_other_edited_is_archived_its_edit_carried_into_the_part() {
    let (_dir, _root, tree) = world("base-archived");
    let base = commit_to(
        &tree,
        DEVELOP,
        &[(PLAN, &format!("# Plan\n\n{T1}{STUB}{T3}"))],
        DEVELOP,
    );
    git(&tree, &["update-ref", MAIN_REF, &base]);
    // develop: T2 filled and archived at its tick (its marker on T1's tail); T3 edited
    let develop = commit_to(
        &tree,
        DEVELOP,
        &[
            (
                PLAN,
                &format!(
                    "# Plan\n\n{T1}{}### T3 (c)\n\nthree, edited\n",
                    marker("T2 to T2")
                ),
            ),
            (DEV_PART, &part(FILLED)),
        ],
        DEVELOP,
    );
    // main: T2 filled the same way and its Approach amended since; T3 archived at main's own tick
    let amended = FILLED.replace("1. goal\n", "1. goal\n2. amended\n");
    commit_to(
        &tree,
        &base,
        &[
            (
                PLAN,
                &format!("# Plan\n\n{T1}{amended}{}", marker("T3 to T3")),
            ),
            (MAIN_PART, &part(T3)),
        ],
        MAIN_REF,
    );
    git(&tree, &["checkout", "-q", "--detach", &develop]);
    let Ok(Based::Merged { resolved, .. }) = merged(&tree, DEVELOP) else {
        panic!("{:?}", merged(&tree, DEVELOP));
    };
    assert!(resolved.iter().any(|r| r.starts_with(PLAN)), "{resolved:?}");
    // both archived sections out of the open plan, and `develop`'s marker kept, since a plan's markers are those of the side merged
    // onto
    assert_eq!(
        read(&tree, PLAN),
        format!("# Plan\n\n{T1}{}", marker("T2 to T2"))
    );
    // each archive part holds the other side's edit: main's amendment in develop's part, develop's edit in main's
    assert_eq!(read(&tree, DEV_PART), part(&amended));
    assert_eq!(
        read(&tree, MAIN_PART),
        part("### T3 (c)\n\nthree, edited\n")
    );
    assert_eq!(git(&tree, &["status", "--porcelain"]), "");
}
