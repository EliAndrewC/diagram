// 497 T71, RED FIRST on lane-624's case: a feature with ticked tasks and no plan review, one open task's line of it reworded. The push
// asks its review only where it ticks a task, changes a section of the plan or takes the record away; the hand-in is told of it.

use std::path::{Path, PathBuf};

use super::super::super::template::stubs;
use super::super::super::tests::{feature_at, git, repo, repo_at};
use super::super::{push_owed, unreviewed};

const DONE: &str = "## T04 the drain\n\n- one drain a tub\n\n";
const REVIEW: &str = "plan-review.json";

// Feature 476, its T04 ticked and its section still in plan.md, T05 open, no review of it, committed at review-tier `tier`.
fn world(root: l7r_base::tempdir::TempDir) -> (l7r_base::tempdir::TempDir, PathBuf) {
    let plan = format!("# plan\n\nThe yard.\n\n{DONE}## T05 the bath\n\n- by the kitchen\n");
    let dir = feature_at(&root, Some(&plan), None, "476-x");
    let tasks = "# Tasks\n\n- [x] T04 the drain\n- [ ] T05 once R0 lands: the bath\n";
    std::fs::write(dir.join("tasks.md"), tasks).unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    (root, dir)
}

// `file` of the feature with `from` made `to`.
fn edit(dir: &Path, file: &str, from: &str, to: &str) {
    let text = std::fs::read_to_string(dir.join(file)).unwrap();
    assert!(text.contains(from), "{file}: {from}");
    std::fs::write(dir.join(file), text.replace(from, to)).unwrap();
}

// `change` committed on a fresh world: the rules its push is held on, and what the hand-in is told of it.
fn pushed(change: impl Fn(&Path)) -> (Vec<&'static str>, Vec<(String, Option<String>)>) {
    let (root, dir) = world(repo());
    change(&dir);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "work"]);
    let owed = push_owed(&root, "HEAD^..HEAD", "HEAD");
    let told = unreviewed(&root, "HEAD^..HEAD", "HEAD");
    (owed.into_iter().map(|(_, rule, _)| rule).collect(), told)
}

const MISSING: [&str; 1] = ["plan-review-missing"];

// Asserts PLAN_REVIEWED_BEFORE_TICK.push_scope.
#[test]
fn an_open_task_s_line_reworded_or_text_moved_unchanged_asks_no_plan_review() {
    let quiet = (Vec::new(), vec![("specs/476-x".to_owned(), None)]);
    // lane-624's: one open task's line
    let reworded = |d: &Path| edit(d, "tasks.md", "once R0 lands:", "(waits: R0 lands)");
    assert_eq!(pushed(reworded), quiet);
    // the roll-over of 102d68ff39: the finished section and its box to the archive, then both folded into parts
    let moved = |d: &Path| {
        edit(
            d,
            "plan.md",
            DONE,
            "<!-- plan-archive: T04 moved to plan-done.md, 2026-12-20 -->\n",
        );
        let head = "# 476-x - the plan's finished sections\n\n";
        std::fs::write(d.join("plan-done.md"), format!("{head}{DONE}")).unwrap();
        edit(d, "tasks.md", "- [x] T04 the drain\n", "");
        std::fs::write(d.join("tasks-done.md"), "# done\n\n- [x] T04 the drain\n").unwrap();
    };
    assert_eq!(pushed(moved), quiet);
    let folded = |d: &Path| {
        moved(d);
        l7r_records::features::archive::fold(d, true).unwrap();
        assert!(!d.join("plan-done.md").exists());
    };
    assert_eq!(pushed(folded), quiet);
    // a task filed, its section the unfilled stub
    let filed = |d: &Path| {
        edit(d, "tasks.md", "- [ ] T05", "- [ ] T06 the well\n- [ ] T05");
        let plan = std::fs::read_to_string(d.join("plan.md")).unwrap();
        std::fs::write(d.join("plan.md"), format!("{plan}\n{}", stubs("T06")[0])).unwrap();
    };
    assert_eq!(pushed(filed), quiet);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.push_scope.
#[test]
fn a_tick_or_a_changed_section_of_an_unreviewed_feature_still_asks_its_review() {
    let asked = |change: &dyn Fn(&Path)| {
        let (owed, told) = pushed(change);
        assert_eq!(owed, MISSING);
        let why = told[0].1.clone().unwrap_or_default();
        assert!(
            told.len() == 1 && why.contains("no plan-review.json"),
            "{told:?}"
        );
    };
    asked(&|d| edit(d, "tasks.md", "- [ ] T05", "- [x] T05"));
    asked(&|d| edit(d, "plan.md", "by the kitchen", "by the gate"));
    asked(&|d| edit(d, "plan.md", "The yard.", "Two yards."));
    // a section taken out and archived nowhere, and one changed as it moves
    asked(&|d| edit(d, "plan.md", DONE, ""));
    asked(&|d| {
        edit(d, "plan.md", DONE, "");
        let changed = DONE.replace("one drain", "two drains");
        std::fs::write(d.join("plan-done.md"), format!("# done\n\n{changed}")).unwrap();
    });
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.push_held.
#[test]
fn a_push_that_takes_the_review_s_record_away_is_asked_it() {
    let (root, dir) = world(repo());
    std::fs::write(dir.join(REVIEW), "{\"blocks\": {}}").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the record"]);
    // a feature that holds a record is none to tell of
    assert_eq!(unreviewed(&root, "HEAD^..HEAD", "HEAD"), []);
    std::fs::remove_file(dir.join(REVIEW)).unwrap();
    git(&root, &["commit", "-qam", "the record gone"]);
    let owed = push_owed(&root, "HEAD^..HEAD", "HEAD");
    let rules: Vec<&str> = owed.into_iter().map(|(_, rule, _)| rule).collect();
    assert_eq!(rules, MISSING);
}

// Past review-tier `builder` the gate asks no builder's review, so the hand-in is told of none.
// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
#[test]
fn past_the_builder_s_review_tier_no_feature_is_told_of() {
    let (root, dir) = world(repo_at("develop-to-main"));
    edit(&dir, "tasks.md", "- [ ] T05", "- [x] T05");
    git(&root, &["commit", "-qam", "work"]);
    assert_eq!(unreviewed(&root, "HEAD^..HEAD", "HEAD"), []);
}
