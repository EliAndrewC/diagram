// The plan section taken back with the tick. An eject that unticks a task moves the plan section that its tick archived back into the
// open plan. Left in the archive, it would have the repair's own tick refused for want of a `### T<n> Approach` block in plan.md.

use super::super::eject;
use super::{World, NOW, TASKS_MD};

const PLAN: &str = "specs/open/features/451-x/plan.md";
const PART: &str = "specs/open/features/451-x/archive/plan-done/001-T2-T2.md";
const INDEX: &str = "specs/open/features/451-x/archive/index.json";
const FLAT: &str = "specs/open/features/451-x/plan-done.md";

const T1: &str = "### T1 a\n\nT1's plan.\n\n";
const T2: &str = "### T2 c\n\nT2's plan.\n\n#### its detail\n\nmore.\n\n### T2 Approach (checklist part A)\n\n1. **x** y\n\n";
const HEAD: &str = "# Plan\n\n## Decisions\n\nD1 a decision.\n\n";

// The world after a change of T2 and its tick, which took its box to tasks-done.md and its plan section to the archive. `files` are the
// archive's files after the tick, in which the section may have been edited since. Returns the change's sha too.
fn ticked(tag: &str, files: &[(&str, &str)]) -> (World, String) {
    let w = World::new(
        tag,
        &[
            (TASKS_MD, "- [ ] T1 a\n- [ ] T2 c\n"),
            (PLAN, &format!("{HEAD}{T1}{T2}")),
        ],
    );
    let change = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    let mut all = vec![
        (TASKS_MD, "- [ ] T1 a\n"),
        ("specs/open/features/451-x/tasks-done.md", "- [x] T2 c\n"),
    ];
    let plan =
        format!("{HEAD}{T1}<!-- plan-archive: T2 to T2 moved to plan-done.md, 2026-12-10 -->\n");
    all.push((PLAN, &plan));
    all.extend_from_slice(files);
    w.on_staging("451 T2 ticked (promoted onto develop, check-1)", &all);
    (w, change)
}

// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn an_unticked_task_s_archived_plan_section_goes_back_to_the_open_plan() {
    let index = "{\n  \"bound\": 20000,\n  \"parts\": {\"plan-done.md\": [\"plan-done/001-T2-T2.md\"]},\n  \"tasks\": {\"plan-done.md\": {\"T2\": [\"plan-done/001-T2-T2.md\"]}}\n}\n";
    let part = format!("# 451-x - plan-done.md, part 1 (T2 to T2)\n\n<!-- plan-archive: archived 2026-12-10 -->\n{}", T2.replace('y', "y, edited"));
    let (w, change) = ticked("eject-untick-plan", &[(PART, &part), (INDEX, index)]);
    assert!(eject(&w.tree, NOW, &w.ejection(&change)).is_ok());
    let revert = w.staging();
    let plan = w.at(&revert, PLAN).unwrap();
    assert!(
        plan.contains(&T2.replace('y', "y, edited")),
        "the section back in the open plan, as the archive held it: {plan}"
    );
    assert!(plan.starts_with(&format!("{HEAD}{T1}")), "{plan}");
    assert_eq!(w.at(&revert, PART), None, "the part it alone held removed");
    let index: serde_json::Value = serde_json::from_str(&w.at(&revert, INDEX).unwrap()).unwrap();
    assert_eq!(index["parts"]["plan-done.md"], serde_json::json!([]));
    assert!(index["tasks"]["plan-done.md"].get("T2").is_none());
    assert_eq!(w.log()[1]["unticked"], "T2");
}

// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn a_flat_plan_done_keeps_its_other_sections_and_markers() {
    let flat = format!("# 451-x - the plan's finished sections\n\n<!-- plan-archive: archived 2026-12-09 -->\n### T5 e\n\nT5's.\n\n<!-- plan-archive: archived 2026-12-10 -->\n{T2}<!-- plan-archive: archived 2026-12-11 -->\n### T6 f\n\nT6's.\n");
    let (w, change) = ticked("eject-untick-plan-flat", &[(FLAT, &flat)]);
    assert!(eject(&w.tree, NOW, &w.ejection(&change)).is_ok());
    let revert = w.staging();
    assert_eq!(
        w.at(&revert, FLAT).as_deref(),
        Some("# 451-x - the plan's finished sections\n\n<!-- plan-archive: archived 2026-12-09 -->\n### T5 e\n\nT5's.\n\n<!-- plan-archive: archived 2026-12-10 -->\n<!-- plan-archive: archived 2026-12-11 -->\n### T6 f\n\nT6's.\n")
    );
    let plan = w.at(&revert, PLAN).unwrap();
    assert!(plan.ends_with(T2), "{plan}");
}

