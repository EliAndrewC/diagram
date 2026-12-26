// The wait a builder writes in its own task's file, over the file `staging` holds.

use l7r_gate_core::ci::fixtures::tasks_as_lines;
use l7r_gate_core::ci::fixtures::{git, put};

use super::{asked, with, written};
use crate::told::layout_world;

fn tasks(all: &[&str]) -> Vec<String> {
    all.iter().map(|t| (*t).to_owned()).collect()
}

#[test]
fn a_wait_joins_those_the_file_has_and_one_that_stands_changes_nothing() {
    let old = "---\nid: S1\ntitle: one\n---\n\nWhy.\n";
    let first = with(old, &tasks(&["S8"])).unwrap();
    assert_eq!(
        first,
        "---\nid: S1\ntitle: one\nwaits-on: S8\n---\n\nWhy.\n"
    );
    let both = with(&first, &tasks(&["S8", "F7.T9"])).unwrap();
    assert!(both.contains("\nwaits-on: S8, F7.T9\n"), "{both}");
    assert_eq!(with(&both, &tasks(&["F7.T9"])).unwrap(), both);
    assert!(with("no header\n", &tasks(&["S8"])).is_err());
}

#[test]
fn only_another_task_is_waited_on() {
    let mine = tasks(&["T1", "T2"]);
    let on = |w: &str| asked("9001", &mine, w);
    assert_eq!(on("T8, 9001:T8 7:T1").unwrap(), ["T8", "7:T1"]);
    assert!(on("GM").unwrap_err().contains("WAITS=GM is no task"));
    assert!(on("9001:T2").unwrap_err().ends_with("is the task itself"));
    assert!(on(" , ").unwrap_err().contains("names no task"));
}

#[test]
fn the_wait_is_written_in_the_file_staging_holds() {
    let (_dir, root) = layout_world("queue-waits-on");
    let p = crate::builder_tree::pool(&root).unwrap();
    let was = std::fs::read_to_string(root.join("specs/open/features/9001-x/tasks.md")).unwrap();
    let more = format!("{was}- [ ] T10 the first\n- [ ] T12 a line alone\n");
    tasks_as_lines(&root.join("specs/open/features/9001-x"), &more);
    let at = "specs/open/features/9001-x/tasks/F9001.T11.md";
    let own = "---\nid: F9001.T11\ntitle: the second\ntype: Lane\n---\n\nWhy.\n";
    put(&root, at, own);
    let alone = "specs/open/standalone-tasks/S5.md";
    put(
        &root,
        alone,
        "---\nid: S5\ntitle: alone\ntype: Lane\n---\n\nWhy.\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "filed"]);
    let mine = tasks(&["T11"]);
    let ask = |key: &str, on: &str| written(&p, (key, &mine), on, "HEAD");
    let w = ask("9001", "T10").unwrap();
    let text = own.replace("Lane\n", "Lane\nwaits-on: F9001.T10\n");
    assert_eq!(w.files, [(at.to_owned(), text.clone())]);
    assert_eq!((w.on.as_str(), w.said.as_str()), ("T10", at));
    let far = ask("9001", "standalone:S5").unwrap();
    assert!(far.files[0].1.contains("\nwaits-on: S5\n"), "{far:?}");
    let refused = |key: &str, on: &str| ask(key, on).unwrap_err();
    assert!(refused("9001", "T99").contains("T99 has no box"));
    assert!(ask("8999", "T10").is_err());
    // a task that is a line of tasks.md has no file to write in
    let line = written(&p, ("9001", &tasks(&["T12"])), "T10", "HEAD").unwrap_err();
    assert!(line.contains("T12 has no open file of its own"), "{line}");
    // the clone holds the feature, the revision asked does not
    let gone = written(&p, ("9001", &mine), "T10", "no-such-rev").unwrap_err();
    let none = gone.contains("holds no directory of feature 9001");
    assert!(none, "{gone}");
    put(&root, at, &text);
    git(&root, &["commit", "-qam", "waits"]);
    assert!(ask("9001", "T10").unwrap().files.is_empty());
}
