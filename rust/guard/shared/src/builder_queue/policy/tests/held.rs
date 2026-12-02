//! 470 T27: a task no queue line names is checked against EVERY held tree by the paths its box line names, and a READY entry
//! against a held tree whose task no queue line names. On 2026-12-01/02 features 467 to 474 had no queues, so the overlap rule
//! (T297) held nothing back: six 467 shell-walk tasks and T37/T38 edited `rust/guard/shared/src/tree*` in parallel, and 5 of the
//! night's 8 regressions came from that crate (467 T40, T45, T50, T52, T53).

use super::*;
use crate::builder_queue::policy::held::named;

const FAITHFUL: &str = "## Review history\n\n- 2026-12-01, round 1: FAITHFUL.\n";

#[test]
fn an_unlisted_task_whose_paths_a_held_tree_touches_is_held_back() {
    let (dir, clone) = world("held", "");
    answered(&clone);
    put(
        &clone.join("specs/9101-open/spec.md"),
        &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
    );
    put(
        &clone.join("specs/9101-open/tasks.md"),
        "- [ ] T12 [bugfix] the walk, rust/guard/shared/src/tree/walk.rs\n- [ ] T13 [bugfix] the shell walk (rust/guard/shared/src/tree*)\n- [ ] T14 [bugfix] a doc, docs/guards.md\n- [ ] T15 plain work naming no path\n- [ ] T16 the brief's tree, rust/gate/crates/task/src/builder_tree.rs\n- [ ] T17 a sibling crate, rust/guard/shared2/src/x.rs\n",
    );
    put(
        &clone.join("specs/462-efficiency-backlog/queue.txt"),
        "T533 fix crates=rust/gate/crates/task files=-\nT301 fix crates=rust/guard/shared files=-\n",
    );
    let at = |b: &str| dir.join(b).to_string_lossy().into_owned();
    crate::builder_pool::write(
        &clone.join(".git"),
        &[
            tree(&at("b0"), "461", &["T76"]),
            tree(&at("b1"), "9101", &["T12"]),
            tree(&at("b2"), "462", &["T533"]),
            tree(&at("b3"), "", &[]),
        ],
    )
    .unwrap();
    let r = ranked(&clone, "");
    let all = names(&r.work);
    // T13 shares the crate rust/guard/shared with T12's tree, T16 the crate rust/gate/crates/task with T533's entry in flight
    for gone in ["9101 T13", "9101 T16", "9101 T12"] {
        assert!(!all.contains(&gone.to_owned()), "{gone}: {all:?}");
    }
    // a doc, a line naming no path and a crate that only begins with the same letters overlap nothing
    for kept in ["9101 T14", "9101 T15", "9101 T17"] {
        assert!(all.contains(&kept.to_owned()), "{kept}: {all:?}");
    }
    // the READY entry T301 (crates=rust/guard/shared) is held back by 9101 T12's tree, which no queue line names
    assert!(!all.contains(&"462 T301".to_owned()), "{all:?}");
    // T12's tree released: T13 and T301 are offered again
    crate::builder_pool::write(
        &clone.join(".git"),
        &[
            tree(&at("b0"), "461", &["T76"]),
            tree(&at("b2"), "462", &["T533"]),
        ],
    )
    .unwrap();
    let all = names(&ranked(&clone, "").work);
    for back in ["9101 T13", "9101 T12", "462 T301"] {
        assert!(all.contains(&back.to_owned()), "{back}: {all:?}");
    }
}

#[test]
fn a_line_s_paths_are_its_crates_and_its_other_repository_paths() {
    assert_eq!(
        named("- [ ] T1 fix (rust/guard/shared/src/tree*), `docs/guards.md`; rust/gate/crates/task/tests/a.rs and scripts/x.sh/ and the rest"),
        [
            "rust/guard/shared",
            "docs/guards.md",
            "rust/gate/crates/task",
            "scripts/x.sh"
        ]
    );
    assert!(named("- [ ] T2 no path at all, rust/ alone").is_empty());
    assert_eq!(
        named("- [ ] T3 dev/measurements/*/x.md"),
        ["dev/measurements"]
    );
}
