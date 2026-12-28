// A task's Approach answered before its tick, and again after a trigger.

#![expect(clippy::format_collect, reason = "fixture text")]

use l7r_gate_core::ci::fixtures::{plan_files, task_files};
use std::path::{Path, PathBuf};

use serde_json::json;

use super::super::tests::{git, repo};
use super::{
    apart, best, future_refusal, future_stamps, heading, in_flight, in_lines, owe, owe_all,
    owed_entries, parse_utc, part_items, re, refusal, refusal_of, ruled, ruled_for, split_items,
    unanswered, written_in, Whose,
};

const CHECKLIST: &str = "# Checklist\n\n## A. At task start\n\n1. **The goal.** x\n2. **The constraints.** y\n3. **Where from.** z\n\n## B. Repeated failure to achieve a goal\n\n1. **What refuses.** a\n2. **Again.** b\n\n## C. Habits\n\n1. **Edit once.** c\n";
const PLAN: &str = "# Plan\n\n## T01 - the first\n\n### T01 Approach (checklist part A)\n\n1. **The goal.** a lane.\n2. **The constraints.** the law.\n3. **Where from.** R.\n\n### T01 Decisions\n\n**D1 - the lane.** It is laid after the houses.\n\n## T02 - the second\n\n### T02 Approach (checklist part A)\n\n1. **The goal.** a well.\n3. **Where from.** O.\n\n### T02 Decisions\n\n**D2 - the well.** By the lane.\n";
const TASKS: &str =
    "- [ ] T01 the first\n      research: rendering\n- [ ] T02 the second\n- [ ] T03 the third\n";

