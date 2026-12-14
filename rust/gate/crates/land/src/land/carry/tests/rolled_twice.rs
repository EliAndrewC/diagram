//! A plan both trees rolled over from one base into parts of different names (477 T465): the sections both moved stood in two
//! parts once the opening's lists were merged as sets (477 T427), so a task read twice - 477 T453's stub at the end of
//! `plan/50-t450-to-t453.md` (the clone's roll, 1a034f1684) and the start of `plan/51-t453-to-t442.md` (staging's, ce5dbdd847),
//! both listed by the filing's merge f1580214d7 on 2026-12-13. The resolution keeps one copy, the first in the plan's reading order.

use l7r_shared::speckit::archive::plan_parts::{self, END, MARK};

use super::super::super::tests::has;
use super::super::super::unfinished::tests::repo;
use super::{at_builder, carried, commit, git, layout};

const PLAN: &str = "specs/451-x/plan.md";

/// A plan.md split into the parts `parts` names, with `tail`'s sections after the list's end.
fn plan(parts: &[&str], tail: &str) -> String {
    let list: String = parts
        .iter()
        .fold(String::new(), |l, p| l + "- `plan/" + p + ".md`\n");
    format!("# Plan\n\n## Task sections\n\n{MARK}\n{list}{END}\n\n{tail}")
}

/// Task `n`'s stub section.
fn stub(n: u32) -> String {
    format!("### T{n} (a finding)\n\nits stub\n\n### T{n} Approach (checklist part A)\n\n1. **The goal.** a place\n\n")
}

/// A part numbered `n` holding `body`, as a roll-over writes it.
fn part(n: u32, body: &str) -> String {
    format!("<!-- Part {n} of specs/451-x/plan.md, its open task sections, whole and in order (477 T238); plan.md lists every part -->\n\n{body}")
}

#[test]
fn sections_both_trees_rolled_into_differently_named_parts_are_kept_once() {
    let (dir, root) = repo("carry-rolled-twice");
    let (one, two, three) = (stub(1), stub(2), stub(3));
    commit(
        &root,
        "a split plan",
        &[
            ("Makefile", "quick:\n\t@true\n"),
            (PLAN, &plan(&["01-t1"], &format!("{two}{three}"))),
            ("specs/451-x/plan/01-t1.md", &part(1, &one)),
        ],
    );
    layout(&root);
    at_builder(&root);
    let mut trees = Vec::new();
    for (name, files) in [
        // the first tree rolled T2 alone, keeping T3 after the list's end
        (
            "one",
            vec![
                (PLAN, plan(&["01-t1", "02-t2"], &three)),
                ("specs/451-x/plan/02-t2.md", part(2, &two)),
            ],
        ),
        // the second rolled T2 and T3 together, from the same base
        (
            "two",
            vec![
                (PLAN, plan(&["01-t1", "02-t2-to-t3"], "")),
                (
                    "specs/451-x/plan/02-t2-to-t3.md",
                    part(2, &format!("{two}{three}")),
                ),
            ],
        ),
    ] {
        let at = dir.join(name);
        git(
            &root,
            &["worktree", "add", "-q", "-b", name, &at.to_string_lossy()],
        );
        let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
        commit(&at, &format!("{name}'s roll-over"), &files);
        trees.push(at);
    }
    let (code, out, err) = carried(&root, &trees[0]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    let (code, out, err) = carried(&root, &trees[1]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    // RED FIRST (477 T465): before the rule the whole plan read T2's sections twice, once from each tree's part
    let whole = plan_parts::full(&root.join("specs/451-x"));
    for head in ["### T1 (", "### T2 (", "### T2 Approach", "### T3 ("] {
        assert_eq!(whole.matches(head).count(), 1, "{head}:\n{whole}");
    }
    // the second tree's part, listed first by number, keeps T2; the first tree's, holding nothing else, is gone with its line
    let text = std::fs::read_to_string(root.join(PLAN)).unwrap();
    let (got, want) = (
        plan_parts::listed(&text),
        ["plan/01-t1.md", "plan/02-t2-to-t3.md"],
    );
    assert_eq!(got, want, "{text}");
    assert!(!root.join("specs/451-x/plan/02-t2.md").exists(), "{text}");
    assert!(whole.contains("its stub"), "{whole}");
    has(&out, "a section both sides rolled over kept once");
}
