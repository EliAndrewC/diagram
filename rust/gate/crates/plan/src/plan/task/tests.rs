// The active task, a check's wait, the archive and the push.

use karo_gate_core::ci::fixtures::{plan_files, task_files, whole_plan};
use std::path::Path;

use serde_json::json;

use super::super::record::{record, record_task};
use super::super::sections::{digest, task_sections};
use super::super::tests::{current, feature_at, git, repo, within, PLAN, PLAN_TASKS, TASKS};
use super::{
    active_task, archive, decision_refusal, feature_home, home_of, owed, owed_for, push_owed,
    resolve, touched_features,
};
use crate::checks::scratch;

fn activate(root: &Path) {
    std::fs::create_dir_all(root.join(".tooling")).unwrap();
    std::fs::write(
        root.join(".tooling/feature.json"),
        "{\"feature_directory\": \"specs/open/features/375-x\"}",
    )
    .unwrap();
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
// Asserts CHECKS_DECIDE_THEN_FREEZE.decided_first.
#[test]
fn a_check_waits_for_its_task_s_decisions() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    task_files(&dir, "- [x] T04 done\n- [ ] T05 the bath\n- [ ] T07 docs\n");
    plan_files(&dir, PLAN_TASKS);
    assert_eq!(decision_refusal(&root), "");
    assert_eq!(active_task(&root), (None, String::new()));
    activate(&root);
    assert_eq!(active_task(&root), (Some(dir.clone()), "T05".to_owned()));
    // a pointer kept from before the feature's directory moved names it still
    std::fs::write(
        root.join(".tooling/feature.json"),
        "{\"feature_directory\": \"specs/375-x\"}",
    )
    .unwrap();
    assert_eq!(active_task(&root), (Some(dir.clone()), "T05".to_owned()));
    assert!(decision_refusal(&root)
        .contains("T05: its plan section carries no current CLEAR verdict - run `make decide F="));
    record(
        &dir,
        &current(&[within()], "CLEAR", &whole_plan(&dir)),
        "spec-fidelity",
        None,
    )
    .unwrap();
    assert_eq!(decision_refusal(&root), "");
    plan_files(&dir, PLAN_TASKS.replace("10 x 8 ft", "12 x 9 ft"));
    assert!(decision_refusal(&root).contains("T05: its plan section"));
    plan_files(&dir, PLAN_TASKS);
    std::fs::remove_file(karo_records::features::review_record::path(&dir)).unwrap();
    let sha = digest(task_sections(&whole_plan(&dir))["T05"].as_bytes());
    record_task(
        &dir,
        "T05",
        &json!({"section_sha256": sha, "decisions": []}),
        "spec-fidelity",
        None,
    )
    .unwrap();
    assert_eq!(decision_refusal(&root), "");
    std::fs::write(
        root.join(".git/active-task"),
        json!({"feature": "375-x", "task": "T07"}).to_string(),
    )
    .unwrap();
    assert_eq!(active_task(&root), (Some(dir.clone()), "T07".to_owned()));
    assert!(decision_refusal(&root).contains("no section for this task"));
    record(
        &dir,
        &current(&[within()], "CLEAR", &whole_plan(&dir)),
        "spec-fidelity",
        None,
    )
    .unwrap();
    assert_eq!(decision_refusal(&root), "");
    std::fs::write(root.join(".tooling/feature.json"), "not json").unwrap();
    assert_eq!(active_task(&root), (None, String::new()));
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_scope.
// Asserts CHECKS_DECIDE_THEN_FREEZE.decided_first.
#[test]
fn a_mark_naming_a_ticked_task_falls_back_to_the_first_open_task() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    task_files(&dir, "- [x] T04 done\n- [ ] T05 the bath\n- [ ] T07 docs\n");
    plan_files(&dir, PLAN_TASKS);
    activate(&root);
    for (mark, want) in [("T07", "T07"), ("T04", "T05"), ("T99", "T05")] {
        std::fs::write(
            root.join(".git/active-task"),
            json!({"feature": "375-x", "task": mark}).to_string(),
        )
        .unwrap();
        assert_eq!(active_task(&root).1, want);
    }
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
// Asserts CHECKS_DECIDE_THEN_FREEZE.decided_first.
#[test]
fn a_wording_only_task_waits_for_nothing() {
    let root = repo();
    let dir = feature_at(
        &root,
        Some("## T01 x\n\n### T01 Decisions\n\n**Wording only.** a comment.\n"),
        None,
        "375-x",
    );
    task_files(&dir, "- [ ] T01 x\n");
    activate(&root);
    assert_eq!(decision_refusal(&root), "");
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.push_held.
#[test]
fn the_push_judges_every_touched_feature_with_a_tick_at_head() {
    let root = repo();
    std::fs::write(root.join("README"), "x").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    let base = git(&root, &["rev-parse", "HEAD"]);
    let ticked = TASKS.replace("- [ ] T01", "- [x] T01");
    let no_review = feature_at(&root, Some(PLAN), None, "001-a");
    task_files(&no_review, &ticked);
    feature_at(&root, Some(PLAN), None, "002-b");
    let cleared = feature_at(
        &root,
        Some(PLAN),
        Some(&current(&[within()], "CLEAR", PLAN)),
        "003-c",
    );
    task_files(&cleared, &ticked);
    std::fs::create_dir_all(root.join("specs/open/features/006-z")).unwrap();
    std::fs::write(root.join("specs/open/features/006-z/note.md"), "x").unwrap();
    let no_plan = feature_at(&root, None, None, "004-d");
    task_files(&no_plan, TASKS.replace("- [ ] T02", "- [X] T02"));
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "work"]);
    let range = format!("{base}..HEAD");
    assert_eq!(
        touched_features(&root, &range),
        [
            "specs/open/features/001-a",
            "specs/open/features/002-b",
            "specs/open/features/003-c",
            "specs/open/features/004-d",
            "specs/open/features/006-z"
        ]
    );
    let found: Vec<(String, &str)> = push_owed(&root, &range, "HEAD")
        .into_iter()
        .map(|(f, r, _)| (f, r))
        .collect();
    assert_eq!(
        found,
        [
            (
                "specs/open/features/001-a".to_owned(),
                "plan-review-missing"
            ),
            ("specs/open/features/004-d".to_owned(), "plan-missing")
        ]
    );
    // the record is read as it stands, outside git, whatever the commit pushed
    karo_records::features::testkit::review(&no_review, current(&[], "CLEAR", PLAN).to_string());
    assert!(!push_owed(&root, &range, "HEAD")
        .iter()
        .any(|(f, ..)| f == "specs/open/features/001-a"));
    std::fs::create_dir_all(root.join("specs/open/features/005-e")).unwrap();
    assert_eq!(touched_features(&root, "HEAD"), Vec::<String>::new());
}

