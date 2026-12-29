// A held feature's task: the hold read beside the pool, the engine task told from the sure non-engine one, and `HOLD_OK`.

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::ci::fixtures::task_files;
use karo_lane::pool_hold;

use super::{engine_modules, holder, is_engine_task, refusal, task_lines};
use crate::tests::{held_repo, root_of};

// The whole feature 9001 held in the pool of `tree` on the conditions `on`.
fn hold(tree: &std::path::Path, key: &str, on: &[&str]) {
    let on: Vec<String> = on.iter().map(|w| (*w).to_owned()).collect();
    let common = tree.join(".git");
    pool_hold::set_as(
        &common,
        &[key.to_owned()],
        ("the claims work waits", "u"),
        (None, &on),
    )
    .unwrap();
}

#[test]
fn the_engine_s_module_names_are_read_from_the_tree() {
    karo_project::testkit::shop();
    let dir = held_repo("modules");
    let tree = root_of(&dir);
    put(&tree, "ledgers/knots.py", "");
    put(&tree, "ledgers/__init__.py", "");
    put(&tree, "ledgers/ways/__init__.py", "");
    put(&tree, "pool/hamlet.gen.py", "");
    put(&tree, "pool/abc.py", "");
    put(&tree, "rust/phases/src/seats.rs", "");
    put(&tree, "rust/phases/src/lib.rs", "");
    put(&tree, "rust/phases/src/main.rs", "");
    put(&tree, "rust/x/mod.rs", "");
    put(&tree, "rust/.rs", "");
    std::os::unix::fs::symlink(tree.join("ledgers"), tree.join("ledgers/linked")).unwrap();
    let names = engine_modules(&tree);
    let listed: Vec<&str> = names.iter().map(String::as_str).collect();
    assert_eq!(listed, vec!["hamlet", "knots", "linked", "seats", "ways"]);
}

#[test]
fn a_task_s_lines_are_its_line_and_the_indented_lines_under_it() {
    karo_project::testkit::shop();
    let dir = held_repo("lines");
    let d = root_of(&dir).join("specs/open/features/9001-x");
    task_files(
        &d,
        "- [ ] T01 [touches: rust/a] a\n      research: rendering\n- [ ] T02 b\n- [x] T03 c\n",
    );
    let first = "- [ ] T01 [touches: rust/a] a\n      research: rendering";
    assert_eq!(task_lines(&d, "T01").unwrap(), first);
    assert_eq!(
        task_lines(&d, "T02").unwrap(),
        "- [ ] T02 [touches: none] b"
    );
    for gone in ["T03", "T99"] {
        assert_eq!(task_lines(&d, gone).unwrap(), "");
    }
    assert!(!d.join("tasks.md").exists());
}

#[test]
fn an_engine_task_is_one_not_sure_to_be_outside_the_engine() {
    karo_project::testkit::shop();
    let dir = held_repo("engine");
    let tree = root_of(&dir);
    put(&tree, "ledgers/knots.py", "");
    let d = tree.join("specs/open/features/9001-x");
    let engine = |tasks: &str, section: Option<&str>| {
        task_files(&d, tasks);
        is_engine_task(&tree, &d, "T01", section).unwrap()
    };
    assert!(engine("- [ ] T02 x\n", None), "a task not found is unsure");
    assert!(engine("- [ ] T01 edit ledgers/x.py\n", None));
    assert!(engine("- [ ] T01 edit scripts/x for knots\n", None));
    assert!(engine(
        "- [ ] T01 edit scripts/x\n  research: physical\n",
        None
    ));
    assert!(engine(
        "- [ ] T01 edit scripts/x\n",
        Some("touches rust/phases/y.rs")
    ));
    assert!(engine("- [ ] T01 names nothing\n", None));
    assert!(!engine("- [ ] T01 edit scripts/x\n", None));
    assert!(!engine("- [ ] T01 the Makefile\n", Some("")));
    assert!(engine("- [ ] T01 edit my-scripts/x\n", None));
}

#[test]
fn a_held_feature_refuses_an_engine_task_and_admits_another_with_a_reason() {
    karo_project::testkit::shop();
    let dir = held_repo("hold");
    let tree = root_of(&dir);
    let d = tree.join("specs/open/features/9001-x");
    let ask = |task: &str, ok: &str| refusal(&tree, &d, task, None, ok).unwrap();
    task_files(&d, "- [ ] T01 edit scripts/x\n- [ ] T02 edit ledgers/y\n");
    put(
        &d,
        "spec.md",
        "**Status**: Filed; ON HOLD until feature 9003\n",
    );
    put(
        &tree,
        "specs/open/features/9003-holder/spec.md",
        "**Status**: In progress\n",
    );
    task_files(
        &tree.join("specs/open/features/9003-holder"),
        "- [ ] T01 a\n",
    );
    assert_eq!(ask("T01", ""), "", "a spec's words hold nothing");
    // another feature's hold, or one of a single task, is not this feature's
    hold(&tree, "9002", &["F9003"]);
    hold(&tree, "9001 T02", &["F9003"]);
    assert_eq!(ask("T02", ""), "");
    hold(&tree, "9001", &["F9003"]);
    assert_eq!(
        ask("T01", "  "),
        "task-start: REFUSED - 9001-x is ON HOLD until feature 9003 is done. T01 does not change the engine, so it may start with a reason: make task-start F=9001 T=T01 HOLD_OK=\"<why it cannot wait>\""
    );
    assert_eq!(ask("T01", "a reason"), "");
    assert!(ask("T02", "a reason").contains("T02 changes the engine"));
    // the holder closed, nothing holds
    std::fs::create_dir_all(tree.join("specs/closed/features")).unwrap();
    std::fs::rename(
        tree.join("specs/open/features/9003-holder"),
        tree.join("specs/closed/features/9003-holder"),
    )
    .unwrap();
    assert_eq!((holder(&d), ask("T02", "")), (None, String::new()));
    // with no condition, a command alone lifts it
    hold(&tree, "9001", &[]);
    assert!(ask("T01", "").contains("until make pool-hold CLEAR=1 TASKS=9001 lifts it."));
}
