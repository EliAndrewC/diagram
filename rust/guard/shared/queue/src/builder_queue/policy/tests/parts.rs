// The git starts a ranking makes do not grow with a feature's task files, nor with the parts a long `plan.md` is split into: the preload
// reads them together, in a few `git cat-file --batch` calls at `staging` whatever their number. A `git show` for each would make `make
// builder-next` take over a minute.

use super::*;
use std::fmt::Write as _;

// 461 on `staging` with `n` more open tasks, each a file of its own, and a plan of `n` parts, at `hand-in-base` `staged`; the tree's own copy
// is left as it was.
fn split(clone: &Path, n: usize) {
    let git = |args: &[&str]| crate::testkit::git(clone, args);
    let d = clone.join("specs/open/features/461-landing-lane");
    let mut list = String::new();
    for i in 0..n {
        let id = 900 + i;
        put(
            &d.join(format!("tasks/F461.T{id}.md")),
            &format!("---\nid: F461.T{id}\ntitle: a task of its own\ntype: Lane\n---\n\nWhy.\n"),
        );
        let name = format!("plan/{:02}-t{id}.md", i + 1);
        put(&d.join(&name), &format!("### T{id} (why)\n"));
        writeln!(list, "- `{name}`").unwrap();
    }
    let mark = l7r_records::features::archive::plan_parts::MARK;
    let end = l7r_records::features::archive::plan_parts::END;
    put(
        &d.join("plan.md"),
        &format!("# Plan\n\n{mark}\n{list}{end}\n"),
    );
    git(&["add", "-A", "specs"]);
    git(&["commit", "-qm", "461's tasks filed"]);
    git(&["update-ref", "refs/heads/staging", "HEAD"]);
    let _ = std::fs::remove_dir_all(d.join("tasks"));
    let _ = std::fs::remove_dir_all(d.join("plan"));
    put(
        &clone.join("docs/settings/switches.json"),
        "{\"hand-in-base\": {\"state\": \"staged\"}}",
    );
}

// The git commands one ranking of the clone asks, after its `n` tasks are filed; it asserts that each is offered.
fn starts(clone: &Path, n: usize) -> usize {
    split(clone, n);
    let before = l7r_os::testkit::git::asked();
    let r = ranked(clone, "");
    let asked = l7r_os::testkit::git::asked() - before;
    let offered = names(&r.work);
    for i in 0..n {
        let name = format!("461 T{}", 900 + i);
        assert!(offered.contains(&name), "{name} in {offered:?}");
    }
    asked
}

// Asserts BUILDER_SCHEDULING_POLICY.one_ranking.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn task_files_and_plan_parts_start_no_git_of_their_own() {
    let (_dir, clone) = world("parts", &format!("461 all{WORDS}\n"));
    let two = starts(&clone, 2);
    let eight = starts(&clone, 8);
    assert!(two > 0);
    assert_eq!(eight, two);
}