// A tick that archived no plan section of its task moves none back. Here the task was ticked and its section archived, then came the
// change, then a tick of the box alone.
// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn a_section_the_tick_did_not_archive_stays_archived() {
    let flat = format!("<!-- plan-archive: archived 2026-12-09 -->\n{T2}");
    let w = World::new(
        "eject-untick-plan-earlier",
        &[
            (TASKS_MD, "- [ ] T1 a\n- [ ] T2 c\n"),
            (PLAN, &format!("{HEAD}{T1}")),
            (FLAT, &flat),
        ],
    );
    let change = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    w.on_staging(
        "451 T2 ticked",
        &[
            (TASKS_MD, "- [ ] T1 a\n"),
            ("specs/open/features/451-x/tasks-done.md", "- [x] T2 c\n"),
        ],
    );
    assert!(eject(&w.tree, NOW, &w.ejection(&change)).is_ok());
    let revert = w.staging();
    assert_eq!(w.log()[1]["unticked"], "T2");
    assert_eq!(w.at(&revert, FLAT), Some(flat));
    assert_eq!(w.at(&revert, PLAN), Some(format!("{HEAD}{T1}")));
}

// The tick archived the section, but the archive no longer holds it: its index names a part that is gone from disk, and the flat
// record lacks it. Nothing is moved, and the box is still unticked.
// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn a_section_the_archive_no_longer_holds_moves_nothing() {
    let index = "{\n  \"parts\": {\"plan-done.md\": [\"plan-done/001-T2-T2.md\"]},\n  \"tasks\": {\"plan-done.md\": {\"T2\": [\"plan-done/001-T2-T2.md\"]}}\n}\n";
    let flat = "<!-- plan-archive: archived 2026-12-09 -->\n### T5 e\n\nT5's.\n";
    let (w, change) = ticked("eject-untick-plan-gone", &[(INDEX, index), (FLAT, flat)]);
    let before = w.at(&w.staging(), PLAN);
    assert!(eject(&w.tree, NOW, &w.ejection(&change)).is_ok());
    let revert = w.staging();
    assert_eq!(w.log()[1]["unticked"], "T2");
    assert_eq!(w.at(&revert, PLAN), before);
    assert_eq!(w.at(&revert, FLAT).as_deref(), Some(flat));
}

// The tick closed the feature and moved it to the closed ones: the eject finds the box and the section where they stood before it, and the
// feature is back among the open ones with both.
// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn a_feature_its_tick_closed_goes_back_to_the_open_ones_with_its_task_and_section() {
    let (open, closed) = ("specs/open/features/452-y", "specs/closed/features/452-y");
    let at = |home: &str, file: &str| format!("{home}/{file}");
    let w = World::new(
        "eject-untick-shelved",
        &[
            (&at(open, "tasks.md"), "- [x] T1 a\n- [ ] T2 c\n"),
            (&at(open, "plan.md"), &format!("{HEAD}{T1}{T2}")),
        ],
    );
    let change = w.on_staging("452 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    w.on_staging(
        "452 T2 ticked",
        &[
            (&at(open, "tasks.md"), ""),
            (&at(open, "plan.md"), ""),
            (&at(closed, "tasks.md"), "- [x] T1 a\n"),
            (&at(closed, "tasks-done.md"), "- [x] T2 c\n"),
            (&at(closed, "plan.md"), &format!("{HEAD}{T1}")),
            (
                &at(closed, "plan-done.md"),
                &format!("<!-- plan-archive: archived 2026-12-10 -->\n{T2}"),
            ),
        ],
    );
    // git's own move leaves no empty folder behind
    std::fs::remove_dir(w.tree.join(open)).unwrap();
    let e = super::Ejection {
        feature: "452-y".to_owned(),
        ..w.ejection(&change)
    };
    assert!(eject(&w.tree, NOW, &e).is_ok());
    let revert = w.staging();
    assert_eq!(w.log()[1]["unticked"], "T2");
    let tasks = w.at(&revert, &at(open, "tasks.md")).unwrap();
    assert!(tasks.contains("- [ ] T2 c\n"), "{tasks}");
    let plan = w.at(&revert, &at(open, "plan.md")).unwrap();
    assert!(plan.contains(T2), "{plan}");
    assert_eq!(w.at(&revert, &at(closed, "tasks.md")), None);
    assert_eq!(w.at(&revert, "rust/c.rs"), None);
}
