// `l7r-gate task-start`: the mark, the feature named, the start logged, a held feature refused, a phase task's old code held and any other
// task's hold cleared.

use l7r_gate_core::ci::fixtures::task_files;
use l7r_gate_core::ci::fixtures::{plan_files, put};

use super::{cli, cli_with, task_block};
use crate::tests::{env_of, held_repo, root_of};

fn words(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn a_task_started_is_marked_named_and_logged() {
    let dir = held_repo("start");
    let root = root_of(&dir);
    let env = env_of(&[("L7R_GATE_TREE", &root.to_string_lossy())]);
    assert_eq!(
        cli(&words(&["9001"]), &root).stderr,
        "usage: task_start.py <feature> <task>\n"
    );
    assert_eq!(
        cli_with(&words(&["99999", "T01"]), &root, &env).stderr,
        "task-start: no single feature 99999\n"
    );
    let said = cli_with(&words(&["9001", "T01"]), &root, &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(said.stdout, "task-start: 9001-x T01 is the active task - its checks need its decisions ruled first (make decide)\n");
    // the task's own mark, naming its tree
    let mark = std::fs::read_to_string(
        l7r_records::features::marks::own_file(&root.join(".git"), "9001-x", "T01", &root).unwrap(),
    )
    .unwrap();
    let tree = root.to_string_lossy();
    let head = format!(
        "{{\"feature\": \"9001-x\", \"task\": \"T01\", \"tree\": \"{tree}\", \"utc\": \"20"
    );
    assert!(mark.starts_with(&head), "{mark}");
    assert_eq!(
        std::fs::read_to_string(root.join(".tooling/feature.json")).unwrap(),
        "{\n  \"feature_directory\": \"specs/open/features/9001-x\"\n}\n"
    );
    // no `.specify` directory is made: the pointer's one home is `.tooling`
    assert!(!root.join(".specify").exists());
    let starts = std::fs::read_to_string(root.join(".git/task-starts.jsonl")).unwrap();
    assert!(starts.starts_with("{\"feature\": \"9001-x\", \"task\": \"T01\", \"utc\": \"20"));
    let tail = format!("\"tree\": \"{tree}\"}}");
    let last = starts.trim_end();
    assert_eq!(
        last.get(last.len().saturating_sub(tail.len())..),
        Some(tail.as_str())
    );
    // by path, from below the root, the tree read where the wrapper did not say
    let by_path = format!("{}/", root.join("specs/open/features/9001-x").display());
    let again = cli(&words(&[&by_path, "T02"]), &root);
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert_eq!(
        std::fs::read_to_string(root.join(".git/task-starts.jsonl"))
            .unwrap()
            .lines()
            .count(),
        2
    );
}

#[test]
fn a_held_feature_s_task_is_refused_and_a_raise_keeps_what_was_printed() {
    let dir = held_repo("start-held");
    let root = root_of(&dir);
    let env = env_of(&[("L7R_GATE_TREE", &root.to_string_lossy())]);
    let on = ["F9003".to_owned()];
    let whole = ["9001".to_owned()];
    l7r_lane::pool_hold::set_as(&root.join(".git"), &whole, ("it waits", "u"), (None, &on))
        .unwrap();
    put(
        &root,
        "specs/open/features/9003-y/spec.md",
        "**Status**: In progress\n",
    );
    task_files(&root.join("specs/open/features/9003-y"), "- [ ] T01 a\n");
    let held = cli_with(&words(&["9001", "T01"]), &root, &env);
    assert_eq!(held.code, 2);
    assert!(held
        .stderr
        .contains("is ON HOLD until feature 9003 is done"));
    assert!(!root.join(".git/task-marks").exists());
    // an unreadable plan raises before anything is written
    std::fs::write(root.join("specs/open/features/9001-x/plan.md"), [0xff]).unwrap();
    assert_eq!(cli_with(&words(&["9001", "T01"]), &root, &env).code, 1);
    // `.tooling` a file: the mark written, then the raise
    std::fs::remove_file(root.join("specs/open/features/9001-x/plan.md")).unwrap();
    assert_eq!(
        l7r_lane::pool_hold::clear(&root.join(".git"), &whole),
        whole
    );
    std::fs::remove_dir_all(root.join(".tooling")).ok();
    put(&root, ".tooling", "x");
    let raised = cli_with(&words(&["9001", "T01"]), &root, &env);
    assert_eq!(raised.code, 1);
    assert!(root.join(".git/task-marks").exists());
    // the start log not writable: the mark and the name written, then the raise
    std::fs::remove_file(root.join(".tooling")).unwrap();
    std::fs::rename(root.join(".git/task-starts.jsonl"), root.join(".git/kept")).ok();
    std::fs::create_dir_all(root.join(".git/task-starts.jsonl")).unwrap();
    assert_eq!(cli_with(&words(&["9001", "T01"]), &root, &env).code, 1);
    std::fs::remove_dir(root.join(".git/task-starts.jsonl")).unwrap();
}

#[test]
fn a_phase_task_holds_its_old_code_and_another_task_clears_it() {
    let dir = held_repo("start-phase");
    let root = root_of(&dir);
    let env = env_of(&[("L7R_GATE_TREE", &root.to_string_lossy())]);
    put(
        &root,
        "map-data/frame.py",
        "def stage_water_frame(x):\n    return x\n",
    );
    task_files(&root.join("specs/open/features/9001-x"), "- [ ] T01 the frame\n      phase: water_frame\n      old-code: scripts/*.py\n- [ ] T02 other\n");
    let said = cli_with(&words(&["9001", "T01"]), &root, &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains("phase-sources: T01 rebuilds `water_frame` from its derivation - "),
        "{}",
        said.stdout
    );
    let state = std::fs::read_to_string(root.join(".git/phase-sources.json")).unwrap();
    assert!(state.contains("\"scripts/a.py\""), "{state}");
    let other = cli_with(&words(&["9001", "T02"]), &root, &env);
    assert_eq!(other.code, 0);
    assert!(!root.join(".git/phase-sources.json").exists());
    // the sources' raise after the mark: what was printed is kept
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T01 x\n      phase: water_frame\n      old-code: /abs\n",
    );
    let raised = cli_with(&words(&["9001", "T01"]), &root, &env);
    assert_eq!(raised.code, 1);
    assert!(raised.stdout.contains("is the active task"));
    // no tasks: no block, no hold
    std::fs::remove_file(root.join("specs/open/features/9001-x/tasks.md")).unwrap();
    std::fs::remove_dir_all(root.join("specs/open/features/9001-x/tasks")).unwrap();
    assert_eq!(cli_with(&words(&["9001", "T01"]), &root, &env).code, 0);
    std::fs::write(root.join("specs/open/features/9001-x/tasks.md"), [0xff]).unwrap();
    assert_eq!(cli_with(&words(&["9001", "T01"]), &root, &env).code, 1);
}

// Catches a standalone task, whose home has no tasks.md, started with its block unread: its old code held by nothing.
#[test]
fn a_standalone_phase_task_holds_its_old_code() {
    let dir = held_repo("start-phase-standalone");
    let root = root_of(&dir);
    let env = env_of(&[("L7R_GATE_TREE", &root.to_string_lossy())]);
    put(
        &root,
        "map-data/frame.py",
        "def stage_water_frame(x):\n    return x\n",
    );
    put(
        &root,
        "specs/open/standalone-tasks/S7.md",
        "---\nid: S7\ntitle: the frame\n---\n\nphase: water_frame\nold-code: scripts/*.py\n",
    );
    let said = cli_with(&words(&["standalone", "S7"]), &root, &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let held = "phase-sources: S7 rebuilds `water_frame`";
    assert!(said.stdout.contains(held), "{}", said.stdout);
    let state = std::fs::read_to_string(root.join(".git/phase-sources.json")).unwrap();
    assert!(state.contains("\"scripts/a.py\""), "{state}");
}

#[test]
fn a_task_s_block_runs_to_the_next_box() {
    let tasks = "- [ ] T01 a\n  phase: x\n- [x] T02 b\n  more\n";
    assert_eq!(task_block(tasks, "T01"), "- [ ] T01 a\n  phase: x\n");
    assert_eq!(task_block(tasks, "T02"), "- [x] T02 b\n  more\n");
    assert_eq!(task_block(tasks, "T03"), "");
}

// The census entries holding `needle`, the guard log these tests write to (`crate::tests::quiet_census`).
fn census_with(needle: &str) -> usize {
    std::fs::read_dir(crate::tests::quiet_census())
        .map(|d| {
            d.filter_map(Result::ok)
                .filter(|e| std::fs::read_to_string(e.path()).is_ok_and(|t| t.contains(needle)))
                .count()
        })
        .unwrap_or(0)
}

#[test]
fn a_task_that_is_not_performance_work_waits_for_an_open_one() {
    let dir = held_repo("start-perf");
    let root = root_of(&dir);
    let tree = root.to_string_lossy().into_owned();
    let env = env_of(&[("L7R_GATE_TREE", &tree)]);
    // a `[perf]` quoted in the prose of T01 marks nothing, T02's tag after its id does
    task_files(&root.join("specs/open/features/9001-x"), "- [ ] T01 the first, a [perf] tag quoted\n- [ ] T02 [perf] the faster gate\n- [x] T09 done\n");
    let refused = cli_with(&words(&["9001", "T01"]), &root, &env);
    assert_eq!(refused.code, 2, "{}", refused.stdout);
    assert!(
        refused.stderr.contains(
            "9001-x T01 ranks below the scheduling policy's pick, 9001 T02 (T02 [perf] [touches: none] the faster gate)"
        ),
        "{}",
        refused.stderr
    );
    assert!(
        refused
            .stderr
            .contains("Start it first: make task-start F=9001 T=T02"),
        "{}",
        refused.stderr
    );
    assert!(
        refused
            .stderr
            .contains("SCHED_OK=\"9001 T01 past 9001 T02: <why that pick cannot run now: 2+ words, 8+ characters>\" make task-start F=9001 T=T01. To put 9001 T01 first of all: make prioritize T=T01 F=9001"),
        "{}",
        refused.stderr
    );
    assert!(!root.join(".git/task-marks").exists());
    // the performance task itself starts
    assert_eq!(cli_with(&words(&["9001", "T02"]), &root, &env).code, 0);
    // the escape: this start and that pick named with a reason, recorded; a reason alone refused, recorded too
    let short = env_of(&[("L7R_GATE_TREE", &tree), ("PERF_LATER_OK", "later")]);
    let said = cli_with(&words(&["9001", "T01"]), &root, &short);
    assert_eq!(said.code, 2);
    assert!(
        said.stderr
            .contains("ranks below the scheduling policy's pick"),
        "{}",
        said.stderr
    );
    // unique to this run: the census directory outlives it
    let why = format!(
        "9001 T01 past 9001 T02: T02 waits on T18 (a start-perf test, {:?})",
        std::time::SystemTime::now()
    );
    let escaped = env_of(&[("L7R_GATE_TREE", &tree), ("PERF_LATER_OK", &why)]);
    let said = cli_with(&words(&["9001", "T01"]), &root, &escaped);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(census_with(&why), 1);
    assert!(census_with("later") >= 1);
}

#[test]
fn perf_1_s_checklist_and_another_active_feature_count_too() {
    let dir = held_repo("start-perf-other");
    let root = root_of(&dir);
    let env = env_of(&[("L7R_GATE_TREE", &root.to_string_lossy())]);
    // the mark that PERF=1 leaves: the checklist heading in the task's plan section
    plan_files(
        &root.join("specs/open/features/9001-x"),
        &format!(
            "{}### T03 Performance checklist (prompts)\n",
            crate::tests::plan(&["T01", "T02", "T03"])
        ),
    );
    let said = cli_with(&words(&["9001", "T01"]), &root, &env);
    assert_eq!(said.code, 2);
    assert!(
        said.stderr.contains("make task-start F=9001 T=T03"),
        "{}",
        said.stderr
    );
    plan_files(
        &root.join("specs/open/features/9001-x"),
        &crate::tests::plan(&["T01", "T02", "T03"]),
    );
    // a feature started in this clone, not set down since, holding one: named, of its own feature
    put(
        &root,
        "specs/open/features/9002-y/spec.md",
        "**Status**: In progress\n",
    );
    task_files(
        &root.join("specs/open/features/9002-y"),
        "- [ ] T05 [perf] split the suite\n",
    );
    put(
        &root,
        ".git/task-starts.jsonl",
        "{\"feature\": \"9002-y\", \"task\": \"T04\", \"utc\": \"2026-11-20T10:00:00Z\"}\n",
    );
    let said = cli_with(&words(&["9001", "T01"]), &root, &env);
    assert_eq!(said.code, 2);
    assert!(said.stderr.contains("pick, 9002 T05"), "{}", said.stderr);
    assert!(
        said.stderr.contains("make task-start F=9002 T=T05"),
        "{}",
        said.stderr
    );
    // set down since its start: not active, the start passes
    put(
        &root,
        ".git/set-downs.jsonl",
        "{\"feature\": \"9002-y\", \"why\": \"a b\", \"utc\": \"2026-11-20T11:00:00Z\"}\n",
    );
    assert_eq!(cli_with(&words(&["9001", "T01"]), &root, &env).code, 0);
    // a log that cannot be read refuses the start, naming it; SCHED_OK still passes it
    std::fs::write(root.join(".git/set-downs.jsonl"), [0xff]).unwrap();
    let unread = cli_with(&words(&["9001", "T01"]), &root, &env);
    assert_eq!(unread.code, 2);
    let err = unread.stderr.as_str();
    let named = err.contains("the scheduling policy's pick cannot be read (")
        && err.contains("set-downs.jsonl");
    assert!(named, "{err}");
    let tree = root.to_string_lossy().into_owned();
    let sched = env_of(&[
        ("L7R_GATE_TREE", &tree),
        (
            "SCHED_OK",
            "9001 T01 past 9001 T02: the log is mended after, a start-perf-other test",
        ),
    ]);
    assert_eq!(cli_with(&words(&["9001", "T01"]), &root, &sched).code, 0);
}

#[test]
fn a_parked_stage_s_task_is_refused_until_the_gm_s_words_resume_it() {
    let dir = held_repo("start-parked");
    let root = root_of(&dir);
    let tree = root.to_string_lossy().into_owned();
    let env = env_of(&[("L7R_GATE_TREE", &tree)]);
    put(&root, "rust/parked/src/homesteads.rs", "");
    task_files(&root.join("specs/open/features/9001-x"), "- [ ] T30 phase: homesteads - every household seated\n- [ ] T31 [perf] the faster gate\n- [ ] T29 phase: seat - the seat\n");
    // the stop comes first: no PERF_LATER_OK is asked of a parked stage's task
    let refused = cli_with(&words(&["9001", "T30"]), &root, &env);
    let err = refused.stderr.as_str();
    assert_eq!(refused.code, 2, "{}", refused.stdout);
    let ok1 = err.contains("make task-start of 9001-x T30 (homesteads)");
    assert!(ok1, "{err}");
    let ok2 = err.contains("2026-11-21, stop before the parked hamlet stages (T244)");
    assert!(ok2, "{err}");
    let ok3 = err.contains("GM_RESUMED=\"<the GM's words resuming it>\"");
    assert!(ok3, "{err}");
    assert!(!root.join(".git/task-marks").exists());
    // a stage that is not parked is no part of it
    let seat = cli_with(&words(&["9001", "T29"]), &root, &env);
    assert!(!seat.stderr.contains("parked"), "{}", seat.stderr);
    // one word resumes nothing
    let short = env_of(&[("L7R_GATE_TREE", &tree), ("GM_RESUMED", "yes")]);
    let said = cli_with(&words(&["9001", "T30"]), &root, &short);
    assert_eq!(said.code, 2);
    let err = said.stderr.as_str();
    assert!(err.contains("GM_RESUMED needs the GM's words"), "{err}");
    let gm = format!(
        "go ahead with homesteads now (a start-parked test, {:?})",
        std::time::SystemTime::now()
    );
    let resumed = env_of(&[
        ("L7R_GATE_TREE", &tree),
        ("GM_RESUMED", &gm),
        (
            "PERF_LATER_OK",
            "9001 T30 past 9001 T31: the GM resumed the stage",
        ),
    ]);
    let said = cli_with(&words(&["9001", "T30"]), &root, &resumed);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let row = std::fs::read_to_string(root.join(".git/parked-resumed.jsonl")).unwrap();
    assert!(row.contains("\"stage\": \"homesteads\""), "{row}");
    assert_eq!(census_with(&gm), 1);
    // resumed, its next task starts with no words
    let again = cli_with(
        &words(&["9001", "T30"]),
        &root,
        &env_of(&[
            ("L7R_GATE_TREE", &tree),
            (
                "PERF_LATER_OK",
                "9001 T30 past 9001 T31: the GM resumed the stage",
            ),
        ]),
    );
    assert_eq!(again.code, 0, "{}", again.stderr);
}

#[test]
fn a_resume_the_record_cannot_keep_is_raised_naming_the_record() {
    let dir = held_repo("start-parked-unkept");
    let root = root_of(&dir);
    let tree = root.to_string_lossy().into_owned();
    put(&root, "rust/parked/src/homesteads.rs", "");
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T30 phase: homesteads - every household seated\n",
    );
    // the record's path is a directory, so its append fails
    std::fs::create_dir_all(root.join(".git/parked-resumed.jsonl")).unwrap();
    let gm = format!(
        "go ahead with homesteads now (an unkept-record test, {:?})",
        std::time::SystemTime::now()
    );
    let env = env_of(&[
        ("L7R_GATE_TREE", &tree),
        ("GM_RESUMED", &gm),
        (
            "PERF_LATER_OK",
            "9001 T30 past 9001 T31: the GM resumed the stage",
        ),
    ]);
    let said = cli_with(&words(&["9001", "T30"]), &root, &env);
    assert_ne!(said.code, 0, "{}", said.stdout);
    let err = said.stderr.as_str();
    assert!(err.contains("parked-resumed.jsonl"), "{err}");
}

// `make task-start` asks the scheduling policy's one reader (`l7r_queue::builder_queue::policy::ranked`): a start whose work ranks below
// the policy's class pick is refused naming it, a process bugfix (`[bugfix]`) as much as performance work, and `SCHED_OK` naming
// both passes it, recorded.
#[test]
fn a_start_below_the_scheduling_policy_s_class_pick_is_refused_naming_it() {
    let dir = held_repo("start-sched");
    let root = root_of(&dir);
    let tree = root.to_string_lossy().into_owned();
    let env = env_of(&[("L7R_GATE_TREE", &tree)]);
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T01 the plain one\n- [ ] T02 [bugfix] the wrong count\n",
    );
    let refused = cli_with(&words(&["9001", "T01"]), &root, &env);
    assert_eq!(refused.code, 2, "{}", refused.stdout);
    let err = refused.stderr.as_str();
    let named = err.contains("9001 T02 (T02 [bugfix] [touches: none] the wrong count)");
    assert!(named, "{err}");
    assert!(err.contains("class bugfix first"), "{err}");
    assert!(err.contains("make task-start F=9001 T=T02"), "{err}");
    let asked = err.contains("SCHED_OK=\"9001 T01 past 9001 T02: <");
    assert!(asked, "{err}");
    assert!(!root.join(".git/task-marks").exists());
    // the pick itself starts, and SCHED_OK with a ground passes the departure, recorded
    assert_eq!(cli_with(&words(&["9001", "T02"]), &root, &env).code, 0);
    let why = format!(
        "9001 T01 past 9001 T02: T02 waits on the GM (a start-sched test, {:?})",
        std::time::SystemTime::now()
    );
    let escaped = env_of(&[("L7R_GATE_TREE", &tree), ("SCHED_OK", &why)]);
    let said = cli_with(&words(&["9001", "T01"]), &root, &escaped);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(census_with(&why), 1);
}