// The develop branch layout's main checkout, its registry naming the coordinator's tree `.worktrees/coordinator` (made by the case that
// needs it), with feature 999-x: its plan, tasks and the approach checklist.
fn feature() -> (l7r_os::tempdir::TempDir, PathBuf) {
    let root = repo();
    let coordinator = l7r_text::builder_pool::Tree {
        tree: root.join(".worktrees/coordinator"),
        feature: String::new(),
        tasks: vec![l7r_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    l7r_text::builder_pool::write(&root.join(".git"), &[coordinator]).unwrap();
    let dir = root.join("specs/open/features/999-x");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::create_dir_all(root.join("docs/process")).unwrap();
    std::fs::write(root.join("docs/process/approach-checklist.md"), CHECKLIST).unwrap();
    plan_files(&dir, PLAN);
    task_files(&dir, TASKS);
    std::fs::create_dir_all(root.join(".tooling")).unwrap();
    std::fs::write(
        root.join(".tooling/feature.json"),
        json!({"feature_directory": "specs/open/features/999-x"}).to_string(),
    )
    .unwrap();
    (root, dir)
}

// A task answered for by its own blocks.
fn own(task: &str) -> Whose<'_> {
    Whose { task, host: None }
}

fn why(dir: &Path, root: &Path, task: &str) -> String {
    refusal(dir, root, task).unwrap_or_default()
}

#[test]
fn the_checklist_s_items_are_read_by_part() {
    assert_eq!(part_items(CHECKLIST, "A"), [1, 2, 3]);
    assert_eq!(part_items(CHECKLIST, "B"), [1, 2]);
    assert_eq!(part_items(CHECKLIST, "D"), Vec::<u32>::new());
    assert_eq!(
        parse_utc("### T01 part B (2026-10-17T21:40Z)"),
        parse_utc("2026-10-17T21:40:00Z")
    );
    assert_eq!(parse_utc("2026-01-01T00:00Z"), Some(1_767_225_600));
    assert_eq!(parse_utc("no stamp"), None);
}

// Asserts TASK_APPROACH_ANSWERED.answered_before_tick.
// Asserts TASK_APPROACH_ANSWERED.checklist_by_domain.
#[test]
fn a_task_is_ticked_only_with_every_part_a_item_answered() {
    let (root, dir) = feature();
    assert_eq!(refusal(&dir, &root, "T01"), None);
    assert!(why(&dir, &root, "T02").contains("item(s) 2 unanswered"));
    let missing = why(&dir, &root, "T03");
    assert!(missing.contains("no `### T03 Approach` block") && missing.contains("(1, 2, 3)"));
    plan_files(
        &dir,
        format!("{PLAN}\n**Approach checklist**: `specs/open/features/999-x/thin.md`\n"),
    );
    assert!(why(&dir, &root, "T03").contains("no `### T03 Approach` block"));
    std::fs::remove_file(root.join("docs/process/approach-checklist.md")).unwrap();
    assert_eq!(refusal(&dir, &root, "T03"), None);
}

// Asserts TASK_APPROACH_ANSWERED.trigger_answered.
#[test]
fn a_trigger_owes_a_block_stamped_after_it() {
    let (root, dir) = feature();
    let msg = owe(
        &root,
        "999-x",
        "T01",
        "hour:999-x@2",
        "B",
        Some("2026-10-17T21:40:00Z"),
    );
    assert!(
        msg.contains("part B - repeated failure to achieve a goal")
            && msg.contains("`### T01 part B (2026-10-17T21:40Z)`")
            && msg.contains(
                "tasks/F999.T01.md directly after T01's other sections (never at the plan's end"
            )
    );
    owe(
        &root,
        "999-x",
        "T01",
        "hour:999-x@2",
        "B",
        Some("2026-10-17T22:00:00Z"),
    );
    assert_eq!(owed_entries(&root).len(), 1);
    assert!(why(&dir, &root, "T01").contains("no block stamped after it"));
    assert!(why(&dir, &root, "T01")
        .contains("stamped at or after it, directly after T01's other sections"));
    plan_files(
        &dir,
        format!("{PLAN}\n### T01 part B (2026-10-17T21:00Z)\n\n1. x\n2. y\n"),
    );
    assert!(why(&dir, &root, "T01").contains("no block stamped after it"));
    plan_files(
        &dir,
        format!("{PLAN}\n### T01 part B (2026-10-17T21:45Z)\n\n1. the lane law\n"),
    );
    assert!(why(&dir, &root, "T01").contains("item(s) 2 unanswered"));
    plan_files(
        &dir,
        format!("{PLAN}\n### T01 part B (2026-10-17T21:45Z)\n\n1. the lane law\n2. R, checked\n"),
    );
    assert_eq!(refusal(&dir, &root, "T01"), None);
    assert!(!why(&dir, &root, "T02").contains("D9"));
    assert!(owe(
        &root,
        "999-x",
        "T02",
        "re-decided:x",
        "A",
        Some("2026-10-17T22:00:00Z")
    )
    .contains("Approach (re-answered 2026-10-17T22:00Z)"));
}

// A task built inside a host's section is answered for by the host's blocks that name it, wherever the host's section stands; the
// `Built here:` line inside a block is no answer. Part B is asked of the same section, part A put off or not.
// Asserts TASK_APPROACH_ANSWERED.where_section_owed.
// Asserts TASK_APPROACH_ANSWERED.trigger_answered.
#[test]
fn a_host_s_blocks_answer_for_a_task_built_inside_it_only_where_they_name_it() {
    let (root, dir) = feature();
    let asked =
        |part_a: bool| refusal_of(&dir, &root, "T03", Some("T01"), part_a).unwrap_or_default();
    let write = |name: &str, text: &str| match name {
        "plan.md" => plan_files(&dir, text),
        _ => std::fs::write(dir.join(name), text).unwrap(),
    };
    let line = PLAN.replacen(
        "3. **Where from.** R.\n",
        "3. **Where from.** R.\n\nBuilt here: T03 - its lane\n",
        1,
    );
    write("plan.md", &line);
    let said = asked(true);
    let want = "T03 is built inside T01's section, whose Approach block does not name T03";
    assert!(said.contains(want), "{said}");
    // sent to the host's own file: its section in plan.md is read by nobody
    let want = "in `### T01 Approach` of 999-x/tasks/F999.T01.md answer part A";
    assert!(said.contains(want), "{said}");
    assert_eq!(asked(false), "");
    let named = line.replacen("the law.", "the law; T03: the lane's.", 1);
    write("plan.md", &named);
    assert_eq!(asked(true), "");
    write("plan.md", &named.replacen("3. **Where from.** R.\n", "", 1));
    let said = asked(true);
    let want = "whose Approach block leaves part A item(s) 3 unanswered";
    assert!(said.contains(want), "{said}");
    // the host's section archived by its own tick
    write("plan.md", "# Plan\n");
    write("plan-done.md", &named);
    assert_eq!(asked(true), "");
    // a part B owed: by a block of the host's that names it
    let at = Some("2026-10-17T21:40:00Z");
    owe(&root, "999-x", "T03", "hour:999-x@2", "B", at);
    let said = asked(false);
    assert!(said.contains("no block stamped after it - add `### T01 part B (<UTC>)` stamped at or after it, naming T03 in its items, directly after T01's other sections"), "{said}");
    let part_b = "# Plan\n\n### T01 part B (2026-10-17T21:45Z)\n\n1. the lane law\n2. R, checked\n";
    write("plan.md", part_b);
    assert!(asked(true).contains("no block stamped after it"));
    write(
        "plan.md",
        &part_b.replacen("the lane law", "T03: the lane law", 1),
    );
    assert_eq!(asked(true), "");
}

// The place a refusal names for a section: an open task's own file, and plan.md for a finished task's and for one with no file. Sent to
// plan.md for an open task, a builder would write words that no reader shows and spec-lint then refuses.
// Asserts TASK_APPROACH_ANSWERED.answered_before_tick.
#[test]
fn a_section_is_asked_for_where_its_readers_read_it() {
    let (_root, dir) = feature();
    task_files(&dir, "- [ ] T01 open\n- [x] T02 finished\n");
    let places = ["T01", "T02", "T09"].map(|t| written_in(&dir, t));
    assert_eq!(places, ["tasks/F999.T01.md", "plan.md", "plan.md"]);
}

// Asserts TASK_APPROACH_ANSWERED.trigger_owes.
#[test]
fn an_hour_or_red_gate_ruling_owes_the_active_task_part_b() {
    let (root, dir) = feature();
    assert_eq!(
        ruled(&root, "ask:something", Some("2026-10-17T21:40:00Z")),
        None
    );
    assert!(ruled(&root, "hour:999-x@3", Some("2026-10-17T21:40:00Z")).is_some());
    assert!(ruled(&root, "red-gate@2", Some("2026-10-17T21:41:00Z")).is_some());
    let tasks: Vec<String> = owed_entries(&root)
        .iter()
        .map(|r| r["task"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(tasks, ["T01", "T01"]);
    plan_files(&dir, PLAN.replace("T01", "T09"));
    assert!(ruled(&root, "hour:999-x@4", None).is_some());
    std::fs::remove_file(root.join("docs/process/approach-checklist.md")).unwrap();
    assert_eq!(ruled(&root, "hour:999-x@5", None), None);
}

// Asserts TASK_APPROACH_ANSWERED.trigger_answered.
#[test]
fn the_heading_owe_asks_for_passes_at_a_trigger_with_seconds() {
    let (root, dir) = feature();
    let msg = owe(
        &root,
        "999-x",
        "T01",
        "hour:999-x@12",
        "B",
        Some("2026-10-18T10:25:14Z"),
    );
    let head = msg.split('`').nth(1).unwrap().to_owned();
    assert_eq!(head, "### T01 part B (2026-10-18T10:25Z)");
    plan_files(
        &dir,
        format!("{PLAN}\n{head}\n\n1. the lane law\n2. R, checked\n"),
    );
    assert_eq!(refusal(&dir, &root, "T01"), None);
    plan_files(
        &dir,
        format!("{PLAN}\n### T01 part B (2026-10-18T10:24Z)\n\n1. the lane law\n2. R, checked\n"),
    );
    assert!(why(&dir, &root, "T01").contains("no block stamped after it"));
}

// Every task's stamp is read.
fn every(_: &str) -> bool {
    true
}

// Catches a task's `make decide` refused for the stamp of a section that is another builder's.
// Asserts TASK_APPROACH_ANSWERED.stamp_not_ahead.
#[test]
fn a_stamp_ahead_is_asked_of_its_own_tasks_alone() {
    let plan = "### T08, T09 part B (2099-01-01T00:00Z)\n\n1. x\n";
    assert_eq!(future_refusal(plan, None, &|t| t == "T46"), None);
    assert!(future_refusal(plan, None, &|t| t == "T09").is_some());
    let (root, dir) = feature();
    plan_files(&dir, plan);
    assert!(!why(&dir, &root, "T01").contains("stamped after the clock"));
    assert!(why(&dir, &root, "T08").contains("stamped after the clock"));
}

// Asserts TASK_APPROACH_ANSWERED.stamp_not_ahead.
#[test]
fn a_part_b_stamped_after_the_clock_is_refused() {
    let plan = "### T08 part B (2026-10-18T16:40Z)\n\n1. x\n\n### T46 part B (2026-10-18T16:31Z)\n\n1. y\n";
    assert_eq!(
        future_stamps(plan, "2026-10-18T16:31:59Z", &every),
        ["### T08 part B (2026-10-18T16:40Z)"]
    );
    let told = future_refusal(plan, Some("2026-10-18T16:31:59Z"), &every).unwrap();
    assert!(told.contains("16:31Z") && told.contains("T08 part B (2026-10-18T16:40Z)"));
    assert_eq!(
        future_refusal(plan, Some("2026-10-18T16:40:00Z"), &every),
        None
    );
    assert_eq!(
        future_refusal(
            "### T08 Approach (checklist part A)\n",
            Some("2026-10-18T16:31:00Z"),
            &every
        ),
        None
    );
    assert_eq!(future_refusal("", None, &every), None);
    let (root, dir) = feature();
    plan_files(&dir, "### T01 part B (2099-01-01T00:00Z)\n");
    assert!(why(&dir, &root, "T01").contains("stamped after the clock"));
}

#[test]
fn part_a_holds_the_constant_the_arithmetic_and_the_before_any_fix_items() {
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../../docs/process/approach-checklist.md"),
    )
    .unwrap();
    let items = part_items(&text, "A");
    assert_eq!(items, (1..13).collect::<Vec<u32>>());
    // item 12, what a reader of the map would see differently before any fix (`docs/process/feature-work/part-2.md`)
    assert!(
        text.contains("**Before moving a constant.**")
            && text.contains("**Before fitting things into room.**")
            && text.contains("**Before any fix.**")
    );
    let old: String = (1..10).map(|n| format!("{n}. **x.** answered\n")).collect();
    assert_eq!(unanswered(&old, &items), [10, 11, 12]);
    assert_eq!(split_items(&text, "A"), ((1..12).collect(), vec![12]));
}

// Item 12, asked where written: a section without its line passes, and one that writes its line answers it - on the real checklist, so its
// marker is read where the gate reads it.
// Asserts TASK_APPROACH_ANSWERED.asked_where_written.
#[test]
fn item_12_is_owed_only_by_a_section_that_writes_it() {
    let (root, dir) = feature();
    let real = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../../docs/process/approach-checklist.md"),
    )
    .unwrap();
    std::fs::write(root.join("docs/process/approach-checklist.md"), &real).unwrap();
    let eleven: String = (1..12).map(|n| format!("{n}. **x.** answered\n")).collect();
    let section = |t: &str, twelve: &str| {
        format!("### {t} Approach (checklist part A)\n\n{eleven}{twelve}\n")
    };
    let plan = [
        section("T01", ""),
        section(
            "T02",
            "12. **Before any fix.** <what a reader of the map would see differently>\n",
        ),
        section("T03", "12.\n"),
        section("T04", "12. **Before any fix.** None: tooling.\n"),
        section("T05", "12. **Before any fix.**\n"),
    ]
    .concat();
    plan_files(&dir, plan);
    assert_eq!(refusal(&dir, &root, "T01"), None);
    for t in ["T02", "T03", "T05"] {
        assert!(why(&dir, &root, t).contains("item(s) 12 unanswered"), "{t}");
    }
    assert_eq!(refusal(&dir, &root, "T04"), None);
    assert!(why(&dir, &root, "T09").contains("(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11)"));
}

// Asserts TASK_APPROACH_ANSWERED.answered_before_tick.
#[test]
fn the_most_complete_block_counts() {
    let plan = "### T01 Approach\n\n1. a\n\n### T01 Approach\n\n1. a\n2. b\n";
    assert_eq!(
        best(plan, own("T01"), "A", (&[1, 2, 3], &[]), None),
        (true, vec![3])
    );
    assert_eq!(
        best(plan, own("T09"), "A", (&[1], &[]), None),
        (false, vec![1])
    );
}

// Asserts TASK_APPROACH_ANSWERED.every_task_in_flight.
#[test]
fn a_trigger_charges_every_task_in_flight_not_only_the_last_started() {
    let (root, dir) = feature();
    git(&root, &["add", "-A"]);
    git(
        &root,
        &[
            "commit",
            "-qm",
            "999-x: T00 ticked (make land)",
            "--date=2026-10-17T10:00:00Z",
        ],
    );
    let tick: i64 = git(&root, &["log", "-1", "--format=%ct"]).parse().unwrap();
    let stamp = |s: i64| {
        let (y, mo, d, h, mi, sec) = l7r_os::log::civil(u64::try_from(tick + s).unwrap());
        format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{sec:02}Z")
    };
    let rows: String = [("T03", -60), ("T01", 60), ("T02", 120)]
        .iter()
        .map(|(t, s)| {
            format!(
                "{}\n",
                json!({"feature": "999-x", "task": t, "utc": stamp(*s)})
            )
        })
        .collect();
    std::fs::write(
        root.join(".git/task-starts.jsonl"),
        format!("not json\n{rows}"),
    )
    .unwrap();
    std::fs::write(
        root.join(".git/active-task"),
        json!({"feature": "999-x", "task": "T02"}).to_string(),
    )
    .unwrap();
    assert_eq!(in_flight(&root, &dir, "T02"), ["T02", "T01"]);
    let msg = ruled(&root, "hour:999-x@3", Some("2026-10-17T21:40:00Z")).unwrap();
    assert!(msg.contains("T02 owes") && msg.contains("T01 owes"));
    assert_eq!(owed_entries(&root).len(), 2);
    // a start undone (`make task-unstart`) is no start: T01 is in flight no longer
    let undo =
        json!({"unstart": {"feature": "999-x", "task": "T01"}, "tree": "/t", "utc": stamp(90)});
    std::fs::write(
        root.join(".git/task-starts.jsonl"),
        format!("not json\n{rows}{undo}\n"),
    )
    .unwrap();
    assert_eq!(in_flight(&root, &dir, "T02"), ["T02"]);
}

// A feature's last tick is found after its directory moved to another folder of the spec root, by a commit that ticks nothing.
// Asserts TASK_APPROACH_ANSWERED.every_task_in_flight.
#[test]
fn a_tick_before_the_feature_moved_is_its_last_tick_still() {
    let (root, dir) = feature();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "999-x: T00 ticked (make land)"]);
    let ticked = super::last_tick(&root, &dir);
    assert!(ticked > 0);
    let moved = root.join("specs/closed/features/999-x");
    std::fs::create_dir_all(moved.parent().unwrap()).unwrap();
    std::fs::rename(&dir, &moved).unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "999-x closed"]);
    assert_eq!(super::last_tick(&root, &moved), ticked);
}