#[test]
fn a_feature_resolves_from_a_path_a_number_or_a_name() {
    let root = scratch("resolve");
    let dir = feature_at(&root, Some(PLAN), None, "243-x");
    assert_eq!(resolve("243", &root), Some(dir.clone()));
    assert_eq!(resolve("243-x", &root), Some(dir.clone()));
    assert_eq!(resolve(&dir.display().to_string(), &root), Some(dir));
    assert_eq!(resolve("999", &root), None);
    assert_eq!(resolve("a/b", &root), None);
    feature_at(&root, Some(PLAN), None, "243-y");
    assert_eq!(resolve("243", &root), None, "two of them");
}

fn ticked_feature(plan: &str, tasks: &str) -> karo_os::tempdir::Held<std::path::PathBuf> {
    let root = repo();
    let dir = feature_at(&root, Some(plan), None, "375-x");
    task_files(&dir, tasks);
    plan_files(&dir, &plan);
    record(
        &dir,
        &current(&[], "CLEAR", &whole_plan(&dir)),
        "spec-fidelity",
        None,
    )
    .unwrap();
    root.hold(dir)
}

#[test]
fn the_archive_moves_ticked_cleared_sections_byte_for_byte() {
    let dir = ticked_feature(PLAN_TASKS, "- [x] T05 the bath\n- [ ] T06 the wells\n");
    assert_eq!(archive(&dir, Some("2026-01-01")), ["T05"]);
    let plan = whole_plan(&dir);
    assert!(plan.contains(
        "<!-- plan-archive: T05 to T05 moved to plan-done.md, 2026-01-01 (feature 375 FR-044) -->"
    ));
    assert!(plan.contains("\n\n## T06"));
    let done = std::fs::read_to_string(dir.join("plan-done.md")).unwrap();
    assert!(
        done.starts_with("# 375-x - the plan's finished sections")
            && done.contains("<!-- plan-archive: archived 2026-01-01 -->\n## T05 the bath")
    );
    assert_eq!(archive(&dir, None), Vec::<String>::new());
}

