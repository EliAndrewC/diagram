// 477 T640, red first: `make builder-next` took 76 s (2026-12-16); after the run list's reads (`tests/run.rs`) a git shim on PATH
// still counted 187 `git show` starts of its 307 (2026-12-17), each a part of a rolled-over `tasks.md` or `plan.md` (477 T330, T329)
// read alone - the ranking's preload read `tasks.md` and `plan.md` at `staging` in one `git cat-file --batch` but none of the parts
// they list. The parts are preloaded with them: the git starts a ranking makes do not grow with a feature's parts.

use super::*;
use std::fmt::Write as _;

// 461's open tasks rolled into `n` parts on `staging`, at `hand-in-base` `staged`, the tree's own copy left whole.
fn split(clone: &Path, n: usize) {
    let git = |args: &[&str]| {
        let ran = l7r_base::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(clone)
                .args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .args(args),
        )
        .unwrap();
        assert!(ran.status.success(), "{args:?}");
    };
    let d = clone.join("specs/461-landing-lane");
    let whole = std::fs::read_to_string(d.join("tasks.md")).unwrap();
    let _ = std::fs::remove_dir_all(d.join("tasks"));
    let mut list = String::new();
    for i in 0..n {
        let name = format!("tasks/{:02}-t{}.md", i + 1, 900 + i);
        put(
            &d.join(&name),
            &format!("- [ ] T{} a rolled-over task\n", 900 + i),
        );
        writeln!(list, "- `{name}`").unwrap();
    }
    let parts = l7r_records::features::archive::tasks_parts::MARK;
    let end = l7r_records::features::archive::tasks_parts::END;
    put(
        &d.join("tasks.md"),
        &format!("# Tasks\n\n{parts}\n{list}{end}\n{whole}"),
    );
    git(&["add", "-A", "specs"]);
    git(&["commit", "-qm", "461's tasks rolled over"]);
    git(&["update-ref", "refs/heads/staging", "HEAD"]);
    put(&d.join("tasks.md"), &whole);
    let _ = std::fs::remove_dir_all(d.join("tasks"));
    put(
        &clone.join("docs/settings/switches.json"),
        "{\"hand-in-base\": {\"state\": \"staged\"}}",
    );
}

// The git starts one ranking of the clone makes, after its `n` parts are made, each part's open task asserted read and offered, its ticked one never.
fn starts(clone: &Path, n: usize) -> usize {
    split(clone, n);
    let before = l7r_base::spawn::SPAWNED.get();
    let r = ranked(clone, "");
    let spawned = l7r_base::spawn::SPAWNED.get() - before;
    let offered = names(&r.work);
    for i in 0..n {
        let name = format!("461 T{}", 900 + i);
        assert!(offered.contains(&name), "{name} in {offered:?}");
        let ticked = format!("461 T{}", 800 + i);
        assert!(!offered.contains(&ticked), "{ticked} in {offered:?}");
    }
    spawned
}

// Asserts BUILDER_SCHEDULING_POLICY.one_ranking.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_rolled_over_tasks_md_s_parts_start_no_git_of_their_own() {
    let (_dir, clone) = world("parts", &format!("461 all{WORDS}\n"));
    let two = starts(&clone, 2);
    let eight = starts(&clone, 8);
    assert_eq!(eight, two);
}
