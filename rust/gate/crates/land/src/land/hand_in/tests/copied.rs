//! RED FIRST (461 T211; the GM 2026-11-29: "measurement / review tasks should default to producing reusable metrics-gathering
//! scripts, even if those scripts are rarely used"): a hand-in that adds a `.py` or `.sh` under `docs/records/measurements/` repeating an
//! earlier record's script - its content, or its name past the `t<n>-` prefix - or named for a measure subcommand is FLAGGED, told
//! to promote the analysis to `rust/gate/crates/measure/`; the work still lands (a notice, never a refusal). 249 scripts were saved
//! under `docs/records/measurements/` in November 2026, none reused as a tool.

use l7r_gate_core::ci::fixtures::put;

use super::super::super::tests::has;
use super::super::none as clear;
use super::{commit, done, handed, landed, pool};

const EARLIER: &str = "docs/records/measurements/2026-11-28/a/t162-census.py";
const FLAG: &str = "hand-in: NOTICE (a flag, not a refusal - the work is handed in): ";

#[test]
fn a_copied_measurement_script_is_flagged_and_still_handed_in() {
    let (_dir, root, tree) = pool("hand-in-copied");
    let script = "import sys\nprint(sys.argv)\n";
    commit(&root, "an earlier record", &[(EARLIER, script)]);
    super::handed_out(&root, &tree);
    put(
        &tree,
        "docs/records/measurements/2026-11-29/b/t300-copy.py",
        script,
    );
    put(
        &tree,
        "docs/records/measurements/2026-11-29/b/t300-census.py",
        "print(1)\n",
    );
    put(
        &tree,
        super::super::copied::DISPATCH,
        "        Some(\"task-time\") => task_time::cli(rest),\n",
    );
    put(
        &tree,
        "docs/records/measurements/2026-11-29/b/t300-task-time.sh",
        "echo\n",
    );
    put(
        &tree,
        "docs/records/measurements/2026-11-29/b/t300-fresh.py",
        "print(2)\n",
    );
    put(
        &tree,
        "docs/records/measurements/2026-11-29/b/results.md",
        "| a | 1 s |\n",
    );
    let said = handed(&tree, "clone", &clear);
    landed(&said);
    has(&said.stdout, FLAG);
    has(
        &said.stdout,
        &format!("docs/records/measurements/2026-11-29/b/t300-copy.py is a copy of {EARLIER}"),
    );
    has(
        &said.stdout,
        &format!("docs/records/measurements/2026-11-29/b/t300-census.py is named as {EARLIER} is"),
    );
    has(
        &said.stdout,
        "docs/records/measurements/2026-11-29/b/t300-task-time.sh is named for the measure subcommand task-time",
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
        "docs/records/measurements/2026-11-29/b/t300-copy.py",
    );
}

#[test]
fn a_hand_in_with_no_new_script_says_nothing_of_one() {
    let (_dir, root, tree) = pool("hand-in-no-script");
    commit(&root, "an earlier record", &[(EARLIER, "print(0)\n")]);
    super::handed_out(&root, &tree);
    put(
        &tree,
        "docs/records/measurements/2026-11-29/b/results.md",
        "| a | 1 s |\n",
    );
    // a new script that repeats nothing, and an edit of an earlier script, which is no new copy
    put(
        &tree,
        "docs/records/measurements/2026-11-29/b/t301-fresh.py",
        "print(4)\n",
    );
    put(&tree, EARLIER, "print(3)\n");
    let said = handed(&tree, "clone", &clear);
    landed(&said);
    assert!(!said.stdout.contains(FLAG), "{}", said.stdout);
}
