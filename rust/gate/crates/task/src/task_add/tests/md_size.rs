//! 484 T56: `check md-size` (armed by 484 T08) holds a feature's plan.md over the bar to its baseline row, and a filing appended a
//! 2,450-byte template stub to it - so every `make task-add` on a feature whose plan.md sat at its row was refused by quick's run of
//! the check (484 plan.md 33,893 bytes against its row on 2026-12-08). Past review-tier `builder` a builder writes no plan section
//! (461 T171, T173) and the stub is never filled, so the filing writes none there; at `builder` it still does.

use std::fmt::Write as _;

use l7r_gate_core::ci::fixtures::put;

use super::{landed, quick_repo, words};
use crate::tests::{at_tier, env_of};

/// A plan.md held at its size, as `check md-size` holds a baselined file to its row: quick's stand-in fails once it grows.
const HELD: &str = "quick:\n\t@sh held.sh\n\t@touch stamped # state write green-local quick\n";
const HELD_SH: &str = "grep -q 'red finding' specs/9001-x/tasks.md && echo red && exit 1\n[ \"$(wc -c < specs/9001-x/plan.md)\" -le \"$(cat row)\" ] && exit 0\necho 'md-size: specs/9001-x/plan.md is past the bytes its baseline row records'\nexit 1\n";

#[test]
fn a_filing_past_the_builder_s_review_tier_writes_no_plan_stub_so_a_plan_at_its_row_takes_it() {
    let (_dir, root) = quick_repo("task-add-md-size");
    put(&root, "Makefile", HELD);
    put(&root, "held.sh", HELD_SH);
    put(&root, "specs/9001-x/tasks.md", "- [x] T01 done\n");
    // no finished task's section, which a builder-tier filing would archive first (484 T59)
    let plan = "# Plan\n\n## Notes\n";
    put(&root, "specs/9001-x/plan.md", plan);
    put(&root, "row", &plan.len().to_string());
    landed(&root);
    let add = |title: &str| super::super::cli_with(&words(&["9001"]), &root, title, &env_of(&[]));
    at_tier(&root, "develop-to-main");
    let said = add("a finding at its row");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("task-add: T02 filed in specs/9001-x/tasks.md - no plan section: review-tier develop-to-main, where a builder writes none (484 T56)\n"), "{}", said.stdout);
    assert_eq!(
        std::fs::read_to_string(root.join("specs/9001-x/plan.md")).unwrap(),
        plan
    );
    let tasks = std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    assert!(
        tasks.contains("- [ ] T02 a finding at its row\n"),
        "{tasks}"
    );
    // a red filing withdrawn there takes out its box alone, plan.md never written
    let withdrawn = add("a red finding");
    assert_eq!(withdrawn.code, 2, "{}", withdrawn.stdout);
    assert!(
        withdrawn.stderr.contains("T03 withdrawn"),
        "{}",
        withdrawn.stderr
    );
    assert_eq!(
        std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap(),
        tasks
    );
    assert_eq!(
        std::fs::read_to_string(root.join("specs/9001-x/plan.md")).unwrap(),
        plan
    );
    // at review-tier `builder` the stub is written as before, and the held plan refuses it
    at_tier(&root, "builder");
    let refused = add("a finding at builder");
    assert_eq!(refused.code, 2, "{}", refused.stdout);
    assert!(
        refused.stderr.contains("T03 withdrawn"),
        "{}",
        refused.stderr
    );
    assert_eq!(
        std::fs::read_to_string(root.join("specs/9001-x/plan.md")).unwrap(),
        plan
    );
}

/// quick's stand-in for `check md-size` holding `file` of 9001 to the bytes in `row`.
fn held_on(file: &str) -> String {
    format!("[ \"$(wc -c < specs/9001-x/{file})\" -le \"$(cat row)\" ] && exit 0\necho 'md-size: specs/9001-x/{file} is past the bytes its baseline row records'\nexit 1\n")
}

/// RED FIRST (484 T59): a baselined tasks.md at its row took no box - 405's at 142,992 bytes with 130 ticked boxes never archived
/// (ticked before 449 T142's archive), 463's at 39,826 with 2. The filing archives the ticked boxes first, as the tick does, so the
/// box goes into the room they left. Old code: refused, code 2, the box withdrawn.
#[test]
fn a_filing_archives_the_ticked_boxes_first_so_a_tasks_md_at_its_row_takes_the_box() {
    let (_dir, root) = quick_repo("task-add-md-size-tasks");
    put(&root, "Makefile", HELD);
    put(&root, "held.sh", &held_on("tasks.md"));
    let note = "  - a finished task's note, long enough to leave room for a box\n".repeat(4);
    let tasks = format!("# Tasks\n\n- [x] T01 done\n{note}- [ ] T02 open\n");
    put(&root, "specs/9001-x/tasks.md", &tasks);
    put(&root, "row", &tasks.len().to_string());
    landed(&root);
    at_tier(&root, "develop-to-main");
    let said = super::super::cli_with(
        &words(&["9001"]),
        &root,
        "a finding at its row",
        &env_of(&[]),
    );
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(
        said.stdout
            .starts_with("task-add: archived the ticked task(s) T01 to tasks-done.md\n"),
        "{}",
        said.stdout
    );
    let d = root.join("specs/9001-x");
    let now = std::fs::read_to_string(d.join("tasks.md")).unwrap();
    assert!(
        now.contains(" a finding at its row\n") && !now.contains("T01"),
        "{now}"
    );
    assert!(now.len() <= tasks.len(), "{now}");
    let done = std::fs::read_to_string(d.join("tasks-done.md")).unwrap();
    assert!(done.contains(&format!("- [x] T01 done\n{note}")), "{done}");
}

