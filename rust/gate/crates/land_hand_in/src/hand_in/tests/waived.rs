// A hand-in's file that the base already holds in its own form, resolved by taking the base's side whole, reads at the verified end as
// the change dropped. `RULED="<trigger>"` on the resume holds each file that the round arbiter's ruling names in its `what`, and every
// other check stands.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;

use super::super::super::tests::has;
use super::super::waived::{into_msg, names_file};
use super::super::{none as clear, run_named, Named};
use super::{commit, done, handed_out, landed, nothing_done, pool, CLONE};

// 9001 T01's hand-in at the clone's HEAD, `RULED` given as `ruled`.
fn handed(tree: &Path, ruled: &str) -> Reply {
    let args = ["T01".to_owned(), "9001".to_owned()];
    let named = Named {
        ruled,
        ..Named::default()
    };
    run_named(
        &args,
        tree,
        ("9001 T01: the work", ""),
        named,
        &CLONE,
        &clear,
    )
}

// One ruling row of `trigger`, `ruling`, its `what` saying `what`.
fn row(trigger: &str, ruling: &str, what: &str) -> String {
    let r = serde_json::json!({"trigger": trigger, "kind": "ask", "ruling": ruling, "what": what});
    format!("{r}\n")
}

// The world: the builder changes `rust/check/plan_twice.rs` and adds `rust/own.rs` while the base takes the same rule in its own form,
// and the feature's `arbiter.jsonl` in the coordinator's tree holds `rows`. The hand-in stops on the file, and the builder resolves it
// by taking the base's side whole. It gives the temp directory, the clone's root and the tree.
fn dropped_world(
    tag: &str,
    rows: &str,
) -> (
    l7r_os::tempdir::TempDir,
    std::path::PathBuf,
    std::path::PathBuf,
) {
    let (dir, root, tree) = pool(tag);
    commit(
        &root,
        "the check",
        &[("rust/check/plan_twice.rs", "fn twice() {}\n")],
    );
    handed_out(&root, &tree);
    let base = "fn twice() { repair(&words) }\n";
    commit(
        &root,
        "T520: the rule in its own form",
        &[("rust/check/plan_twice.rs", base)],
    );
    // recorded in the coordinator's tree, not yet filed onto the base
    put(&root, "specs/open/features/9001-x/arbiter.jsonl", rows);
    put(
        &tree,
        "rust/check/plan_twice.rs",
        "fn twice() { helper() }\n",
    );
    put(&tree, "rust/own.rs", "fn own() {}\n");
    nothing_done(&root, &handed(&tree, ""), 2, "STOPPED");
    put(&tree, "rust/check/plan_twice.rs", base);
    git(&tree, &["add", "--", "rust/check/plan_twice.rs"]);
    (dir, root, tree)
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.dropped_change_named.
#[test]
fn a_file_the_ruling_names_dropped_is_held_and_the_rest_handed_in() {
    let what =
        "Route (b): waives builder-done's verified-end refusal over rust/check/plan_twice.rs only.";
    let (_dir, root, tree) = dropped_world("waived-named", &row("ask:t-hand-in", "continue", what));
    // unnamed, the file at the base's text reads as the change dropped, and the refusal names the road
    let said = handed(&tree, "");
    nothing_done(
        &root,
        &said,
        1,
        "the working tree does not hold the applied commit's rust/check/plan_twice.rs",
    );
    has(&said.stderr, "RULED=\"<the ruling's trigger>\"");
    landed(&handed(&tree, "ask:t-hand-in"));
    assert_eq!(done(&root).1, "rust/own.rs");
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.dropped_change_named.
#[test]
fn a_ruling_that_does_not_hold_is_refused_with_the_stop_standing() {
    let rows = [
        row("ask:fault", "process-fault", "rust/check/plan_twice.rs"),
        row("ask:other", "accept", "waives rust/other.rs alone"),
        row("ask:bare", "continue", "waives plan_twice.rs"),
        row("ask:good", "accept", "check/plan_twice.rs"),
    ]
    .concat();
    let (_dir, root, tree) = dropped_world("waived-refused", &rows);
    for (ruled, why) in [
        ("ask:none", "RULED=ask:none: no ruling of that trigger in "),
        (
            "ask:fault",
            "its ruling is `process-fault`, which waives nothing",
        ),
        (
            "ask:other",
            "RULED=ask:other: its ruling's `what` names no file of the work",
        ),
        (
            "ask:bare",
            "RULED=ask:bare: its ruling's `what` names no file of the work",
        ),
    ] {
        nothing_done(&root, &handed(&tree, ruled), 2, why);
    }
    // a tail of two components names it
    landed(&handed(&tree, "ask:good"));
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.dropped_change_named.
#[test]
fn a_file_is_named_by_its_path_or_a_tail_of_two_components_standing_alone() {
    let file = "rust/gate/crates/checks/src/checks/spec_lint/tests.rs";
    for (what, named) in [
        (
            "over spec_lint/plan_twice.rs and spec_lint/tests.rs, which",
            true,
        ),
        (&format!("the file {file}."), true),
        ("only tests.rs", false),
        ("over my_spec_lint/tests.rs", false),
        ("over spec_lint/tests.rsx", false),
    ] {
        assert_eq!(names_file(what, file), named, "{what}");
    }
    assert!(names_file("the Makefile, then", "Makefile"));
    assert!(!names_file("the Makefiles", "Makefile"));
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.dropped_change_named.
#[test]
fn the_message_names_the_ruling_after_its_subject() {
    let line = "Handed in under the round arbiter's ask:t (RULED=): each file its ruling names held at the verified end, its change the base's already; every other check asked";
    assert_eq!(into_msg("477 T1: s", " "), "477 T1: s");
    assert_eq!(
        into_msg("477 T1: s\n", "ask:t"),
        format!("477 T1: s\n\n{line}")
    );
    assert_eq!(
        into_msg("477 T1: s\n\nDecisions: none", "ask:t"),
        format!("477 T1: s\n\n{line}\n\nDecisions: none")
    );
}
