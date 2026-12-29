// The promotion's merge of two commits with two merge bases (a criss-cross). For its plan.md git's merge-tree hands the section rule a
// virtual base, the bases' own merge with its conflict markers in it, so a section the same at both real bases can end in a `<<<<<<<`
// line there. Would catch the rule reading such a section as changed by the side that kept it, and refusing the merge because the
// other side removed it. A section whose words equal any real base's, or the removing side's own copy in another plan file, was not
// changed.

use super::super::super::branches::DEVELOP;
use super::{git, on, tiers};

const PLAN: &str = "specs/open/features/451-x/plan.md";
const PART: &str = "specs/open/features/451-x/plan/01-t9-to-t13.md";
const OPEN: &str = "# Plan\n\n";

// `ids`' plan sections, one a task, under the plan's opening.
fn plan(ids: &[&str]) -> String {
    ids.iter().fold(OPEN.to_owned(), |mut out, i| {
        out.push_str(&section(i));
        out
    })
}

fn section(id: &str) -> String {
    format!("### {id} (a)\n\ntext of {id}\n\n")
}

// `a` merged with `b` by hand, `files` its resolution: the merge's id.
fn merge(root: &std::path::Path, a: &str, b: &str, files: &[(&str, &str)]) -> String {
    git(root, &["checkout", "-q", "--detach", a]);
    // the two sides conflict: git's answer is the conflict, resolved below
    let _ = super::super::super::unfinished::git(root, &["merge", "-q", "--no-commit", b]);
    for (rel, text) in files {
        karo_gate_core::ci::fixtures::put(root, rel, text);
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "a merge"]);
    git(root, &["rev-parse", "HEAD"])
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.branch_merges_ruled_alike.
#[test]
fn a_criss_cross_s_section_unchanged_at_a_real_base_or_in_the_other_side_s_part_is_not_changed() {
    let (_d, root) = tiers("fast-track-crossed");
    let d = git(&root, &["rev-parse", DEVELOP]);
    let start = on(&root, &d, &[(PLAN, &plan(&["T7", "T8"]))]);
    // two commits that each append a section: their merge conflicts, so the virtual base holds the conflict
    let a = on(&root, &start, &[(PLAN, &plan(&["T7", "T8", "T9"]))]);
    let b = on(&root, &start, &[(PLAN, &plan(&["T7", "T8", "T10"]))]);
    // each merged twice, T13 filed on both lines alike after the bases
    let both = plan(&["T7", "T8", "T9", "T10", "T13"]);
    let one = merge(&root, &a, &b, &[(PLAN, &both)]);
    let two = merge(&root, &b, &a, &[(PLAN, &both)]);
    let bases = git(&root, &["merge-base", "--all", &one, &two]);
    assert_eq!(bases.lines().count(), 2, "a criss-cross");
    // the green snapshot: code and a new section T12; develop: T9 to T13 rolled over into a part, T11 filed
    let green = on(
        &root,
        &one,
        &[
            ("rust/g.rs", "fn g() {}\n"),
            (PLAN, &plan(&["T7", "T8", "T9", "T10", "T13", "T12"])),
        ],
    );
    let rolled = format!("{OPEN}- `plan/01-t9-to-t13.md`\n\n### T7 (a)\n\ntext of T7\n\n### T8 (a)\n\ntext of T8\n\n### T11 (a)\n\ntext of T11\n");
    let parted = ["T9", "T10", "T13"]
        .iter()
        .fold("# part\n\n".to_owned(), |mut out, i| {
            out.push_str(&section(i));
            out
        });
    let now = on(&root, &two, &[(PLAN, &rolled), (PART, &parted)]);
    let merged = super::super::spec_files::merged(&root, &green, &now)
        .unwrap()
        .unwrap();
    let at = |path: &str| git(&root, &["show", &format!("{merged}:{path}")]);
    let want = format!("{OPEN}- `plan/01-t9-to-t13.md`\n\n### T7 (a)\n\ntext of T7\n\n### T8 (a)\n\ntext of T8\n\n### T11 (a)\n\ntext of T11\n\n### T12 (a)\n\ntext of T12");
    assert_eq!(at(PLAN), want);
    assert_eq!(at(PART), parted.trim_end());
}