// The brief ranked the work when it handed the tree out, so a start of what its own tree is held for asks no departure, even where the
// policy's pick is another task by then; a bundle and another feature's task (`<key>:<task>`) too. A task the hold does not name, or a
// start in a tree held for other work, is ranked as any other.
#[test]
fn a_start_of_the_task_its_own_tree_is_held_for_is_not_ranked_again() {
    use l7r_text::builder_pool::{write, Tree};
    let dir = held_repo("start-held");
    let root = root_of(&dir);
    let tree = root.to_string_lossy().into_owned();
    let env = env_of(&[("L7R_GATE_TREE", &tree)]);
    let boxes = "- [ ] T01 the plain one\n- [ ] T02 [bugfix] the wrong count\n- [ ] T03 another\n";
    task_files(&root.join("specs/open/features/9001-x"), boxes);
    let common = root.join(".git");
    let hold = |at: &str, feature: &str, tasks: &[&str]| {
        let held = Tree {
            tree: at.into(),
            feature: feature.to_owned(),
            tasks: words(tasks),
            since: "2026-12-19T01:00:00Z".to_owned(),
        };
        write(&common, &[held]).unwrap();
    };
    let start = |t: &str| cli_with(&words(&["9001", t]), &root, &env).code;
    // another tree's hold, another feature's of the same id, and a hold that leaves a member out
    hold("/w/b9", "9001", &["T01"]);
    assert_eq!(start("T01"), 2);
    hold(&tree, "9002", &["T01"]);
    assert_eq!(start("T01"), 2);
    hold(&tree, "9001", &["T01"]);
    assert_eq!(start("T01,T03"), 2);
    // its own
    assert_eq!(start("T01"), 0);
    hold(&tree, "9001", &["T01", "T03"]);
    assert_eq!(start("T01,T03"), 0);
    hold(&tree, "9002", &["T09", "9001:T03"]);
    assert_eq!(start("T03"), 0);
}

// Catches the commands beside `task-start` reading a `T=` otherwise than it does: its members are the bundle's.
#[test]
fn a_t_list_s_members_are_the_bundle_s() {
    assert_eq!(
        super::members("T03, T01"),
        super::bundle::members("T03, T01")
    );
    assert!(!super::members("T03, T01").is_empty());
}
