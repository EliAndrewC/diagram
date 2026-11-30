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
    let bare = refusal_of(M, &both, "461 T92, T148: read\n\nDecisions:\n- one", &open).unwrap();
    assert!(bare.contains("accounts for no task of T92, T148"), "{bare}");
    assert!(bare.contains("make builder-done again"), "{bare}");
    // T92 completed, T148 left open to its filed build
    let fine = "s\n\nCompletes: T92\nLeaves open: T148 (ARISEN) -> T206\n\nDecisions: none";
    assert_eq!(refusal_of(M, &both, fine, &open), None);
    // left open to nothing filed, or to a task not open
    for line in ["Leaves open: T148", "Leaves open: T148 -> T207"] {
        let said = refusal_of(M, &both, &format!("s\n\nCompletes: T92\n{line}"), &open).unwrap();
        assert!(said.contains("for T148 names no open task"), "{said}");
        assert!(!said.contains("accounts for no task"), "{said}");
    }
    // a <feature>:<task> hand-in reads its bare id
    assert_eq!(
        refusal_of(M, &tasks(&["461:T83"]), "s\n\nCompletes: 461:T83", &open),
        None
    );
    // a fix's hand-in is not asked
    assert_eq!(refusal_of("fix", &both, "s", &open), None);
    // a `Leaves open:` with no id is passed over
    let said = refusal_of(M, &tasks(&["T83"]), "s\n\nLeaves open: nothing", &open).unwrap();
    assert!(said.contains("accounts for no task of T83"), "{said}");
}

/// 461 T247 on 22a0b96ac6's message: T202 on both lines, T198 left open - neither ticked; a fix's message ticks every task.
#[test]
fn a_hand_in_ticks_what_its_message_completes_and_leaves_none_open() {
    use super::ticked;
    let both = tasks(&["T198", "T202"]);
    let said = "461 T198,T202: no window\n\nCompletes: neither task's rerun; T202's r34 trace is done (T114 fixed it).\nLeaves open: T198 and T202's reruns - filed as 461 T242.\n\nDecisions:\n- one";
    assert!(ticked(&both, said).is_empty());
    assert_eq!(
        ticked(&both, "461 T198,T202: fixed\n\nDecisions: none"),
        both
    );
    let one = "s\n\nCompletes: 461:T198\nLeaves open: T202 -> T242";
    assert_eq!(
        ticked(&tasks(&["461:T198", "T202"]), one),
        tasks(&["461:T198"])
    );
    assert_eq!(ticked(&both, "s\n\nCompletes: T202"), tasks(&["T202"]));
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
