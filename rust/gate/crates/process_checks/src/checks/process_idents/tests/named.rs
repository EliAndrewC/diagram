// Each form a history.md entry names a source in, beside a task id, an adjacent decision id and an `ask:` trigger, reaches the
// `process-format` bundle with its text or a line saying none was found. These tests catch a source passed over in silence, which had
// true reasons ruled unsourced and cut.

use std::path::Path;

use super::super::capture::sources;
use crate::checks::tests::{held as repo, put};

const DIR: &str = "specs/open/features/243-some-feature";

fn holds(said: &str, parts: &[&str]) {
    for part in parts {
        assert!(said.contains(part), "{part} in {said}");
    }
}

fn research(root: &Path) {
    put(
        root,
        &format!("{DIR}/research.md"),
        "# Research\n\n## R1 - the incident\n\nThe first.\n\n## R3 - the reuse\n\nThe third.\n\n## R10 - ten\n\nThe tenth.\n",
    );
    put(
        root,
        &format!("{DIR}/research/02.md"),
        "## R4 - in a part\n\nThe fourth.\n",
    );
}

#[test]
fn a_research_section_is_read_in_every_form() {
    let root = repo("pi-named-research");
    research(&root);
    // the number beside it, a list and a range, the number earlier in the clause, across a line break, and a bare one
    let said = sources(
        &root,
        "## One (2026-09-13)\n\n- **Taken**: it (243\n  research R1).\n\n## Two\n\n- (243 D4, research R3 and R9); 243 R4.\n\n## Three (243 T06)\n\n- by research R3 to R4.\n\n## Four\n\n- by research R1.\n",
    );
    holds(
        &said,
        &[
            "- 243 research R1 (specs/open/features/243-some-feature/research.md):\n\n````text\n## R1 - the incident\n\nThe first.\n````\n",
            "- 243 research R3 (specs/open/features/243-some-feature/research.md):\n\n````text\n## R3 - the reuse\n\nThe third.\n````\n",
            "- 243 research R9: none found\n",
            "- 243 research R4 (specs/open/features/243-some-feature/research/02.md):\n\n````text\n## R4 - in a part",
            "- research R1: the entry names no feature for it\n",
        ],
    );
    let third = said.split("### Three").nth(1).unwrap();
    holds(
        third,
        &[
            "- 243 research R3: given above\n",
            "- 243 research R4: given above\n",
        ],
    );
    assert!(!said.contains("The tenth."), "{said}");
}

#[test]
fn an_amendment_and_the_decision_after_it_are_read() {
    let root = repo("pi-named-amendment");
    put(
        &root,
        &format!("{DIR}/plan.md"),
        "# Plan\n\n### Amendment 1 (FR-015)\n\nThe first.\n\n### Amendment 11 (FR-043)\n\nBy block.\n\n**D60 - a verdict a block** kept.\n\n### After\n",
    );
    put(
        &root,
        &format!("{DIR}/spec.md"),
        "# Spec\n\n## Amendment 2 (his words)\n\nThe second.\n",
    );
    let said = sources(
        &root,
        "## A verdict (2026-10-13, 243 amendment 11, FR-043, D60)\n\n- **Weighed**: as 243's amendments 2, 7 say; (243 D60).\n",
    );
    holds(
        &said,
        &[
            "- 243 amendment 11 (specs/open/features/243-some-feature/plan.md):\n\n````text\n### Amendment 11 (FR-043)\n\nBy block.",
            "- 243 amendment 2 (specs/open/features/243-some-feature/spec.md):\n\n````text\n## Amendment 2 (his words)",
            "- 243 amendment 7: none found\n",
            "- 243 D60 (specs/open/features/243-some-feature/plan.md):",
        ],
    );
    assert!(!said.contains("The first."), "{said}");
    assert_eq!(said.matches("- 243 D60 ").count(), 1, "{said}");
    // no adjacent form of it in the entry: the clause gives its feature
    let far = sources(&root, "## A verdict (243 amendment 11, FR-043, D60)\n");
    holds(
        &far,
        &["- 243 D60 (specs/open/features/243-some-feature/plan.md):"],
    );
}