/// RED FIRST (484 T59): at review-tier `builder` the filing's stub grew a plan.md at its row; the plan sections of ticked tasks move
/// to plan-done.md first, as the tick moves them, and the stub goes into their room. Old code: refused, code 2.
#[test]
fn at_the_builder_s_review_tier_a_filing_archives_the_finished_plan_sections_first() {
    let (_dir, root) = quick_repo("task-add-md-size-plan");
    put(&root, "Makefile", HELD);
    put(&root, "held.sh", &held_on("plan.md"));
    put(
        &root,
        "specs/9001-x/tasks.md",
        "- [x] T01 done\n- [ ] T02 open\n",
    );
    let finished = format!(
        "### T01 (a finished section)\n\n{}",
        "A finished section's line.\n".repeat(120)
    );
    let plan = format!("# Plan\n\n{finished}\n### T02 (an open section)\n\nOpen.\n");
    put(&root, "specs/9001-x/plan.md", &plan);
    put(&root, "row", &plan.len().to_string());
    landed(&root);
    at_tier(&root, "builder");
    let said = super::super::cli_with(
        &words(&["9001"]),
        &root,
        "a finding at builder",
        &env_of(&[]),
    );
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(said.stdout.starts_with("task-add: archived the plan sections of T01 to plan-done.md\ntask-add: archived the ticked task(s) T01 to tasks-done.md\n"), "{}", said.stdout);
    let d = root.join("specs/9001-x");
    let now = std::fs::read_to_string(d.join("plan.md")).unwrap();
    let tid = said
        .stdout
        .split("task-add: ")
        .find_map(|s| s.split_once(" filed in "))
        .map(|(t, _)| t.to_owned())
        .unwrap();
    assert!(
        now.contains(&format!("### {tid} ("))
            && now.contains("### T02 (")
            && !now.contains("### T01 ("),
        "{now}"
    );
    assert!(now.len() <= plan.len(), "{now}");
    let done = std::fs::read_to_string(d.join("plan-done.md")).unwrap();
    assert!(done.contains("### T01 (a finished section)"), "{done}");
}

/// quick's stand-in for `check md-size` holding 9001's plan.md to the bar, as it holds a plan.md declared rolling (477 T328).
const BAR_SH: &str = "[ \"$(wc -c < specs/9001-x/plan.md)\" -le 20000 ] && exit 0\necho 'md-size: specs/9001-x/plan.md is over the 20,000-byte bar'\nexit 1\n";