// A marker written beside a run of markers (blank lines aside) takes the run into one line, so that moving a section out never grows a
// plan.md that stands at its size limit.
#[test]
fn a_marker_written_beside_a_run_of_markers_takes_them_into_one_line() {
    let mark = |a: &str, b: &str, day: &str| {
        format!(
            "<!-- plan-archive: {a} to {b} moved to plan-done.md, {day} (feature 375 FR-044) -->\n"
        )
    };
    let head = "# p\n\n### T01 (why)\n\n- open.\n\n";
    let plan = format!(
        "{head}{}\n{}\n### T05 (w)\n\n- x.\n",
        mark("T02", "T03", "2026-01-01"),
        mark("T04", "T04", "2026-01-02")
    );
    let dir = ticked_feature(&plan, "- [x] T05 w\n");
    assert_eq!(archive(&dir, Some("2026-01-03")), ["T05"]);
    let after = whole_plan(&dir);
    assert_eq!(after, format!("{head}{}", mark("T02", "T05", "2026-01-03")));
}

// Would catch a plan.md that cannot be written archived again at every pass, its section found there each time, until the stack is gone.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_scope.
#[test]
fn a_plan_that_cannot_be_written_keeps_its_sections() {
    let dir = ticked_feature("# p\n\n## T01 a\n\nx\n", "- [x] T01 a\n");
    let plan = dir.join("plan.md");
    let was = std::fs::metadata(&plan).unwrap().permissions();
    let mut held = was.clone();
    held.set_readonly(true);
    std::fs::set_permissions(&plan, held).unwrap();
    assert!(archive(&dir, None).is_empty());
    std::fs::set_permissions(&plan, was).unwrap();
    assert!(whole_plan(&dir).contains("## T01 a") && !dir.join("plan-done.md").exists());
}

#[test]
fn a_run_of_sections_leaves_one_line_and_a_second_archive_appends() {
    let plan = "# p\n\n## T01 a\n\nx\n\n## T02 b\n\ny\n\n## T03 c\n\nz\n";
    let dir = ticked_feature(plan, "- [x] T01 a\n- [x] T02 b\n- [ ] T03 c\n");
    assert_eq!(archive(&dir, Some("2026-01-01")), ["T01", "T02"]);
    assert!(whole_plan(&dir).contains("T01 to T02 moved"));
    task_files(&dir, "- [x] T01 a\n- [x] T02 b\n- [x] T03 c\n");
    assert_eq!(archive(&dir, Some("2026-01-02")), ["T03"]);
    let done = std::fs::read_to_string(dir.join("plan-done.md")).unwrap();
    assert_eq!(done.matches("the plan's finished sections").count(), 1);
    assert!(done.contains("archived 2026-01-02"));
}

#[test]
fn a_section_joined_from_two_places_is_moved_piece_by_piece() {
    let plan = "# p\n\n### T01 Approach\n\nfirst\n\n<!-- between -->\n\n## Other\n\nkept\n\n### T01 Decisions\n\nsecond\n";
    let dir = ticked_feature(plan, "- [x] T01 a\n");
    assert_eq!(archive(&dir, Some("2026-01-01")), ["T01"]);
    let text = whole_plan(&dir);
    assert!(text.contains("## Other") && !text.contains("first") && !text.contains("second"));
    assert_eq!(text.matches("plan-archive:").count(), 2);
}

