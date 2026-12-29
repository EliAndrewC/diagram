// The project's own checks, asked by the command line as any other.

use crate::checks::cli;
use crate::checks::tests::{put, repo};

fn owned(args: &[&str]) -> Vec<String> {
    args.iter().map(|s| (*s).to_owned()).collect()
}

// Catches a check the project lists whose words, answer or record is lost on the way, and one that gave no answer taken as passed.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn a_check_the_project_lists_is_its_program_s_to_answer() {
    let dir = repo("cli-listed");
    let ask = |name: &str| cli(&owned(&[name, "-c", "echo said; exit 3"]), &dir);
    let list = l7r_project::listed::file("checks");
    put(
        &dir,
        &list,
        "weigh = \"sh\"\ntell = \"echo told\"\ngone = \"no-such-program\"\nlater = \"./later.sh\"\n",
    );
    let later = "#!/bin/sh\necho 'not built' >&2; exit 75\n";
    l7r_gate_core::write_executable(&dir.join("later.sh"), later);
    let weighed = ask("weigh");
    assert_eq!((weighed.stdout.as_str(), weighed.code), ("said\n", 3));
    let told = ask("tell");
    let words = "told -c echo said; exit 3\n";
    assert_eq!((told.stdout.as_str(), told.code), (words, 0));
    let gone = ask("gone");
    let held = gone.code == 2 && gone.stderr.contains("could not be started");
    assert!(held, "{gone:?}");
    let unbuilt = ask("later");
    let held_0 = unbuilt.code == 2 && unbuilt.stderr.contains("not built");
    assert!(held_0, "{unbuilt:?}");
    let usage = ask("other");
    let held_2 = usage.code == 2
        && usage
            .stderr
            .contains(" | weigh | tell | gone | later [args]");
    assert!(held_2, "{usage:?}");
    // the two that answered are recorded, and no other
    let runs = std::fs::read_to_string(dir.join(".git/tool-usage.jsonl")).unwrap();
    assert_eq!(runs.lines().count(), 2, "{runs}");
    let held_3 = runs.contains("\"tool\": \"check-weigh\"") && runs.contains("\"refused\"");
    assert!(held_3 && runs.contains("\"check-tell\""), "{runs}");
    put(&dir, &list, "weigh = 3\n");
    let broken = ask("weigh");
    let held_4 = broken.code == 2 && broken.stderr.contains("cannot be read");
    assert!(held_4, "{broken:?}");
}

// Catches one of this project's own checks gone from its list, which `make quick` and the push ask by `l7r-gate check <name>`.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn this_project_s_checks_are_listed() {
    let top = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let usage = cli(&[], &top).stderr;
    assert!(usage.ends_with(" | claims-rekey | entry-headings | partial-citations | question-size | research-pointers | spec-rows | tree-scans [args]\n"), "{usage}");
}