// Catches the standalone tasks' home, which has no tasks.md, read as one where nothing was ever ticked.
// Asserts TASK_APPROACH_ANSWERED.every_task_in_flight.
#[test]
fn the_last_tick_of_the_standalone_tasks_is_read_from_their_files() {
    let (root, _dir) = feature();
    let closed = root.join("specs/closed/standalone-tasks");
    std::fs::create_dir_all(&closed).unwrap();
    std::fs::write(closed.join("S1.md"), "---\nid: S1\ntitle: a\n---\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "S1 ticked"]);
    assert!(super::last_tick(&root, &root.join("specs/open/standalone-tasks")) > 0);
}

#[test]
fn a_part_named_otherwise_is_shown_as_it_is() {
    assert_eq!((super::heads("C"), super::part_title("C")), ("C", "C"));
    let (root, dir) = feature();
    owe(
        &root,
        "999-x",
        "T01",
        "x",
        "A",
        Some("2026-10-17T21:40:00Z"),
    );
    assert!(why(&dir, &root, "T01").contains("part A - at task start"));
}

#[test]
fn outside_a_repository_the_git_directory_is_the_conventional_one_and_nothing_is_in_flight_but_the_active(
) {
    let dir = crate::checks::scratch("no-repo");
    assert_eq!(super::git_dir(&dir), dir.join(".git"));
    assert_eq!(in_flight(&dir, &dir, "T01"), ["T01"]);
}

// Asserts TASK_APPROACH_ANSWERED.trigger_answered.
#[test]
fn a_row_for_another_task_is_not_this_task_s() {
    let (root, dir) = feature();
    owe(
        &root,
        "999-x",
        "T09",
        "hour:1",
        "B",
        Some("2026-10-17T21:40:00Z"),
    );
    owe(
        &root,
        "888-y",
        "T01",
        "hour:2",
        "B",
        Some("2026-10-17T21:40:00Z"),
    );
    assert_eq!(refusal(&dir, &root, "T01"), None);
}

// A part B standing apart from its task's other sections is refused at `make decide`, a bundle's its first task's, and only for the tasks
// decided.
// Asserts TASK_APPROACH_ANSWERED.beside_its_task.
#[test]
fn a_part_b_apart_from_its_tasks_sections_is_named() {
    let tasks = |t: &[&str]| t.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let tidy = "# P\n\n### T1 (a)\n\n### T1 part B (x)\n\n### T2, T3 (bundle)\n\n### T2, T3 part B (y)\n\n### T2 part B (z)\n";
    assert_eq!(apart(tidy, &tasks(&["T1", "T2"])), None);
    let late = format!("{tidy}\n### T4 (b)\n\n### T1 part B (late)\n\n### T2, T3 part B (late)\n");
    assert_eq!(apart(&late, &tasks(&["T4"])), None);
    let told = apart(&late, &tasks(&["T1", "T2"])).unwrap();
    let head = "`### T1 part B (late)`, `### T2, T3 part B (late)` stand(s) apart";
    assert!(told.starts_with(head));
    assert!(told.contains("move each to directly after them"));
    // a part B before any task's heading stands apart too
    assert!(apart("### T1 part B (x)\n", &tasks(&["T1"])).is_some());
}

// In the develop branch layout every tree is `<checkout>/.worktrees/<role>`, the coordinator's the registry's entry, and a block owed in a
// builder's tree is owed in the coordinator's and the main checkout's: all read the main checkout's common directory, and the task starts
// too - wherever the task lands, its block is owed there.
// Asserts TASK_APPROACH_ANSWERED.trigger_answered.
#[test]
fn in_the_new_layout_a_block_owed_in_a_builder_s_tree_is_owed_in_the_coordinator_s() {
    let (root, _dir) = feature();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "base"]);
    let tree = |role: &str| {
        let t = root.join(".worktrees").join(role);
        git(
            &root,
            &["worktree", "add", "-q", "--detach", &t.to_string_lossy()],
        );
        t
    };
    let (coordinator, builder) = (tree("coordinator"), tree("b1"));
    let common = root.join(".git").canonicalize().unwrap();
    assert_eq!(super::git_dir(&builder), common);
    assert_eq!(super::git_dir(&coordinator), common);
    owe(
        &builder,
        "999-x",
        "T01",
        "hour:999-x@3",
        "B",
        Some("2026-10-17T21:40:00Z"),
    );
    assert_eq!(owed_entries(&coordinator).len(), 1);
    assert_eq!(owed_entries(&builder).len(), 1);
    assert_eq!(owed_entries(&root).len(), 1);
    let start = json!({"feature": "999-x", "task": "T02", "utc": "2099-01-01T00:00:00Z"});
    std::fs::write(common.join("task-starts.jsonl"), format!("{start}\n")).unwrap();
    let dir = coordinator.join("specs/open/features/999-x");
    assert_eq!(in_flight(&coordinator, &dir, "T01"), ["T01", "T02"]);
}

