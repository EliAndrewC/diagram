//! 464 T69 (3) on 2026-11-29's shapes: 461 T92 and T148 handed in by one measurement, T148 ARISEN and its build owed; 461 T83 alone,
//! its window NOT LIKE.

use super::refusal_of;

fn tasks(t: &[&str]) -> Vec<String> {
    t.iter().map(|s| (*s).to_owned()).collect()
}

const M: &str = "measurement";

#[test]
fn a_measurement_names_each_task_it_completes_or_leaves_open_to_a_filed_task() {
    let open = |t: &str| t == "T206";
    let both = tasks(&["T92", "T148"]);
    // the 2026-11-29 message: a Decisions list and no account - refused, naming both
    let bare = refusal_of(
        M,
        "461",
        &both,
        "461 T92, T148: read\n\nDecisions:\n- one",
        &open,
    )
    .unwrap();
    assert!(bare.contains("accounts for no task of T92, T148"), "{bare}");
    assert!(bare.contains("make builder-done again"), "{bare}");
    // T92 completed, T148 left open to its filed build
    let fine = "s\n\nCompletes: T92\nLeaves open: T148 (ARISEN) -> T206\n\nDecisions: none";
    assert_eq!(refusal_of(M, "461", &both, fine, &open), None);
    // left open to nothing filed, or to a task not open
    for line in ["Leaves open: T148", "Leaves open: T148 -> T207"] {
        let said = refusal_of(
            M,
            "461",
            &both,
            &format!("s\n\nCompletes: T92\n{line}"),
            &open,
        )
        .unwrap();
        assert!(said.contains("for T148 names no open task"), "{said}");
        assert!(!said.contains("accounts for no task"), "{said}");
    }
    // a <feature>:<task> hand-in reads its bare id
    assert_eq!(
        refusal_of(
            M,
            "461",
            &tasks(&["461:T83"]),
            "s\n\nCompletes: 461:T83",
            &open
        ),
        None
    );
    // a fix's hand-in is not asked
    assert_eq!(refusal_of("fix", "461", &both, "s", &open), None);
    // a `Leaves open:` with no id is passed over
    let said = refusal_of(
        M,
        "461",
        &tasks(&["T83"]),
        "s\n\nLeaves open: nothing",
        &open,
    )
    .unwrap();
    assert!(said.contains("accounts for no task of T83"), "{said}");
}

/// The landing's `ticked` is the shared reading (477 T27; its cases in `l7r_shared`'s `policy/completes/tests.rs`).
#[test]
fn the_landing_ticks_by_the_shared_reading() {
    let both = tasks(&["T92", "T148"]);
    let said = "s\n\nCompletes: T92\nLeaves open: T148 -> T206";
    assert_eq!(
        super::ticked("461", &both, said),
        l7r_shared::builder_queue::policy::completes::ticked("461", &both, said)
    );
    assert_eq!(super::ticked("461", &both, said), tasks(&["T92"]));
}

/// The hand-in's own reading: the open tasks from the feature's tasks.md in its tree.
#[test]
fn the_open_tasks_are_read_from_the_tree_s_tasks_md() {
    let t = l7r_shared::tempdir::TempDir::new("completes-tree");
    l7r_gate_core::ci::fixtures::put(
        &t,
        "specs/461-x/tasks.md",
        "# Tasks\n\n- [ ] T206 the build\n",
    );
    let both = tasks(&["T92", "T148"]);
    let asked = |message| super::super::Asked {
        tree: &t,
        base: "",
        feature: "461",
        tasks: &both,
        note: "",
        message,
        kind: M,
        staged: false,
    };
    assert_eq!(
        super::refusal(&asked("s\n\nCompletes: T92\nLeaves open: T148 -> T206")),
        None
    );
    assert!(super::refusal(&asked("s\n\nCompletes: T92\nLeaves open: T148 -> T207")).is_some());
}

/// 477 T217 on 484 T05's shape (d85b193ce5): a fix whose message says its rest was filed as other tasks, with no account, was
/// taken as completing its task; it is asked the same account a measurement is. One that names only a found defect it filed
/// answers with a `Completes:` line.
#[test]
fn a_fix_that_says_its_rest_was_filed_accounts_for_its_task() {
    let open = |t: &str| t == "T32" || t == "T39";
    let t05 = tasks(&["T05"]);
    let said = "484 T05: 18 over-bar .md split; the 15 whose readers need more filed as T32-T39\n\nDecisions:\n- one";
    let why = refusal_of("fix", "461", &t05, said, &open).unwrap();
    assert!(why.contains("says work was filed as T32"), "{why}");
    assert!(why.contains("accounts for no task of T05"), "{why}");
    // the account either way, a feature-prefixed or capitalized `Filed as` read too
    for line in ["Completes: T05", "Leaves open: T05 -> T32"] {
        assert_eq!(
            refusal_of("fix", "461", &t05, &format!("{said}\n{line}"), &open),
            None
        );
    }
    assert!(refusal_of("fix", "461", &t05, "s\n\n- a bug Filed as 484 T39.", &open).is_some());
    // no `filed as` with a task, no account asked
    for plain in [
        "s\n\nDecisions: none",
        "s: the rest filed as noted",
        "s: filed as",
    ] {
        let got = refusal_of("fix", "461", &t05, plain, &open);
        assert_eq!(got, None, "{plain}");
    }
}

/// 477 T275: a spanning measurement (462 T5,464:T5) whose `Completes: T5` accounts for its own feature's T5 alone.
#[test]
fn a_spanning_hand_in_s_bare_id_accounts_for_its_own_feature_s() {
    // no open task is asked of: the refusal stands on the `Completes:` line alone
    let said = refusal_of(
        M,
        "462",
        &tasks(&["T5", "464:T5"]),
        "s\n\nCompletes: T5",
        &str::is_empty,
    )
    .unwrap();
    assert!(said.contains("accounts for no task of 464:T5"), "{said}");
}
