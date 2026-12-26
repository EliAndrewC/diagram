// The tier's move of a green snapshot in which a finding is folded under a box that `develop`'s filing rolled over into a part while the
// tier ran: promoted, the box off tasks.md, the finding in the part. Two shapes: one git merges with no conflict, laying the finding
// under develop's new box, and one it conflicts on, where the tick's rule alone would refuse the finding's loss.

use l7r_gate_core::ci::fixtures::git;
use std::fmt::Write as _;

use super::{on, promote, tiers, DEVELOP, STAGING, TASKS_MD};

const PART: &str = "specs/open/features/451-x/tasks/01-t82-to-t84.md";
const NOTE: &str = "      folded in: a finding [t83]\n";

// The open boxes `ids` as task-add writes them.
fn boxes(ids: &[&str]) -> String {
    ids.iter().fold(String::new(), |mut folded, id| {
        let _ = writeln!(folded, "- [ ] {id} filed\n      research: rendering");
        folded
    })
}

// A tasks.md whose open boxes stand under its `## Dependencies` heading, holding `text`.
fn tasks(text: &str) -> String {
    format!("# Tasks\n\n## Dependencies\n\n{text}")
}

// `boxes(ids)` with the finding folded under T83.
fn folded(ids: &[&str]) -> String {
    boxes(ids).replace(
        "T83 filed\n      research: rendering\n",
        &format!("T83 filed\n      research: rendering\n{NOTE}"),
    )
}

// (the base's boxes, the snapshot's, the boxes develop rolled, the box develop filed after the roll, git's merge-tree exit)
type Shape<'a> = (&'a [&'a str], &'a [&'a str], &'a [&'a str], &'a str, i32);

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.branch_merges_ruled_alike.
#[test]
fn a_finding_folded_under_a_box_develop_rolled_into_a_part_is_promoted_into_the_part() {
    let shapes: [Shape; 2] = [
        (
            &["T82", "T83"],
            &["T82", "T83", "T84"],
            &["T82", "T83"],
            "T85",
            0,
        ),
        (
            &["T82", "T83", "T84"],
            &["T82", "T83", "T84", "T86"],
            &["T82", "T83", "T84"],
            "T85",
            1,
        ),
    ];
    for (base, snapshot, rolled, filed, rc) in shapes {
        // a repository each: the first shape's promotion leaves its part in the tree
        let (_d, root) = tiers("fast-track-promote-rolled");
        let start = git(&root, &["rev-parse", DEVELOP]);
        let b = on(&root, &start, &[(TASKS_MD, &tasks(&boxes(base)))]);
        let green = on(
            &root,
            &b,
            &[
                ("rust/g.rs", "fn g() {}\n"),
                (TASKS_MD, &tasks(&folded(snapshot))),
            ],
        );
        let part = format!("<!-- Part 1 -->\n\n{}", boxes(rolled));
        let listed = tasks(&format!(
            "- `tasks/01-t82-to-t84.md`\n\n{}",
            boxes(&[filed])
        ));
        let now = on(&root, &b, &[(TASKS_MD, &listed), (PART, &part)]);
        git(&root, &["update-ref", DEVELOP, &now]);
        git(&root, &["update-ref", STAGING, &green]);
        let merge = ["merge-tree", "--write-tree", &green, &now];
        assert_eq!(
            super::super::super::unfinished::git(&root, &merge)
                .unwrap()
                .0,
            rc,
            "git's merge of {snapshot:?}"
        );
        let promoted = promote(&root, &green, &b, &now).unwrap();
        assert!(promoted.is_ok(), "{snapshot:?}: {promoted:?}");
        let to = promoted.unwrap_or_default();
        let show = |path: &str| git(&root, &["show", &format!("{to}:{path}")]);
        let want = format!("<!-- Part 1 -->\n\n{}", folded(rolled));
        assert_eq!(show(PART), want.trim_end(), "{snapshot:?}");
        let got = show(TASKS_MD);
        let added = snapshot
            .iter()
            .filter(|id| !base.contains(id))
            .all(|id| got.contains(*id));
        assert!(
            !got.contains("T83") && !got.contains("folded in") && added && got.contains(filed),
            "{got}"
        );
    }
}
