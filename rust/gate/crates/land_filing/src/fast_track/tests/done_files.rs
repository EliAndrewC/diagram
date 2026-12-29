// The merge of two tiers where each archived sections in one feature's plan-done.md: `develop`'s first, `staging`'s own after them, though
// one of these stands before the base's last. Would catch the promotion of bece3d2c30, stopped on that file alone and made by hand.

use karo_gate_core::ci::fixtures::git;

use super::super::super::branches::DEVELOP;
use super::{on, tiers};

const DONE: &str = "specs/open/features/451-x/plan-done.md";

fn plan(ids: &[&str]) -> String {
    let section = |id: &&str| {
        format!("<!-- plan-archive: archived 2026-12-25 -->\n### {id} (a)\n\ntext of {id}\n\n")
    };
    "# 451-x\n\n".to_owned() + &ids.iter().map(section).collect::<String>()
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.branch_merges_ruled_alike.
#[test]
fn both_sides_sections_are_kept_and_an_edited_one_stops_the_merge() {
    let (_d, root) = tiers("done-files");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let base = on(&root, &start, &[(DONE, &plan(&["T1", "T15"]))]);
    let theirs = on(&root, &base, &[(DONE, &plan(&["T1", "T15", "T9"]))]);
    let merged = |text: &str| {
        let ours = on(&root, &base, &[(DONE, text)]);
        super::super::spec_files::merged(&root, &ours, &theirs).unwrap()
    };
    let ours = plan(&["T1", "T17", "T15", "T19"]);
    let of = merged(&ours).unwrap();
    assert_eq!(
        git(&root, &["show", &format!("{of}:{DONE}")]),
        plan(&["T1", "T15", "T9", "T17", "T19"]).trim_end()
    );
    let why = merged(&ours.replace("### T15 (a)", "### T15 (other words)")).unwrap_err();
    assert!(
        why.starts_with(DONE) && why.contains("changed a section"),
        "{why}"
    );
}