// Catches the last section of plan.md left behind in part: with an open task's file read after it, the plan's text parts the two by a blank
// line that plan.md does not hold, so a search for the section as read there finds its last block nowhere (528 T93's Approach block).
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_scope.
#[test]
fn a_ticked_section_that_ends_the_plan_leaves_with_every_block() {
    let plan = "# p\n\n### T01 (why)\n\nfirst\n\n### T01 Approach (checklist part A)\n\nsecond\n\n### T02 (why)\n\nopen\n";
    let dir = ticked_feature(plan, "- [x] T01 a\n- [ ] T02 b\n");
    let own = std::fs::read_to_string(dir.join("plan.md")).unwrap();
    std::fs::write(dir.join("plan.md"), own.trim_end().to_owned() + "\n").unwrap();
    assert!(super::super::once::text(&dir.join("plan.md")).contains("second\n\n### T02"));
    assert_eq!(archive(&dir, Some("2026-01-01")), ["T01"]);
    let after = std::fs::read_to_string(dir.join("plan.md")).unwrap();
    assert!(!after.contains("### T01"), "{after}");
    let done = std::fs::read_to_string(dir.join("plan-done.md")).unwrap();
    assert!(done.contains("first\n\n### T01 Approach (checklist part A)\n\nsecond\n"));
}

#[test]
fn nothing_ticked_stays() {
    let open = ticked_feature(PLAN_TASKS, "- [ ] T05 x\n- [ ] T06 y\n");
    assert_eq!(archive(&open, None), Vec::<String>::new());
}

#[test]
fn a_ticked_section_moves_whatever_its_review() {
    // past review-tier builder a builder asks no plan review, so a ticked task's section carries no CLEAR verdict; the tick is the gate,
    // and the section moves with the task's line all the same
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    task_files(&dir, "- [x] T05 x\n- [ ] T06 y\n");
    plan_files(&dir, PLAN_TASKS);
    assert_eq!(archive(&dir, None), ["T05"]);
    let plan = whole_plan(&dir);
    assert!(plan.contains("## T06") && !plan.contains("## T05"));
}

#[test]
fn a_section_with_its_own_verdict_is_archivable() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    task_files(&dir, "- [x] T05 x\n");
    let sha = digest(task_sections(PLAN_TASKS)["T05"].as_bytes());
    record_task(
        &dir,
        "T05",
        &json!({"section_sha256": sha, "decisions": []}),
        "spec-fidelity",
        None,
    )
    .unwrap();
    assert_eq!(archive(&dir, None), ["T05"]);
}

#[test]
fn a_ticked_task_is_a_column_zero_line_in_either_case() {
    assert!(super::has_ticked("- [x] T01 a\n") && super::has_ticked("- [X] T02 b\n"));
    assert!(!super::has_ticked(
        "- [ ] T03 c\n  - [x] research pass - [x] source-reader confirmed\n"
    ));
}

const BLOCKS: &str = "# Plan\n\n**D1 - shared.** Every gate is checked once.\n\n## Batch 1\n\n### Wave 1 (T01)\n\n**D2 - the sty.** The sty stands by the house (FR-001).\n\n## Batch 2\n\n### Wave 2 (T02)\n\n**D3 - the well.** The well stands by the lane (FR-002).\n\n## Notes\n\nA note on the waves, 3 items.\n";

fn reviewed(tasks: &str, plan: &str) -> karo_os::tempdir::Held<std::path::PathBuf> {
    let root = repo();
    let dir = feature_at(&root, Some(plan), None, "999-x");
    task_files(&dir, tasks);
    plan_files(&dir, &plan);
    record(
        &dir,
        &current(&[within()], "CLEAR", &whole_plan(&dir)),
        "spec-fidelity",
        None,
    )
    .unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the plan, reviewed"]);
    root.hold(dir)
}

#[test]
fn the_archive_moves_only_finished_clear_sections_and_owes_nothing() {
    let dir = reviewed("- [x] T01 the sty\n- [ ] T02 the well\n", BLOCKS);
    let sec = task_sections(BLOCKS)["T01"].clone();
    assert_eq!(archive(&dir, Some("2026-10-13")), ["T01"]);
    let plan = whole_plan(&dir);
    assert!(
        !plan.contains(&sec)
            && plan.contains("<!-- plan-archive: T01 to T01 moved to plan-done.md, 2026-10-13")
    );
    assert!(std::fs::read_to_string(dir.join("plan-done.md"))
        .unwrap()
        .contains(&sec));
    assert_eq!(owed(&dir), None);
    task_files(&dir, "- [x] T01 the sty\n- [x] T02 the well\n");
    assert_eq!(archive(&dir, None), ["T02"]);
    assert!(!whole_plan(&dir).contains("Wave 2"));
    assert_eq!(owed(&dir), None);
}