// A red gate's ruling owes one part B section for the batch, never one a task: the run log records a red gate's failing steps (`failed:
// static`), never their files, so no task's share of it can be told. A task built inside another's section is left out, since a heading
// naming it would fill its stub, and the section still answers once its first task is archived.
// Asserts TASK_APPROACH_ANSWERED.one_section_a_gate.
#[test]
fn a_red_gate_ruling_owes_one_section_for_the_batch() {
    let (root, dir) = feature();
    let plan = PLAN
        .replace(
            "**D1 - the lane.**",
            "Built here: T03 - the third's lane.\n\n**D1 - the lane.**",
        )
        .replace("a well.\n3.", "a well.\n2. **The constraints.** none.\n3.");
    plan_files(&dir, &plan);
    git(&root, &["add", "-A"]);
    git(
        &root,
        &[
            "commit",
            "-qm",
            "999-x: T00 ticked (make land)",
            "--date=2026-10-17T10:00:00Z",
        ],
    );
    let rows: String = ["T02", "T03"]
        .iter()
        .map(|t| {
            format!(
                "{}\n",
                json!({"feature": "999-x", "task": t, "utc": "2099-01-01T00:00:00Z"})
            )
        })
        .collect();
    std::fs::write(root.join(".git/task-starts.jsonl"), rows).unwrap();
    std::fs::write(
        root.join(".git/active-task"),
        json!({"feature": "999-x", "task": "T01"}).to_string(),
    )
    .unwrap();
    assert_eq!(in_flight(&root, &dir, "T01"), ["T01", "T02", "T03"]);
    let msg = ruled(
        &root,
        "red-gate@2026-10-17T21:39:13Z",
        Some("2026-10-17T21:40:00Z"),
    )
    .unwrap();
    assert!(msg.contains("add ONE section `### T01, T02 part B (2026-10-17T21:40Z)`"));
    assert!(msg.contains("directly after T01's other sections") && !msg.contains("T03"));
    let owing: Vec<String> = owed_entries(&root)
        .iter()
        .map(|r| r["task"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(owing, ["T01", "T02"]);
    assert!(why(&dir, &root, "T02").contains("red-gate@2026-10-17T21:39:13Z"));
    let bundle = "### T01, T02 part B (2026-10-17T21:45Z)\n\n1. the static step\n2. the same\n\n";
    let placed = plan.replace(
        "## T02 - the second",
        &format!("{bundle}## T02 - the second"),
    );
    plan_files(&dir, &placed);
    assert_eq!(why(&dir, &root, "T01"), "");
    assert_eq!(why(&dir, &root, "T02"), "");
    assert_eq!(apart(&placed, &["T01".to_owned(), "T02".to_owned()]), None);
    // T01 archived with its sections at its tick: T02's owed row is answered from plan-done.md
    plan_files(&dir, &plan);
    std::fs::write(dir.join("plan-done.md"), format!("# Done\n\n{bundle}")).unwrap();
    assert_eq!(why(&dir, &root, "T02"), "");
    assert_eq!(owe_all(&root, "999-x", &[], "red-gate@x", "B", None), "");
    // an hour's ruling still charges each task its own section
    assert!(ruled(&root, "hour:999-x@3", Some("2026-10-17T21:41:00Z"))
        .unwrap()
        .contains("T02 owes"));
}

// A red gate's ruling filed in the landing's feature owes part B there, by the landing's tasks still open and not built inside another's,
// and charges no task of the feature the tree's pointer names.
// Asserts TASK_APPROACH_ANSWERED.one_section_a_gate.
#[test]
fn a_red_gate_ruling_for_a_landing_owes_its_open_tasks_alone() {
    let (root, dir) = feature();
    let landing = root.join("specs/open/features/461-x");
    std::fs::create_dir_all(&landing).unwrap();
    task_files(
        &landing,
        "- [x] T63 landed\n- [ ] T74 open\n- [ ] T75 inside\n- [ ] T81 other\n",
    );
    plan_files(
        &landing,
        "# p\n\n### T74 a\n\nBuilt here: T75 - its lane.\n",
    );
    let named: Vec<String> = ["T74", "T63", "T75"].map(str::to_owned).to_vec();
    let msg = ruled_for(
        &root,
        "red-gate@1",
        &landing,
        &named,
        Some("2026-11-28T03:51:00Z"),
    )
    .unwrap();
    assert!(msg.contains("T74 owes the checklist's") && !msg.contains("T63"));
    let owing: Vec<String> = owed_entries(&root)
        .iter()
        .map(|r| {
            format!(
                "{} {}",
                r["feature"].as_str().unwrap(),
                r["task"].as_str().unwrap()
            )
        })
        .collect();
    assert_eq!(owing, ["461-x T74"]);
    // all landed: nothing owed, no other task charged
    assert_eq!(
        ruled_for(&root, "red-gate@2", &landing, &["T63".to_owned()], None),
        Some(String::new())
    );
    // no tasks named, or not a red gate: the active feature's flight
    std::fs::write(
        root.join(".git/active-task"),
        json!({"feature": "999-x", "task": "T01"}).to_string(),
    )
    .unwrap();
    assert!(ruled_for(&root, "red-gate@3", &landing, &[], None)
        .unwrap()
        .contains("T01 owes"));
    assert!(ruled_for(&root, "hour:999-x@3", &landing, &named, None)
        .unwrap()
        .contains("T01 owes"));
    // no checklist: nothing owed
    std::fs::remove_file(root.join("docs/process/approach-checklist.md")).unwrap();
    assert_eq!(ruled_for(&root, "red-gate@4", &landing, &named, None), None);
    // the crate's door for the arbiter (`plan::approach_ruled_for`) asks the same
    assert_eq!(
        crate::plan::approach_ruled_for(&root, "red-gate@4", &landing, &named),
        None
    );
}

// `l7r-gate plan approach withdraw <feature> <task> <trigger>`, its reason `APPROACH_WHY` from the environment the command reads.
fn withdraw_cli(root: &Path, words: &[&str], why: &str) -> crate::Reply {
    let owned: Vec<String> = ["approach", "withdraw"]
        .iter()
        .chain(words)
        .map(|s| (*s).to_owned())
        .collect();
    let why = why.to_owned();
    super::super::answer(
        &owned,
        root,
        &root.join("bundles"),
        &mut "".as_bytes(),
        &move |k| (k == "APPROACH_WHY").then(|| why.clone()),
    )
}

// An owing a misfiled ruling charged is withdrawn by feature, task and trigger, its reason recorded; one whose ruling still stands for the
// task - its `tasks` name it, or an hour ruling of that feature - or that no ruling charged is refused.
// Asserts TASK_APPROACH_ANSWERED.misfiled_withdrawn.
#[test]
fn a_misfiled_ruling_s_owing_is_withdrawn_and_a_standing_one_is_refused() {
    let (root, dir) = feature();
    let rulings = [
        json!({"trigger": "red-gate@misfiled", "kind": "red-gate", "ruling": "continue"}),
        json!({"trigger": "red-gate@named", "kind": "red-gate", "ruling": "continue", "tasks": ["T02"]}),
    ];
    std::fs::write(
        dir.join("arbiter.jsonl"),
        rulings.iter().map(|r| format!("{r}\n")).collect::<String>(),
    )
    .unwrap();
    for (task, trigger) in [
        ("T01", "red-gate@misfiled"),
        ("T02", "red-gate@misfiled"),
        ("T02", "red-gate@named"),
        ("T01", "hour:999-x@3"),
        ("T01", "cohort@1: seed(s) 7 newly failing"),
    ] {
        owe(
            &root,
            "999-x",
            task,
            trigger,
            "B",
            Some("2026-11-28T03:51:25Z"),
        );
    }
    let rows = |root: &Path| owed_entries(root).len();
    assert_eq!(rows(&root), 5);
    let reason = "filed under the wrong feature";
    for (task, trigger, said) in [
        ("T02", "red-gate@named", "still stands for T02"),
        ("T01", "hour:999-x@3", "still stands for T01"),
        (
            "T01",
            "cohort@1: seed(s) 7 newly failing",
            "no round arbiter's ruling",
        ),
        ("T03", "red-gate@misfiled", "no owing"),
    ] {
        let got = withdraw_cli(&root, &["999", task, trigger], reason);
        assert_eq!(got.code, 1, "{trigger}: {}", got.stdout);
        assert!(got.stderr.contains(said), "{}", got.stderr);
    }
    let thin = withdraw_cli(&root, &["999", "T01", "red-gate@misfiled"], "oops");
    assert_eq!(thin.code, 2);
    assert!(thin.stderr.contains("APPROACH_WHY needs a REASON"));
    assert_eq!(withdraw_cli(&root, &["999", "T01"], reason).code, 2);
    assert_eq!(
        withdraw_cli(&root, &["000", "T01", "red-gate@misfiled"], reason).code,
        1
    );
    assert_eq!(rows(&root), 5);
    assert!(why(&dir, &root, "T01").contains("red-gate@misfiled"));
    let got = withdraw_cli(&root, &["999", "T01", "red-gate@misfiled"], reason);
    assert_eq!(got.code, 0, "{}", got.stderr);
    assert!(got
        .stdout
        .contains("withdrawn: 999-x T01 part B owed by red-gate@misfiled"));
    let left: Vec<String> = owed_entries(&root)
        .iter()
        .map(|r| {
            format!(
                "{} {}",
                r["task"].as_str().unwrap(),
                r["trigger"].as_str().unwrap()
            )
        })
        .collect();
    assert_eq!(
        left,
        [
            "T02 red-gate@misfiled",
            "T02 red-gate@named",
            "T01 hour:999-x@3",
            "T01 cohort@1: seed(s) 7 newly failing"
        ]
    );
    assert!(!why(&dir, &root, "T01").contains("red-gate@misfiled"));
}

// The real tooling checklist asks a tooling task the goal, where each constraint comes from, how it is known done and what is wrong, and
// nothing after a trigger; a map task is asked all of the map one, and a task of no domain is refused with both named. Catches a page read
// for the other, a kind misread, a default come back, and a part B charged to, or still held against, tooling work.
// Asserts TASK_APPROACH_ANSWERED.no_domain_refused.
// Asserts TASK_APPROACH_ANSWERED.checklist_by_domain.
#[test]
fn a_tooling_task_is_asked_four_items_and_no_part_b() {
    let (root, dir) = feature();
    let list = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../docs/process/approach-checklist.md");
    let real = std::fs::read_to_string(list).unwrap();
    std::fs::write(root.join("docs/process/approach-checklist.md"), &real).unwrap();
    let tooling = real_tooling();
    std::fs::write(root.join(super::TOOLING), &tooling).unwrap();
    let tasks = "- [ ] T01 [kind: local/tooling] a\n- [ ] T02 [kind: local/map] b\n- [ ] T03 c\n";
    task_files(&dir, tasks);
    let block = |t: &str, items: &[u32]| {
        let items: String = items
            .iter()
            .map(|n| format!("{n}. **x.** answered\n"))
            .collect();
        format!("### {t} Approach (checklist part A)\n\n{items}\n")
    };
    let write = |items: &[u32]| {
        let plan: String = ["T01", "T02", "T03"].map(|t| block(t, items)).concat();
        plan_files(&dir, plan);
    };
    write(&[1, 3, 9, 12]);
    assert_eq!(refusal(&dir, &root, "T01"), None);
    assert!(why(&dir, &root, "T02").contains("item(s) 2, 4, 5, 6, 7, 8, 10, 11 unanswered"));
    let none = why(&dir, &root, "T03");
    assert!(none.starts_with("T03 names no domain"), "{none}");
    let pages = [super::MAP, super::TOOLING];
    assert!(pages.iter().all(|p| none.contains(p)), "{none}");
    // a small change is asked no part A, so no domain either; and a tree with the map page alone has one checklist to give
    assert_eq!(refusal_of(&dir, &root, "T03", None, false), None);
    std::fs::remove_file(root.join(super::TOOLING)).unwrap();
    assert!(why(&dir, &root, "T03").contains("item(s) 2, 4"));
    std::fs::write(root.join(super::TOOLING), &tooling).unwrap();
    // an answer on the lines under its item is one; the form's words are none
    let under =
        "### T01 Approach\n\n1. **x.**\n   the goal\n3. **x.** a\n9. **x.** b\n12. **x.** c\n";
    plan_files(&dir, under);
    assert_eq!(refusal(&dir, &root, "T01"), None);
    plan_files(&dir, under.replace("   the goal", "   <the goal>"));
    assert!(why(&dir, &root, "T01").contains("item(s) 1 unanswered"));
    // what is wrong is owed whether or not the section writes its line, and left empty it is named once
    write(&[1, 3, 9]);
    assert!(why(&dir, &root, "T01").contains("item(s) 12 unanswered"));
    let empty = format!(
        "{}12.\n\nend\n",
        block("T01", &[1, 3, 9]).trim_end_matches('\n').to_owned() + "\n"
    );
    plan_files(&dir, empty);
    assert!(why(&dir, &root, "T01").contains("item(s) 12 unanswered"));
    // a closed task is read by its closed line
    std::fs::write(
        dir.join("tasks-done.md"),
        "- [x] T04 [kind: docs/tooling] d\n",
    )
    .unwrap();
    plan_files(&dir, block("T04", &[1, 3, 9, 12]));
    assert_eq!(refusal(&dir, &root, "T04"), None);
    // a trigger charges the map task alone, and says nothing where only tooling work is in flight
    write(&(1..13).collect::<Vec<u32>>());
    let both = ["T01", "T02"].map(str::to_owned);
    // a time in the 01 UTC hour reads as a task id, `T01:12Z`: the section's own heading names who owes, whatever the hour
    let hour = Some("2026-12-26T01:12:00Z");
    let said = owe_all(&root, "999-x", &both, "red-gate@x", "B", hour);
    let alone = said.contains("T02 owes") && said.contains("`### T02 part B (2026-12-26T01:12Z)`");
    assert!(alone, "{said}");
    assert_eq!(owed_entries(&root).len(), 1);
    let active = json!({"feature": "999-x", "task": "T01"}).to_string();
    std::fs::write(root.join(".git/active-task"), active).unwrap();
    assert_eq!(super::owe_in_flight(&root, "hour:999-x@1", "B", None), None);
    // a part B charged before the cut holds a tooling task no longer, an Approach to answer again does, by its four
    let row = |part: &str| {
        json!([{"feature": "999-x", "task": "T01", "trigger": "old", "part": part, "utc": "2026-10-17T21:40:00Z"}]).to_string()
    };
    let owed = root.join(".git/approach-owed.json");
    std::fs::write(&owed, row("B")).unwrap();
    assert_eq!(refusal(&dir, &root, "T01"), None);
    std::fs::write(&owed, row("A")).unwrap();
    assert!(why(&dir, &root, "T01").contains("no block stamped after it"));
    let again = block("T01", &[1, 3, 9, 12])
        .replace("(checklist part A)", "(re-answered 2026-10-17T21:41Z)");
    plan_files(&dir, block("T01", &[1, 3, 9, 12]) + &again);
    assert_eq!(refusal(&dir, &root, "T01"), None);
}

// Asserts TASK_APPROACH_ANSWERED.checklist_by_domain.
#[test]
fn a_tooling_task_owes_every_item_of_its_page_and_its_stub_writes_them() {
    assert_eq!(
        super::asked_items(CHECKLIST, "A", true),
        (vec![1, 2, 3], vec![1, 2, 3])
    );
    assert_eq!(
        super::asked_items(CHECKLIST, "A", false),
        (vec![1, 2, 3], vec![])
    );
    let stub = crate::plan::template::section_for("- [ ] T07 [kind: mechanism/tooling] a check");
    assert_eq!(super::numbers(&stub), part_items(&real_tooling(), "A"));
}

// The tooling checklist as this tree holds it.
fn real_tooling() -> String {
    let tree = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    std::fs::read_to_string(tree.join(super::TOOLING)).unwrap()
}

// Would catch a heading passed over by the search that is asked of single lines: the last, with no line end, among them; a place that is
// not its line's start; or a line that the cheap test turns away searched all the same.
// Asserts TASK_APPROACH_ANSWERED.stamp_not_ahead.
#[test]
fn a_stamp_ahead_is_found_on_any_heading_line_and_on_no_other() {
    let text = "## S1 a\nS2 b\n\n### S3 \u{e9}\n## none\n# S4";
    let head = re(r"(?m)^(?:#+ )?(S\d+)\b.*$");
    let found: Vec<(usize, String)> = in_lines(text, heading, &head)
        .map(|(at, c)| (at, c[1].to_owned()))
        .collect();
    let of = |id: &str, line: &str| (text.find(line).unwrap(), id.to_owned());
    let want = [of("S1", "## S1"), of("S3", "### S3"), of("S4", "# S4")];
    assert_eq!(found, want);
    let plan = "### T09 part B (2026-10-18T16:40Z)\n\nT09 part B (2026-10-18T16:41Z)\n### T09 Approach (2026-10-18T16:42Z)";
    let ahead = future_stamps(plan, "2026-10-18T16:31:59Z", &|t| t == "T09");
    assert_eq!(ahead.len(), 2, "{ahead:?}");
    assert!(ahead[1].ends_with("16:42Z)"));
}
