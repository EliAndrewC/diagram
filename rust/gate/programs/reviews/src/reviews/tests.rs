// The command line reaches each tool. Catches a verb whose arm is lost or answers with another tool's words, and one the usage line
// forgets.

use super::cli;

fn run(a: &[&str]) -> l7r_gate_core::Reply {
    cli(&a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>())
}

// Each verb with a line it refuses, the exit it refuses with, and words only that tool says.
const REFUSED: &[(&[&str], i32, &str)] = &[
    (&["owed", "--nope"], 2, "reviews owed"),
    (&["deferred", "--nope"], 2, "deferred"),
    (&["discharge", "--nope"], 2, "discharge"),
    (&["prereq", "--nope"], 2, "prereq"),
    (&["checkpoint", "--nope"], 2, "checkpoint"),
    (&["snapshot", "--nope"], 2, "snapshot"),
    (&["census", "--nope"], 2, "reviews census"),
    (&["calibration", "--nope"], 2, "reviews calibration"),
    (&["agent-sync", "--nope"], 2, "reviews agent-sync"),
    (&["ledger-lint", "/no/such"], 1, "reviews ledger-lint"),
    (&["ledger-rows", "/no/such"], 1, "reviews ledger-rows"),
    (&["review-cost", "--nope"], 2, "reviews review-cost"),
    (&["ledger-owed", "--nope"], 2, "ledger-owed"),
    (&["ledger-passes", "extra"], 2, "ledger-passes"),
    (&["wait-reply"], 2, "reviews wait-reply"),
    (
        &["coverage-bundle", "--ids", "RN-none"],
        1,
        "coverage-bundle",
    ),
    (&["coverage-checked"], 2, "coverage-checked"),
    (&["note-mark"], 2, "make note-mark"),
    (&["note-marks", "--nope"], 2, "make note-marks"),
];

#[test]
fn every_verb_the_usage_names_reaches_its_own_tool() {
    let _none = l7r_gate_core::ci::fixtures::no_repo("program-verbs");
    let usage = run(&["nope"]);
    assert_eq!((usage.code, usage.stdout.as_str()), (2, ""));
    assert_eq!(run(&[]), usage);
    let verbs = usage
        .stderr
        .strip_prefix("usage: l7r-gate reviews ")
        .and_then(|t| t.strip_suffix(" ...\n"))
        .unwrap();
    let asked: Vec<&str> = REFUSED.iter().map(|(line, ..)| line[0]).collect();
    assert_eq!(verbs.split('|').collect::<Vec<_>>(), asked);
    for (line, code, own) in REFUSED {
        let r = run(line);
        let its_own = r.code == *code && r.stderr.contains(own) && r.stderr != usage.stderr;
        assert!(its_own, "{line:?}: {r:?}");
    }
}
