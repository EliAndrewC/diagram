// 477 T588: a filing writes into plan.md and tasks.md alone - no archive move, no roll-over into numbered parts. Only the writer onto
// `staging` (`make file-staged`, the hand-in's commit) rolls over and archives, after its merge, so a part is never made on two sides
// (477 T577: 12 of the 27 merge episodes of 2026-12-15).

use std::fmt::Write as _;

use l7r_gate_core::ci::fixtures::put;

use super::{landed, quick_repo, words};
use crate::tests::{at_tier, env_of};

// RED FIRST (477 T588): a filing at review-tier `builder` archived the ticked boxes and the finished plan sections first (484 T59),
// writing tasks-done.md and plan-done.md in a clone or a builder's tree, which the other side's archive met as a conflict (B2, B8 of
// 2026-12-15). Now the ticked box and the finished section stay where they stand, for the writer's archive. Old code: both moved.
#[test]
fn a_filing_leaves_the_ticked_boxes_and_finished_sections_for_the_writer_s_archive() {
    let (_dir, root) = quick_repo("task-add-one-writer-archive");
    put(
        &root,
        "specs/9001-x/tasks.md",
        "- [x] T01 done\n- [ ] T02 open\n",
    );
    let plan =
        "# Plan\n\n### T01 (a finished section)\n\nDone.\n\n### T02 (an open section)\n\nOpen.\n";
    put(&root, "specs/9001-x/plan.md", plan);
    landed(&root);
    at_tier(&root, "builder");
    let (said, wrote) = super::super::cli_wrote_with(
        &words(&["9001"]),
        &root,
        "a finding beside a finished task",
        &env_of(&[]),
    );
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(!said.stdout.contains("archived"), "{}", said.stdout);
    let d = root.join("specs/9001-x");
    let tasks = std::fs::read_to_string(d.join("tasks.md")).unwrap();
    assert!(tasks.starts_with("- [x] T01 done\n"), "{tasks}");
    let now = std::fs::read_to_string(d.join("plan.md")).unwrap();
    assert!(now.starts_with(plan.trim_end()), "{now}");
    assert!(!d.join("tasks-done.md").exists() && !d.join("plan-done.md").exists());
    assert!(wrote.moved.is_empty(), "{wrote:?}");
}

// RED FIRST (477 T588): a filing whose section or box carried plan.md or tasks.md past the md-size bar rolled it over first into a
// new `plan/<n>-` or `tasks/<n>-` part (477 T328, T330) - the part each side named for itself, an add/add at the next merge (C1, C6,
// C7, B3, B4 of 2026-12-15). Now the section and the box go into plan.md and tasks.md past the bar, no part made; the writer onto
// `staging` rolls them over after its merge. Old code: both rolled over into parts.
#[test]
fn a_filing_past_the_bar_writes_into_plan_md_and_tasks_md_and_makes_no_part() {
    let (_dir, root) = quick_repo("task-add-one-writer-roll");
    let tasks: String = std::iter::once("# Tasks\n\n## Tasks\n\n".to_owned())
        .chain((2..=40).map(|n| {
            format!(
                "- [ ] T{n:02} open {}\n      research: rendering\n",
                "a finding's words ".repeat(26)
            )
        }))
        .collect();
    assert!(
        tasks.len() > 19_700 && tasks.len() < 20_000,
        "{}",
        tasks.len()
    );
    put(&root, "specs/9001-x/tasks.md", &tasks);
    let plan: String = std::iter::once("# Plan\n\n".to_owned())
        .chain((2..=8).map(|n| {
            format!(
                "### T{n:02} (an open section)\n\n{}\n",
                "An open section's line, its task not yet built.\n".repeat(54)
            )
        }))
        .collect();
    assert!(plan.len() > 17_000 && plan.len() < 20_000, "{}", plan.len());
    put(&root, "specs/9001-x/plan.md", &plan);
    landed(&root);
    at_tier(&root, "builder");
    let title = "a finding near the bar, its title long enough to carry the box past it";
    let (said, wrote) = super::super::cli_wrote_with(&words(&["9001"]), &root, title, &env_of(&[]));
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(!said.stdout.contains("rolled over"), "{}", said.stdout);
    let d = root.join("specs/9001-x");
    let (now_plan, now_tasks) = (
        std::fs::read_to_string(d.join("plan.md")).unwrap(),
        std::fs::read_to_string(d.join("tasks.md")).unwrap(),
    );
    assert!(now_plan.len() > 20_000 && now_plan.starts_with(plan.trim_end()));
    let mut boxed = String::new();
    let _ = write!(boxed, "- [ ] T41 {title}");
    assert!(
        now_tasks.len() > 20_000 && now_tasks.contains(&boxed),
        "{now_tasks}"
    );
    assert!(!d.join("plan").exists() && !d.join("tasks").exists());
    assert!(wrote.moved.is_empty(), "{wrote:?}");
}
