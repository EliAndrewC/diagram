// A measurement's account of its tasks: two handed in together, one of them only finding that something must be built, and one task
// alone.

use super::refusal_of;
use l7r_queue::builder_queue::policy::completes::Task;

fn tasks(t: &[&str]) -> Vec<String> {
    t.iter().map(|s| (*s).to_owned()).collect()
}

const M: &str = "measurement";

// No task is one a procedure closes out.
fn none(_: &Task) -> bool {
    false
}

// Asserts TASK_TICK_BRANCH.hand_in_accounts_for_tasks.
#[test]
fn a_measurement_names_each_task_it_completes_or_leaves_open_to_a_filed_task() {
    let open = |(_, t): &Task| t == "T206";
    let both = tasks(&["T92", "T148"]);
    // a Decisions list and no account: refused, naming both tasks
    let bare = refusal_of(
        M,
        "461",
        &both,
        "461 T92, T148: read\n\nDecisions:\n- one",
        &none,
        &open,
    )
    .unwrap();
    assert!(bare.contains("accounts for no task of T92, T148"), "{bare}");
    assert!(bare.contains("make builder-done again"), "{bare}");
    // one task completed, the other left open to its filed build
    let fine = "s\n\nCompletes: T92\nLeaves open: T148 (ARISEN) -> T206\n\nDecisions: none";
    assert_eq!(refusal_of(M, "461", &both, fine, &none, &open), None);
    // left open to nothing filed, or to a task not open
    for line in ["Leaves open: T148", "Leaves open: T148 -> T207"] {
        let said = refusal_of(
            M,
            "461",
            &both,
            &format!("s\n\nCompletes: T92\n{line}"),
            &none,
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
            &none,
            &open
        ),
        None
    );
    // a fix's hand-in is not asked
    assert_eq!(refusal_of("fix", "461", &both, "s", &none, &open), None);
    // a `Leaves open:` with no id is passed over
    let said = refusal_of(
        M,
        "461",
        &tasks(&["T83"]),
        "s\n\nLeaves open: nothing",
        &none,
        &open,
    )
    .unwrap();
    assert!(said.contains("accounts for no task of T83"), "{said}");
}

// The hand-in ticks by the reading the queue uses (its cases are in `l7r_queue`'s `policy/completes/tests.rs`).
// Asserts TASK_TICK_BRANCH.hand_in_accounts_for_tasks.
#[test]
fn the_landing_ticks_by_the_shared_reading() {
    let both = tasks(&["T92", "T148"]);
    let said = "s\n\nCompletes: T92\nLeaves open: T148 -> T206";
    assert_eq!(
        super::ticked("461", &both, said),
        l7r_queue::builder_queue::policy::completes::ticked("461", &both, said)
    );
    assert_eq!(super::ticked("461", &both, said), tasks(&["T92"]));
}