#[test]
fn a_finished_section_a_typo_from_its_reviewed_text_is_archived() {
    let dir = reviewed("- [x] T01 the sty\n- [ ] T02 the well\n", BLOCKS);
    let sec = task_sections(BLOCKS)["T01"].clone();
    plan_files(
        &dir,
        BLOCKS.replace(&sec, &format!("{}\n\n\n", sec.trim_end_matches('\n'))),
    );
    git(
        dir.parent().unwrap().parent().unwrap(),
        &["commit", "-qam", "a blank line"],
    );
    assert_eq!(archive(&dir, Some("2026-10-21")), ["T01"]);
}

#[test]
fn a_task_whose_blocks_stand_in_two_places_is_archived_whole() {
    let split = format!(
        "{BLOCKS}\n### T01 Decisions\n\n**D4 - the sty's door.** It faces south (FR-001).\n"
    );
    let dir = reviewed("- [x] T01 the sty\n- [ ] T02 the well\n", &split);
    assert_eq!(archive(&dir, Some("2026-10-31")), ["T01", "T01"]);
    let plan = whole_plan(&dir);
    assert!(
        !plan.to_lowercase().contains("the sty stands")
            && !plan.contains("the sty's door")
            && plan.contains("Wave 2 (T02)")
    );
    assert_eq!(archive(&dir, None), Vec::<String>::new());
}

