//! 477 T477, red first: a run-list task the lane's runner was refused (a `run-refused` move under the standing list) and left off
//! the next list was never briefed again - 477 T450, refused at 07:42:51Z for memory under the list of 04:52:52Z, was in none of the
//! lists set at 09:02:53Z or 10:51:24Z, and nothing said so. Now a list set over one carries each of the standing list's refused
//! tasks still open onto its end, said; one ticked since, one refused under another list, or one the new list names stays as it is,
//! and a list set again without a carried task drops it (its refusal was under the list before).

use std::fmt::Write as _;

use l7r_gate_core::ci::fixtures::put;
use l7r_shared::pool_hold;

use super::super::{run, Words};
use crate::builder_tree::tests::{common_of, layout_world};

fn words(tasks: &str) -> Words {
    Words {
        tasks: tasks.to_owned(),
        ..Words::default()
    }
}

/// The lane's log holding a `run-refused` move for each `(task, run)`.
fn refused(common: &std::path::Path, moves: &[(&str, &str)]) {
    let lines = moves
        .iter()
        .fold(String::new(), |mut out, (task, run)| {
            let _ = writeln!(out, "{{\"utc\": \"2026-12-13T07:42:51Z\", \"event\": \"move\", \"move\": \"run-refused\", \"task\": \"{task}\", \"run\": \"{run}\", \"said\": \"refused: memory\", \"heads\": \"a b\"}}");
            out
        });
    put(common, "l7r-lane/lane.jsonl", &lines);
}

#[test]
fn a_new_list_carries_the_standing_list_s_refused_open_tasks() {
    let (_dir, root) = layout_world("pool-run-carried");
    let common = common_of(&root);
    let a = "2026-12-13T04:52:52Z";
    assert_eq!(
        run(&root, &words("9001 T01 9001 T02:1 9001 T03"), a).code,
        0
    );
    // T02 refused under the list standing; T09 (ticked, off the list) too; T01 refused under another list; T03 refused and named again
    refused(
        &common,
        &[
            ("9001 T02", a),
            ("9001 T09", a),
            ("9001 T01", "2026-12-12T00:00:00Z"),
            ("9001 T03", a),
        ],
    );
    let b = "2026-12-13T09:02:53Z";
    let set = run(&root, &words("9001 T03"), b);
    assert_eq!(set.code, 0, "{}{}", set.stdout, set.stderr);
    let r = pool_hold::run::read(&common).unwrap();
    assert_eq!(r.tasks, ["9001 T03", "9001 T02"]);
    // the carried task keeps the depth it stood with
    assert_eq!(r.depth["9001 T02"], 1);
    assert!(
        set.stdout.contains("pool-run: 9001 T02 carried onto the list's end - the runner's brief of it was refused under the list since 2026-12-13T04:52:52Z and its box is open; a list set again without it drops it\n"),
        "{}",
        set.stdout
    );
    // set again without it: its refusal was under the list before, so it is dropped
    let c = "2026-12-13T10:51:24Z";
    let again = run(&root, &words("9001 T03"), c);
    assert_eq!(again.code, 0, "{}{}", again.stdout, again.stderr);
    assert_eq!(pool_hold::run::read(&common).unwrap().tasks, ["9001 T03"]);
    assert!(!again.stdout.contains("carried"), "{}", again.stdout);
}
