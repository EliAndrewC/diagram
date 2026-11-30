//! 461 T245: a task ticked on the clone's main by another route than `make land` - the lane's tick of a hand-in main reached by
//! another route, the direct route's, a tick by hand - is a landing; a withdrawal and an archive move are not.

use std::path::Path;

use super::super::events::ts;
use super::super::feature_report::tests::{git, put};
use super::tests::{args, world};
use super::*;

fn commit(root: &Path, when: &str, subject: &str, files: &[(&str, &str)]) {
    for (p, text) in files {
        put(root, p, text);
    }
    git(root, when, &["add", "-A", "specs"]);
    git(root, when, &["commit", "-q", "-m", subject]);
}

/// The fixture's tasks: T3 ticked by the lane on main (no `make land` end line), T4 withdrawn, T5's line restated (an amendment,
/// still open), T6 ticked with its done line committed later (c5e9c576da's shape), and an earlier done line moved to an archive part.
fn ticked_on_main(root: &Path) {
    git(root, "2026-11-25T10:01:00Z", &["init", "-q", "-b", "main"]);
    commit(
        root,
        "2026-11-25T10:01:00Z",
        "451-x: tasks",
        &[
            (
                "specs/451-x/tasks.md",
                "- [ ] T3 three\n- [ ] T4 four\n- [ ] T5 five\n- [ ] T6 six\n",
            ),
            ("specs/451-x/tasks-done.md", "- [x] T0 zero\n"),
        ],
    );
    commit(
        root,
        "2026-11-25T10:05:00Z",
        "451 T3 ticked (the lane, on main by another route: the step); 451 T4 withdrawn; T0 archived",
        &[
            ("specs/451-x/tasks.md", "- [ ] T5 five, restated\n"),
            (
                "specs/451-x/tasks-done.md",
                "- [x] T3 three landed on main by another route\n- [x] T4 four Withdrawn 2026-11-25: a duplicate\n",
            ),
            ("specs/451-x/archive/tasks-done/001-T0-T0.md", "- [x] T0 zero\n"),
        ],
    );
    commit(
        root,
        "2026-11-25T10:06:00Z",
        "451-x: the tick's archive part, untracked until now",
        &[(
            "specs/451-x/archive/tasks-done/002-T6-T6.md",
            "- [x] T6 six\n",
        )],
    );
}

#[test]
fn a_task_ticked_on_main_by_another_route_is_landed() {
    let (d, root) = world();
    let r = Path::new(&root);
    ticked_on_main(r);
    let (projects, clones) = (d.join("home"), d.join("clones"));
    let now = ts("2026-11-25T10:30:00Z").unwrap();
    let got = cli(
        &args(&[
            "--root",
            &root,
            "--since",
            "2026-11-25T10:00:00Z",
            "--until",
            "2026-11-25T10:06:50Z",
        ]),
        &projects,
        &clones,
        now,
    );
    assert_eq!(got.code, 0, "{}", got.stderr);
    let out = got.stdout;
    assert!(out.contains("(4 tasks landed)"), "{out}");
    assert!(out.contains("## 451-x T3 (landed 10:05"), "{out}");
    assert!(out.contains("## 451-x T6 (landed 10:05"), "{out}");
    for not in ["## 451-x T4", "## 451-x T5", "## 451-x T0"] {
        assert!(!out.contains(not), "{not}\n---\n{out}");
    }
}
