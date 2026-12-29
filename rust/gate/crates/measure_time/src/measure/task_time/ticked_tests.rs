// A task ticked by another route than `make land` - by the lane for a hand-in that reached main otherwise, by the direct route, by hand -
// is a landing; a withdrawal and an archive move are not.

use std::path::Path;

use super::super::events::ts;
use super::tests::{args, world};
use super::*;
use karo_gate_core::ci::fixtures::{git_at as git, put};

fn commit(root: &Path, when: &str, subject: &str, files: &[(&str, &str)]) {
    for (p, text) in files {
        put(root, p, text);
    }
    git(root, when, &["add", "-A", "specs"]);
    git(root, when, &["commit", "-q", "-m", subject]);
}

// The fixture's tasks: T3 ticked by the lane on main (no `make land` end line), T4 withdrawn, T5's line restated (an amendment, still
// open), T6 ticked with its done line committed later, and an earlier done line moved to an archive part.
fn ticked_on_main(root: &Path) {
    karo_gate_core::ci::fixtures::held(root, &["-b", "main"]);
    commit(
        root,
        "2026-11-25T10:01:00Z",
        "451-x: tasks",
        &[
            (
                "specs/open/features/451-x/tasks.md",
                "- [ ] T3 three\n- [ ] T4 four\n- [ ] T5 five\n- [ ] T6 six\n",
            ),
            ("specs/open/features/451-x/tasks-done.md", "- [x] T0 zero\n"),
        ],
    );
    commit(
        root,
        "2026-11-25T10:05:00Z",
        "451 T3 ticked (the lane, on main by another route: the step); 451 T4 withdrawn; T0 archived",
        &[
            ("specs/open/features/451-x/tasks.md", "- [ ] T5 five, restated\n"),
            (
                "specs/open/features/451-x/tasks-done.md",
                "- [x] T3 three landed on main by another route\n- [x] T4 four Withdrawn 2026-11-25: a duplicate\n",
            ),
            ("specs/open/features/451-x/archive/tasks-done/001-T0-T0.md", "- [x] T0 zero\n"),
        ],
    );
    commit(
        root,
        "2026-11-25T10:06:00Z",
        "451-x: the tick's archive part, untracked until now",
        &[(
            "specs/open/features/451-x/archive/tasks-done/002-T6-T6.md",
            "- [x] T6 six\n",
        )],
    );
}

#[test]
fn a_task_ticked_on_main_by_another_route_is_landed() {
    let (d, root) = world();
    let r = Path::new(&root);
    ticked_on_main(r);
    let projects = d.join("home");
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

// A box ticked in its hand-in reaches develop with its work, and the lane batch that later lands it on main ticks nothing, though its `make land` end
// line still names it. The fixture: on develop, 451 T1 ticked at 09:50 (before the window), T9 at 10:01 and T8 at 10:02; on main (HEAD),
// T9 ticked again at 10:05; T1's lane batch ends on main at 10:06:45.
fn ticked_on_develop(root: &Path) {
    karo_gate_core::ci::fixtures::held(root, &["-b", "main"]);
    let open = "- [ ] T1 one\n- [ ] T8 eight\n- [ ] T9 nine\n";
    commit(
        root,
        "2026-11-25T09:40:00Z",
        "451-x: tasks",
        &[
            ("specs/open/features/451-x/tasks.md", open),
            ("specs/open/features/451-x/tasks-done.md", ""),
        ],
    );
    git(
        root,
        "2026-11-25T09:40:00Z",
        &["checkout", "-q", "-b", "develop"],
    );
    let tick = |when: &str, open: &str, done: &str| {
        commit(
            root,
            when,
            "ticked (promoted onto develop)",
            &[
                ("specs/open/features/451-x/tasks.md", open),
                ("specs/open/features/451-x/tasks-done.md", done),
            ],
        );
    };
    tick(
        "2026-11-25T09:50:00Z",
        "- [ ] T8 eight\n- [ ] T9 nine\n",
        "- [x] T1 one\n",
    );
    tick(
        "2026-11-25T10:01:00Z",
        "- [ ] T8 eight\n",
        "- [x] T1 one\n- [x] T9 nine\n",
    );
    tick(
        "2026-11-25T10:02:00Z",
        "",
        "- [x] T1 one\n- [x] T9 nine\n- [x] T8 eight\n",
    );
    git(root, "2026-11-25T10:05:00Z", &["checkout", "-q", "main"]);
    commit(
        root,
        "2026-11-25T10:05:00Z",
        "451 T9 ticked on main",
        &[
            (
                "specs/open/features/451-x/tasks.md",
                "- [ ] T1 one\n- [ ] T8 eight\n",
            ),
            ("specs/open/features/451-x/tasks-done.md", "- [x] T9 nine\n"),
        ],
    );
}

#[test]
fn a_task_ticked_on_develop_lands_at_that_tick_and_its_lane_batch_on_main_is_no_landing() {
    let (d, root) = world();
    let r = Path::new(&root);
    ticked_on_develop(r);
    let got = cli(
        &args(&[
            "--root",
            &root,
            "--since",
            "2026-11-25T10:00:00Z",
            "--until",
            "2026-11-25T10:06:50Z",
        ]),
        &d.join("home"),
        ts("2026-11-25T10:30:00Z").unwrap(),
    );
    assert_eq!(got.code, 0, "{}", got.stderr);
    let out = got.stdout;
    assert!(out.contains("(3 tasks landed)"), "{out}");
    assert!(out.contains("## 451-x T8 (landed 10:02"), "{out}");
    assert!(out.contains("## 451-x T9 (landed 10:01"), "{out}");
    assert!(out.contains("## 449-z T1 (landed 10:02"), "{out}");
    assert!(!out.contains("## 451-x T1 "), "{out}");
}
