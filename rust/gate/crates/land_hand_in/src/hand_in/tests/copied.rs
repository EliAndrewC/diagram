// A hand-in that adds a `.py` or `.sh` to a saved measurement repeating an earlier record's script (its content, or its
// name past the `t<n>-` prefix), or named for a measure subcommand, is flagged and told to promote the analysis to
// `rust/gate/crates/measure/`, since scripts saved beside their records are otherwise written again and never reused. The work
// still lands: it is a notice, never a refusal.

use karo_gate_core::ci::fixtures::put;

use super::super::super::tests::has;
use super::super::copied::notice;
use super::super::none as clear;
use super::{commit, done, handed_at_head, landed, pool};

const EARLIER: &str = "specs/closed/features/300-x/measurements/2026-11-28/a/t162-census.py";
const FLAG: &str = "hand-in: NOTICE (a flag, not a refusal - the work is handed in): ";

#[test]
fn a_copied_measurement_script_is_flagged_and_still_handed_in() {
    let (_dir, root, tree) = pool("hand-in-copied");
    let script = "import sys\nprint(sys.argv)\n";
    commit(&root, "an earlier record", &[(EARLIER, script)]);
    super::handed_out(&root, &tree);
    put(
        &tree,
        "docs/process/NO_POLLING/measurements/2026-11-29/b/t300-copy.py",
        script,
    );
    put(
        &tree,
        "docs/process/NO_POLLING/measurements/2026-11-29/b/t300-census.py",
        "print(1)\n",
    );
    put(
        &tree,
        super::super::copied::DISPATCH,
        "        Some(\"task-time\") => task_time::cli(rest),\n",
    );
    put(
        &tree,
        "docs/process/NO_POLLING/measurements/2026-11-29/b/t300-task-time.sh",
        "echo\n",
    );
    put(
        &tree,
        "docs/process/NO_POLLING/measurements/2026-11-29/b/t300-fresh.py",
        "print(2)\n",
    );
    put(
        &tree,
        "docs/process/NO_POLLING/measurements/2026-11-29/b/results.md",
        "| a | 1 s |\n",
    );
    let said = handed_at_head(&tree, &clear);
    landed(&said);
    has(&said.stdout, FLAG);
    has(
        &said.stdout,
        &format!(
            "docs/process/NO_POLLING/measurements/2026-11-29/b/t300-copy.py is a copy of {EARLIER}"
        ),
    );
    has(
        &said.stdout,
        &format!("docs/process/NO_POLLING/measurements/2026-11-29/b/t300-census.py is named as {EARLIER} is"),
    );
    has(
        &said.stdout,
        "docs/process/NO_POLLING/measurements/2026-11-29/b/t300-task-time.sh is named for the measure subcommand task-time",
    );
    has(
        &said.stdout,
        "promote the analysis to rust/gate/crates/measure/",
    );
    assert!(!said.stdout.contains("t300-fresh.py"), "{}", said.stdout);
    assert!(!said.stdout.contains("results.md is"), "{}", said.stdout);
    // the work handed in whole, the flagged scripts with it
    has(
        &done(&root).1,
        "docs/process/NO_POLLING/measurements/2026-11-29/b/t300-copy.py",
    );
}

#[test]
fn a_hand_in_with_no_new_script_says_nothing_of_one() {
    let (_dir, root, tree) = pool("hand-in-no-script");
    commit(&root, "an earlier record", &[(EARLIER, "print(0)\n")]);
    super::handed_out(&root, &tree);
    put(
        &tree,
        "docs/process/NO_POLLING/measurements/2026-11-29/b/results.md",
        "| a | 1 s |\n",
    );
    // a new script that repeats nothing, and an edit of an earlier script, whose feature's folder this hand-in moves too: no new copy
    put(
        &tree,
        "docs/process/NO_POLLING/measurements/2026-11-29/b/t301-fresh.py",
        "print(4)\n",
    );
    put(&tree, EARLIER, "print(3)\n");
    commit(&tree, "9001 T01: the work", &[]);
    assert_eq!(notice(&tree, "HEAD^", "HEAD"), "");
}