// The hand-in's own reading: the open tasks from the feature's tasks.md in its tree.
// Asserts TASK_TICK_BRANCH.hand_in_accounts_for_tasks.
#[test]
fn the_open_tasks_are_read_from_the_tree_s_tasks_md() {
    let t = l7r_os::tempdir::TempDir::new("completes-tree");
    l7r_gate_core::ci::fixtures::put(
        &t,
        "specs/open/features/461-x/tasks.md",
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

// A fix whose message says its rest was filed as other tasks, with no account, would be taken as completing its task, so it is
// asked the account a measurement is. One that names only a defect it found and filed answers with a `Completes:` line.
// Asserts TASK_TICK_BRANCH.hand_in_accounts_for_tasks.
#[test]
fn a_fix_that_says_its_rest_was_filed_accounts_for_its_task() {
    let open = |(_, t): &Task| t == "T32" || t == "T39";
    let t05 = tasks(&["T05"]);
    let said = "484 T05: 18 over-bar .md split; the 15 whose readers need more filed as T32-T39\n\nDecisions:\n- one";
    let why = refusal_of("fix", "461", &t05, said, &none, &open).unwrap();
    assert!(why.contains("says work was filed as T32"), "{why}");
    assert!(why.contains("accounts for no task of T05"), "{why}");
    // the account either way, a feature-prefixed or capitalized `Filed as` read too
    for line in ["Completes: T05", "Leaves open: T05 -> T32"] {
        assert_eq!(
            refusal_of("fix", "461", &t05, &format!("{said}\n{line}"), &none, &open),
            None
        );
    }
    assert!(refusal_of(
        "fix",
        "461",
        &t05,
        "s\n\n- a bug Filed as 484 T39.",
        &none,
        &open
    )
    .is_some());
    // no `filed as` with a task, no account asked
    for plain in [
        "s\n\nDecisions: none",
        "s: the rest filed as noted",
        "s: filed as",
    ] {
        let got = refusal_of("fix", "461", &t05, plain, &none, &open);
        assert_eq!(got, None, "{plain}");
    }
}

// A hand-in spanning two features (462 T5,464:T5) whose `Completes: T5` accounts for its own feature's T5 alone.
// Asserts TASK_TICK_BRANCH.hand_in_accounts_for_tasks.
#[test]
fn a_spanning_hand_in_s_bare_id_accounts_for_its_own_feature_s() {
    // no open task is asked of: the refusal stands on the `Completes:` line alone
    let unasked = |_: &Task| false;
    assert!(!unasked(&("462".to_owned(), "T5".to_owned())));
    let said = refusal_of(
        M,
        "462",
        &tasks(&["T5", "464:T5"]),
        "s\n\nCompletes: T5",
        &none,
        &unasked,
    )
    .unwrap();
    assert!(said.contains("accounts for no task of 464:T5"), "{said}");
}

// A rest filed in another feature, written as `make task-add` prints it (`499 T46`) or prefixed (`499:T46`), is looked for in that
// feature's tasks.md; one open only in the hand-in's own feature is refused.
// Asserts TASK_TICK_BRANCH.hand_in_accounts_for_tasks.
#[test]
fn a_rest_filed_in_another_feature_is_read_open_in_its_tasks_md() {
    let t = l7r_os::tempdir::TempDir::new("completes-successor");
    l7r_gate_core::ci::fixtures::put(
        &t,
        "specs/open/features/497-x/tasks.md",
        "# Tasks\n\n- [ ] T51 the measure\n- [ ] T47 other\n",
    );
    l7r_gate_core::ci::fixtures::put(
        &t,
        "specs/open/features/499-y/tasks.md",
        "# Tasks\n\n- [ ] T46 the rest\n",
    );
    let t51 = tasks(&["T51"]);
    let said = |line: &str| format!("s\n\nLeaves open: T51 -> {line}");
    let (fine, refused) = (
        ["499 T46", "499:T46"].map(said),
        ["499 T47", "T46"].map(said),
    );
    let asked = |message| super::super::Asked {
        tree: &t,
        base: "",
        feature: "497",
        tasks: &t51,
        note: "",
        message,
        kind: M,
        staged: false,
    };
    for m in &fine {
        assert_eq!(super::refusal(&asked(m)), None, "{m}");
    }
    for m in &refused {
        assert!(super::refusal(&asked(m)).is_some(), "{m}");
    }
}

// A conversion that says it filed a code fault it found: its close-out ticks it, so it owes no account, bare `Leaves open:` or none.
// A fix handed in beside it still owes its own.
// Asserts TASK_TICK_BRANCH.hand_in_accounts_for_tasks.
#[test]
fn a_task_its_procedure_closes_out_owes_no_account_of_what_it_filed() {
    let t = l7r_os::tempdir::TempDir::new("completes-procedure");
    let put = |rel: &str, text: &str| l7r_gate_core::ci::fixtures::put(&t, rel, text);
    put("docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n");
    put(
        "specs/open/features/500-x/tasks.md",
        "# Tasks\n\n- [ ] T50 [procedure: conv] a\n- [ ] T51 b\n",
    );
    let refusal = |ids: &[&str], message: &str| {
        super::refusal(&super::super::Asked {
            tree: &t,
            base: "",
            feature: "500",
            tasks: &tasks(ids),
            note: "",
            message,
            kind: "fix",
            staged: false,
        })
    };
    let said = "s\n\nDecisions:\n- a code fault, filed as T47";
    assert_eq!(refusal(&["T50"], said), None);
    let bare = format!("{said}\nLeaves open: T50");
    assert_eq!(refusal(&["T50"], &bare), None);
    let why = refusal(&["T50", "T51"], said).unwrap();
    assert!(why.contains("accounts for no task of T51 -"), "{why}");
}
