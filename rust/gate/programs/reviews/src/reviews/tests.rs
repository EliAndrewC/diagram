// The command line reaches each tool. Catches a verb whose arm is lost or answers with another tool's words, and one the usage line
// forgets.

use std::path::Path;

use super::{cli, the_projects};

fn run(a: &[&str]) -> l7r_gate_core::Reply {
    cli(&a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>())
}

// Each verb with a line it refuses, the exit it refuses with, and words only that tool says.
const REFUSED: &[(&[&str], i32, &str)] = &[
    (&["checkpoint", "--nope"], 2, "checkpoint"),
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

// Catches a project's verb whose words, folder's top or answer are lost on the way, and one whose program did not run taken as no review owed.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn a_verb_the_project_lists_is_its_program_s_to_answer() {
    let dir = l7r_os::tempdir::TempDir::new("reviews-listed");
    let ask = |verb: &str| the_projects(dir.path(), Some(verb), &["-c".into(), "exit 3".into()]);
    let list = dir.path().join(l7r_project::listed::file("reviews"));
    std::fs::create_dir_all(list.parent().unwrap()).unwrap();
    std::fs::write(
        &list,
        "weigh = \"sh\"\ntell = \"echo told\"\ngone = \"no-such-program\"\nwarn = \"./warn.sh\"\n",
    )
    .unwrap();
    let warn = "#!/bin/sh\nprintf 'one\\ntwo\\n' >&2; exit 4\n";
    l7r_gate_core::write_executable(&dir.path().join("warn.sh"), warn);
    assert_eq!(ask("weigh").code, 3);
    let told = ask("tell");
    assert_eq!((told.stdout.as_str(), told.code), ("told -c exit 3\n", 0));
    let warned = ask("warn");
    assert_eq!((warned.stderr.as_str(), warned.code), ("one\ntwo\n", 4));
    let gone = ask("gone");
    let held = gone.code == 2 && gone.stderr.contains("could not be started");
    assert!(held, "{gone:?}");
    let usage = the_projects(dir.path(), None, &[]).stderr;
    let held_2 = usage.ends_with("|note-marks|weigh|tell|gone|warn ...\n");
    assert!(held_2, "{usage}");
    std::fs::write(&list, "weigh = 3\n").unwrap();
    let broken = ask("weigh");
    let held_3 = broken.code == 2 && broken.stderr.contains("cannot be read");
    assert!(held_3, "{broken:?}");
}

// Catches one of this project's own reviews gone from its list, which every caller asks by `l7r-gate reviews <verb>`.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn this_project_s_reviews_are_listed() {
    let top = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let usage = the_projects(&top, None, &[]).stderr;
    let held = usage.ends_with("|owed|deferred|discharge|prereq|snapshot ...\n");
    assert!(held, "{usage}");
}