#[test]
fn a_range_heading_and_its_tasks_own_blocks_are_archived_once_each() {
    let ranged = "# Plan\n\n### T01-T02 - the yard\n\n**D1 - shared.** The yard is fenced (FR-001).\n\n### T02 Approach\n\n1. The well by the lane (FR-002).\n\n### T01 Approach\n\n1. The sty by the house (FR-001).\n\n## Notes\n\nA note.\n";
    let dir = reviewed("- [x] T01 the sty\n- [x] T02 the well\n", ranged);
    archive(&dir, Some("2026-11-08"));
    let done = std::fs::read_to_string(dir.join("plan-done.md")).unwrap();
    let plan = whole_plan(&dir);
    for heading in [
        "### T01-T02 - the yard",
        "### T02 Approach",
        "### T01 Approach",
    ] {
        assert_eq!(done.matches(heading).count(), 1, "{heading}");
        assert!(!plan.contains(heading));
    }
    assert!(!done.contains("moved to plan-done.md") && plan.contains("## Notes"));
    assert_eq!(archive(&dir, None), Vec::<String>::new());
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.push_scope.
#[test]
fn a_task_archived_in_tasks_done_is_ticked_for_the_archive_and_the_push() {
    // the ticked task moved to tasks-done.md, its section moves with it...
    let dir = ticked_feature(PLAN_TASKS, "- [ ] T06 the wells\n");
    std::fs::write(dir.join("tasks-done.md"), "# h\n\n- [x] T05 the bath\n").unwrap();
    assert_eq!(archive(&dir, Some("2026-01-01")), ["T05"]);
    // ...and a feature whose ticked tasks all moved still owes the push its plan review
    let root = repo();
    std::fs::write(root.join("README"), "x").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    let base = git(&root, &["rev-parse", "HEAD"]);
    let moved = feature_at(&root, Some(PLAN), None, "001-a");
    task_files(&moved, "# Tasks\n\n- [ ] T02 build it\n");
    std::fs::write(moved.join("tasks-done.md"), "- [x] T01 x\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "work"]);
    let found: Vec<&str> = push_owed(&root, &format!("{base}..HEAD"), "HEAD")
        .into_iter()
        .map(|(_, r, _)| r)
        .collect();
    assert_eq!(found, ["plan-review-missing"]);
}

#[test]
fn a_bundle_block_stays_while_any_task_it_lists_is_open() {
    // the shared `### T01, T02 part B` block is every listed task's: archived with the first one ticked, it would be missing for the one
    // still open, whose tick asks for it
    let plan = "# p\n\n### T01 Approach\n\nfirst\n\n### T02 Approach\n\nsecond\n\n### T01, T02 part B (2026-01-01T00:00Z)\n\n1. shared\n";
    let dir = ticked_feature(plan, "- [x] T01 a\n- [ ] T02 b\n");
    assert_eq!(archive(&dir, Some("2026-01-01")), ["T01"]);
    let text = whole_plan(&dir);
    let kept = text.contains("### T01, T02 part B") && text.contains("1. shared");
    assert!(!text.contains("first") && kept);
    task_files(&dir, "- [x] T01 a\n- [x] T02 b\n");
    assert_eq!(archive(&dir, Some("2026-01-02")), ["T02"]);
    let text = whole_plan(&dir);
    assert!(!text.contains("part B") && !text.contains("second"));
}

#[test]
fn a_heading_that_names_a_ticked_task_leaves_none_of_its_own_section_behind() {
    // T02's heading names T01, ticked and with no section of its own, so T01's "section" is T02's heading block alone; taken first, it must
    // not hide T02's whole section, which starts at the same byte, or the archive leaves `### T02 Approach` behind in plan.md, a finished
    // task's block that can still be owed a review
    let plan = "# p\n\n### T02 (filed from T01's finding)\n\nwhy\n\n### T02 Approach (checklist part A)\n\n1. The well by the lane (FR-002).\n\n## T03 open\n\nlater\n";
    let root = repo();
    let dir = feature_at(&root, Some(plan), None, "375-x");
    task_files(&dir, "- [x] T01 a\n- [x] T02 b\n- [ ] T03 c\n");
    plan_files(&dir, &plan);
    record(
        &dir,
        &current(&[], "CLEAR", &whole_plan(&dir)),
        "spec-fidelity",
        None,
    )
    .unwrap();
    let sha = digest(task_sections(plan)["T02"].as_bytes());
    record_task(
        &dir,
        "T02",
        &json!({"section_sha256": sha, "decisions": []}),
        "spec-fidelity",
        None,
    )
    .unwrap();
    // the block's own entry made stale, as a merge that keeps an older verdict on the unfilled stub's text makes it
    let path = karo_records::features::review_record::path(&dir);
    let mut review: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    review["blocks"]["### T02 Approach (checklist part A)"]["sha256"] =
        json!(digest(b"the stub's text"));
    std::fs::write(&path, review.to_string()).unwrap();
    archive(&dir, Some("2026-11-27"));
    let text = whole_plan(&dir);
    assert!(
        !text.contains("T02 Approach") && !text.contains("why\n") && text.contains("## T03 open")
    );
    assert_eq!(owed_for(&dir, &["T03"]), None);
}

mod push;
mod unreviewed;

// In the new layout a feature resolves, is named by its path from the root and is found touched, as in the old one.
// Asserts PLAN_REVIEWED_BEFORE_TICK.push_held: the features a push touches, in the new layout.
#[test]
fn a_feature_in_the_new_layout_is_found_and_named() {
    let root = repo();
    assert_eq!(feature_home(&root, "244-n"), "specs/open/features/244-n");
    git(&root, &["commit", "-q", "--allow-empty", "-m", "base"]);
    let base = git(&root, &["rev-parse", "HEAD"]);
    let dir = root.join("specs/open/features/244-n");
    std::fs::create_dir_all(&dir).unwrap();
    task_files(&dir, TASKS);
    std::fs::create_dir_all(root.join("specs/open/standalone-tasks")).unwrap();
    std::fs::write(root.join("specs/open/standalone-tasks/S1.md"), "x").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "moved"]);
    assert_eq!(resolve("244", &root), Some(dir.clone()));
    assert_eq!(resolve("244-n", &root), Some(dir.clone()));
    assert_eq!(feature_home(&root, "244-n"), "specs/open/features/244-n");
    assert_eq!(home_of(&dir), "specs/open/features/244-n");
    assert_eq!(
        touched_features(&root, &format!("{}..HEAD", base.trim())),
        ["specs/open/features/244-n"]
    );
}
