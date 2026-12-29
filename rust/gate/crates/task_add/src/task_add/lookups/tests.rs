// What a closing feature lets go: its open tasks that only look something up, where nothing else stands open.

use karo_gate_core::ci::fixtures::task_files;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::{let_go, Letting};
use crate::tests::{env_of, root_of};
use crate::tick::leaving::{Leaving, Lookups};
use karo_gate_core::ci::fixtures::put;

// A feature 9001 whose tasks are the files `(id, header)`, with the GM's box open.
fn feature(root: &Path, tasks: &[(&str, &str)]) -> PathBuf {
    let d = root.join("specs/open/features/9001-x");
    task_files(&d, "# Tasks\n");
    for (id, header) in tasks {
        let text =
            format!("---\nid: F9001.{id}\ntitle: {id}\n{header}---\n\n### {id} (why)\n\nIt.\n");
        put(&d, &format!("tasks/F9001.{id}.md"), &text);
    }
    put(
        &d,
        "tasks.md",
        "# Tasks\n\n- [ ] GM review (make gm-reviewed F=9001) [lands-open]\n",
    );
    d
}

const LOOKUP: &str = "type: Research\nresearch: physical\n";
const BUILD: &str = "type: Hook\nkind: local/tooling\nresearch: rendering\n";

// Asserts FEATURE_CLOSES_WITH_REPORT.lookup_let_go.
#[test]
fn a_feature_s_lookups_become_standalone_tasks_where_they_are_all_it_has_left() {
    let dir = crate::held::repo("lookups-go");
    let root = root_of(&dir);
    let env = env_of(&[]);
    let d = feature(&root, &[("T07", BUILD), ("T08", LOOKUP), ("T09", LOOKUP)]);
    let ask = |ticking: &[&str]| {
        let ticking: Vec<String> = ticking.iter().map(|t| (*t).to_owned()).collect();
        let_go(&root, "9001", &ticking, &env).unwrap()
    };
    // nothing is ticked, or a task that builds is left: the feature is not closing
    assert_eq!(ask(&[]), None);
    assert_eq!(ask(&["T08"]), None);
    assert!(d.join("tasks/F9001.T08.md").is_file());
    let said = ask(&["T07"]).unwrap();
    assert!(said.contains("9001 T08 -> S1"), "{said}");
    assert!(d.join("tasks/F9001.T07.md").is_file());
    assert!(!d.join("tasks/F9001.T08.md").exists());
    let home = root.join("specs/open/standalone-tasks");
    let first = std::fs::read_to_string(home.join("S1.md")).unwrap();
    assert!(first.contains("moved-from: F9001.T08"), "{first}");
    assert!(home.join("S2.md").is_file());
    // the task being ticked is all that is left, and a feature there is none of has nothing to let go
    assert_eq!(ask(&["T07"]), None);
    let none = let_go(&root, "77", &["T07".to_owned()], &env);
    assert_eq!(none, Ok(None));
}

// A fix of the research tools has the type Research, and is work; so is a task of two types, and one on the map's code.
// Asserts FEATURE_CLOSES_WITH_REPORT.lookup_let_go.
#[test]
fn a_task_that_builds_is_no_lookup_whatever_its_type() {
    let env = env_of(&[]);
    for (n, (header, goes)) in [
        (
            "type: Research\nkind: local/tooling\nresearch: physical\n",
            false,
        ),
        ("type: Research\nresearch: rendering\n", false),
        ("type: Research, Map\nresearch: physical\n", false),
        ("type: Research\nkind: docs/map\nresearch: sources\n", true),
    ]
    .into_iter()
    .enumerate()
    {
        let dir = crate::held::repo(&format!("lookups-kind-{n}"));
        let root = root_of(&dir);
        feature(&root, &[("T07", BUILD), ("T08", header)]);
        let went = let_go(&root, "9001", &["T07".to_owned()], &env).unwrap();
        assert_eq!(went.is_some(), goes, "{header}");
    }
}

// A box with no id is no task that can move, so nothing goes.
// Asserts FEATURE_CLOSES_WITH_REPORT.lookup_let_go.
#[test]
fn a_box_with_no_id_keeps_them_all() {
    let dir = crate::held::repo("lookups-no-id");
    let root = root_of(&dir);
    let d = feature(&root, &[("T07", BUILD), ("T08", LOOKUP)]);
    task_files(&d, "# Tasks\n\n- [ ] a step by hand\n");
    let went = let_go(&root, "9001", &["T07".to_owned()], &env_of(&[]));
    assert_eq!(went, Ok(None));
}

// A lookup that a builder's tree holds is not renamed under its builder: it keeps the feature open, and so do the others beside it.
// Asserts FEATURE_CLOSES_WITH_REPORT.lookup_let_go.
#[test]
fn a_lookup_a_builder_is_at_work_on_keeps_them_all_and_is_said() {
    let dir = crate::held::repo("lookups-taken");
    let root = root_of(&dir);
    let d = feature(&root, &[("T07", BUILD), ("T08", LOOKUP), ("T09", LOOKUP)]);
    let common = root.join(".git");
    let at_work = |tasks: &[&str]| {
        let tree = karo_text::builder_pool::Tree {
            tree: root.join("pool"),
            feature: "9001".to_owned(),
            tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
            since: String::new(),
        };
        karo_text::builder_pool::write(&common, &[tree]).unwrap();
    };
    let env = env_of(&[]);
    let ask = || let_go(&root, "9001", &["T07".to_owned()], &env).unwrap();
    at_work(&["T08"]);
    let said = ask().unwrap();
    assert_eq!(said, "9001-x stays open: all it has left only looks something up, and a builder has T8 - its tick or hand-in lets the rest go; if it is set down unticked: make task-move F=9001 TO=standalone\n");
    assert!(d.join("tasks/F9001.T09.md").is_file());
    // the task being ticked is its own builder's, and holds nothing back
    at_work(&["T07"]);
    assert!(ask().unwrap().contains("9001 T08 -> S1"));
}

// What `make tick` hands its tick: the lookups named before the tick, moved after it; none for the standalone tasks' home.
// Asserts FEATURE_CLOSES_WITH_REPORT.lookup_let_go.
#[test]
fn a_tick_is_told_which_go_and_moves_them_when_it_asks() {
    let dir = crate::held::repo("lookups-letting");
    let root = root_of(&dir);
    let env = env_of(&[]);
    let d = feature(&root, &[("T07", BUILD), ("T08", LOOKUP)]);
    let letting = Letting {
        tree: &root,
        env: &env,
    };
    let going = |task: &str| letting.leaving(&d, task).unwrap().going;
    assert_eq!(going("T07"), BTreeSet::from(["T8".to_owned()]));
    assert_eq!(going("T08"), BTreeSet::new());
    let home = root.join("specs/open/standalone-tasks");
    assert_eq!(letting.leaving(&home, "S1"), Ok(Leaving::default()));
    // asked with a task left that builds, the move moves nothing
    assert_eq!(letting.let_go(&d, "T08"), Ok(String::new()));
    let said = letting.let_go(&d, "T07").unwrap();
    assert!(said.contains("9001 T08 -> S1"), "{said}");
    assert!(home.join("S1.md").is_file());
}