#[test]
fn a_task_s_plan_section_and_brief_are_read() {
    let root = repo("pi-named-task");
    put(
        &root,
        &format!("{DIR}/plan.md"),
        "# Plan\n\n### T84 (the escape)\n\n- item 4\n\n### T85 (the replay)\n\n- 206 escapes\n",
    );
    let agents = root.join(".git/karo-lane/agents");
    std::fs::create_dir_all(&agents).unwrap();
    for (name, text) in [
        (
            "run-243-T84-2026-12-16T010000Z.log.prompt",
            "the older brief",
        ),
        (
            "run-243-T84-2026-12-17T010000Z.log.prompt",
            "the newer brief",
        ),
        ("run-243-T84-2026-12-18T010000Z.log", "no brief"),
    ] {
        std::fs::write(agents.join(name), text).unwrap();
    }
    let said = sources(
        &root,
        "## An escape\n\n- (243 T84's plan section, item 4), by 243 T84's brief and T85's brief.\n- 243 T84, T85's replay (its plan section); T99's plan section (243 T84).\n\n## None\n\n- (its plan section)\n",
    );
    holds(
        &said,
        &[
            "- 243 T84's plan section (specs/open/features/243-some-feature/plan.md):\n\n````text\n### T84 (the escape)\n\n- item 4\n````\n",
            "- 243 T84's brief (karo-lane/agents/run-243-T84-2026-12-17T010000Z.log.prompt):\n\n````text\nthe newer brief\n````\n",
            "- 243 T85's plan section (specs/open/features/243-some-feature/plan.md):",
            "- T99's plan section: the entry names no feature for it\n",
        ],
    );
    assert!(said.ends_with("### None\n\n"), "{said}");
    // a standalone task's, which is of no feature
    let own = "---\nid: S2\ntitle: two\ntype: Lane\n---\n\n### S2 (the slip)\n\n- item 5\n";
    put(&root, "specs/open/standalone-tasks/S2.md", own);
    std::fs::write(
        agents.join("run-standalone-S2-2026-12-17T010000Z.log.prompt"),
        "its brief",
    )
    .unwrap();
    let said = sources(
        &root,
        "## A slip\n\n- (S2's plan section), by S2's brief.\n",
    );
    holds(
        &said,
        &[
            "- standalone S2 (specs/open/standalone-tasks/S2.md): - [ ] S2 [touches: none] two\n",
            "- standalone S2's plan section (specs/open/standalone-tasks/",
            "- item 5\n",
            "- standalone S2's brief (karo-lane/agents/run-standalone-S2-2026-12-17T010000Z.log.prompt):\n\n````text\nits brief",
        ],
    );
    // a brief from before the lane kept them
    let said = sources(&root, "## Old (243 T85's brief)\n");
    holds(&said, &["- 243 T85's brief: not kept\n"]);
}

#[test]
fn a_reviewer_note_is_read_to_the_next_one() {
    let root = repo("pi-named-note");
    put(
        &root,
        "docs/process/reviewer-notes/part-17.md",
        "# Notes\n\n<!-- item: RN-210 -->\nCoverage in builders.\n\n<!-- item: RN-211 -->\nThe next, and last.\n",
    );
    let said = sources(
        &root,
        "## A step (RN-210, RN-211)\n\n- by RN-210 and RN-212.\n",
    );
    holds(
        &said,
        &[
            "- RN-210 (docs/process/reviewer-notes/part-17.md):\n\n````text\n<!-- item: RN-210 -->\nCoverage in builders.\n````\n",
            "- RN-211 (docs/process/reviewer-notes/part-17.md):\n\n````text\n<!-- item: RN-211 -->\nThe next, and last.\n````\n",
            "- RN-212: no such reviewer note found\n",
        ],
    );
    assert_eq!(said.matches("- RN-210 ").count(), 1, "{said}");
}