/// RED FIRST (477 T328): a plan.md of open sections near the md-size bar, with nothing finished to archive, took the builder-tier
/// stub past the bar and quick refused the filing (477's plan.md: 40,984 bytes against its 25,108 row, 2026-12-09, every section an
/// open task's). The filing now rolls the plan over first, its oldest open sections moved whole into `plan/` parts (477 T238's
/// `plan_parts`), so the stub goes into plan.md within the bar; the parts are named among what it wrote. Old code: refused, code 2.
#[test]
fn at_the_builder_s_review_tier_a_filing_rolls_a_plan_near_the_bar_over_into_its_parts_first() {
    let (_dir, root) = quick_repo("task-add-md-size-roll");
    put(&root, "Makefile", HELD);
    put(&root, "held.sh", BAR_SH);
    let ids = 2..=8;
    let tasks = ids.clone().fold(String::new(), |mut s, n| {
        let _ = writeln!(s, "- [ ] T{n:02} open");
        s
    });
    put(&root, "specs/9001-x/tasks.md", &tasks);
    let plan: String = std::iter::once("# Plan\n\n".to_owned())
        .chain(ids.map(|n| {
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
    let (said, wrote) = super::super::cli_wrote_with(
        &words(&["9001"]),
        &root,
        "a finding near the bar",
        &env_of(&[]),
    );
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(said.stdout.starts_with("task-add: specs/9001-x/plan.md would run past the 20000-byte md-size bar with this filing's section, so it rolled over first (make plan-split, 477 T328): its oldest open sections moved whole into specs/9001-x/plan/01-"), "{}", said.stdout);
    let d = root.join("specs/9001-x");
    let now = std::fs::read_to_string(d.join("plan.md")).unwrap();
    assert!(now.len() <= 20_000, "{}", now.len());
    assert!(now.contains("### T09 ("), "{now}");
    let whole = l7r_shared::speckit::archive::plan_parts::full(&d);
    assert!(whole.starts_with(plan.trim_end()), "{whole}");
    let parts: Vec<_> = wrote
        .moved
        .iter()
        .filter(|m| m.path.starts_with(d.join("plan")))
        .collect();
    let fresh = !parts.is_empty() && parts.iter().all(|m| m.before.is_none());
    assert!(fresh, "{wrote:?}");
}

/// 477 T328: a roll-over that cannot read the plan is said on stderr and the filing goes on; one with room writes and says nothing.
#[test]
fn a_roll_over_that_cannot_read_the_plan_is_said_and_one_with_room_says_nothing() {
    let dir = l7r_shared::tempdir::TempDir::new("task-add-roll-unread");
    let d = dir.join("specs/9001-x");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("plan.md"), [0xff, 0xfe]).unwrap();
    let (mut out, mut err) = (String::new(), String::new());
    super::super::rolled(&dir, &d, 10, &super::super::PLAN_ROLL, &mut out, &mut err);
    assert_eq!(out, "");
    assert!(err.starts_with("task-add: specs/9001-x/plan.md could not roll over before the section went in (477 T328): "), "{err}");
    std::fs::write(d.join("plan.md"), "# Plan\n").unwrap();
    err.clear();
    super::super::rolled(&dir, &d, 10, &super::super::PLAN_ROLL, &mut out, &mut err);
    assert_eq!((out.as_str(), err.as_str()), ("", ""));
}

/// A title long enough that its box carries the tasks.md below past the bar.
const TITLE: &str = "a finding near the bar, its title long enough to carry the box past it";

/// quick's stand-in for `check md-size` holding 9001's tasks.md to the bar, as it holds a tasks.md declared rolling (477 T330).
const TASKS_BAR_SH: &str = "[ \"$(wc -c < specs/9001-x/tasks.md)\" -le 20000 ] && exit 0\necho 'md-size: specs/9001-x/tasks.md is over the 20,000-byte bar'\nexit 1\n";

/// RED FIRST (477 T330): a tasks.md of open tasks near the md-size bar, nothing ticked to archive, took the filing's box past the bar
/// and quick refused it. The filing now rolls tasks.md over first, its oldest open tasks moved whole into `tasks/` parts, so the box
/// goes into tasks.md within the bar; the parts are named among what it wrote. Old code: refused, code 2.
#[test]
fn a_filing_rolls_a_tasks_md_near_the_bar_over_into_its_parts_first() {
    let (_dir, root) = quick_repo("task-add-md-size-tasks-roll");
    put(&root, "Makefile", HELD);
    put(&root, "held.sh", TASKS_BAR_SH);
    let tasks: String = std::iter::once("# Tasks\n\n## Tasks\n\n".to_owned())
        .chain((2..=40).map(|n| {
            format!(
                "- [ ] T{n:02} open {}\n      research: rendering\n",
                "a finding's words ".repeat(26)
            )
        }))
        .collect();
    // the box carries it past the bar: what stays within it with no filing
    let boxed = crate::task_add::add_box(&tasks, "T41", TITLE, false)
        .text
        .len();
    assert!(
        tasks.len() < 20_000 && tasks.len() + boxed > 20_000,
        "{}",
        tasks.len()
    );
    put(&root, "specs/9001-x/tasks.md", &tasks);
    put(&root, "specs/9001-x/plan.md", "# Plan\n");
    landed(&root);
    at_tier(&root, "develop-to-main");
    let (said, wrote) = super::super::cli_wrote_with(&words(&["9001"]), &root, TITLE, &env_of(&[]));
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(said.stdout.starts_with("task-add: specs/9001-x/tasks.md would run past the 20000-byte md-size bar with this filing's box, so it rolled over first (477 T330): its oldest open tasks moved whole into specs/9001-x/tasks/01-"), "{}", said.stdout);
    let d = root.join("specs/9001-x");
    let now = std::fs::read_to_string(d.join("tasks.md")).unwrap();
    assert!(now.len() <= 20_000, "{}", now.len());
    assert!(now.contains(&format!("- [ ] T41 {TITLE}")), "{now}");
    let whole = l7r_shared::speckit::archive::tasks_parts::full(&d);
    assert!(whole.starts_with(tasks.trim_end()), "{whole}");
    let parts: Vec<_> = wrote
        .moved
        .iter()
        .filter(|m| m.path.starts_with(d.join("tasks")))
        .collect();
    let fresh = !parts.is_empty() && parts.iter().all(|m| m.before.is_none());
    assert!(fresh, "{wrote:?}");
}
