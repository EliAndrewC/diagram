// A filing put off through `make owe`, on three owes the coordinator wrote and the shapes beside them.

use std::path::{Path, PathBuf};

use crate::guards::escalation_hooks::owed::{cli_held, list};
use l7r_base::state::field;

fn world(tag: &str) -> l7r_base::tempdir::Held<PathBuf> {
    l7r_base::log::quiet();
    let d = l7r_base::tempdir::TempDir::new(&format!("guard-owed-filing-{tag}"));
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let held = d.canonicalize().unwrap();
    d.hold(held)
}

// `make owe WHAT=<what> NOTE=<note> WHEN=<when> FILING_WAITS_OK=<why>`: what it said, and its exit code.
fn owe(d: &Path, what: &str, note: &str, when: &str, why: &str) -> (String, i32) {
    let at = d.to_string_lossy();
    let words = ["owe", &at, note, when, what, why];
    let r = cli_held(&words.map(str::to_owned), &|| ()).unwrap();
    (r.stdout + &r.stderr, r.code)
}

// The three owes as the coordinator wrote them: WHAT, NOTE, WHEN, and the command each put off.
const OWES: [(&str, &str, &str, &str); 3] = [
    (
        "with no promotion check running: (1) make task-add F=494 KIND=mechanism/tooling TITLE=\"$(cat /j/audit-filing-task.txt)\"; (2) make queue-add F=496 T=T21 KIND=fix WAITS=494:T39,494:T40 (its line names an entry the feature never had), file it, then lift 496 T21's pool-hold once 494 T40 is in",
        "check-3196 was running at 01:45Z; 496 T21 was handed out against T40 for want of the entry",
        "2026-12-19T02:05",
        "\n  make task-add F=494 KIND=mechanism/tooling TITLE=\"$(cat /j/audit-filing-task.txt)\"\n",
    ),
    (
        "with no promotion check running: make task-add F=494 KIND=mechanism/tooling TITLE=\"$(cat /j/run-hold-task.txt)\"",
        "the runner resumed 496 T21 past its hold",
        "2026-12-19T02:05",
        "\n  make task-add F=494 KIND=mechanism/tooling TITLE=\"$(cat /j/run-hold-task.txt)\"\n",
    ),
    (
        "with no promotion check running: make task-add F=494 KIND=mechanism/tooling for each of audit-filing-task.txt and queued-count-task.txt in /j/ (TITLE from the file); lift 496 T21's pool-hold once 494 T40 is in",
        "check-3197 was running at 01:57Z; queue-add refuses a cross-feature wait",
        "2026-12-19T02:10",
        "\n  make task-add F=494 KIND=mechanism/tooling\n",
    ),
];

// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn the_three_filings_put_off_on_2026_12_19_are_refused_with_the_command_to_run() {
    let d = world("three");
    for (what, note, when, command) in OWES {
        let (said, code) = owe(&d, what, note, when, "");
        assert_eq!(code, 2, "{said}");
        assert!(said.contains(command), "{command}: {said}");
        assert!(said.contains("FILING_WAITS_OK="), "{said}");
    }
    assert!(list(&d).is_empty());
}

// Each command is named once, whichever of WHAT and NOTE holds it, its make's options dropped.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn a_filing_is_read_in_either_text() {
    let d = world("either");
    for (what, note, command) in [
        (
            "make file-staged COMMITTED=1 for my commit, once check-3186 has ended",
            "held",
            "make file-staged COMMITTED=1",
        ),
        (
            "file my commit",
            "make lane; make file-staged COMMITTED=1",
            "make file-staged COMMITTED=1",
        ),
        (
            "",
            "make -s -C /d/coordinator tick F=490 T=T53 NOTE='built'",
            "make tick F=490 T=T53 NOTE='built'",
        ),
        (
            "make task-add F=494; make task-add F=494",
            "",
            "make task-add F=494",
        ),
    ] {
        let (said, code) = owe(&d, what, note, "2026-12-20", "");
        assert_eq!(code, 2, "{said}");
        let named = said.matches(&format!("\n  {command}\n")).count();
        assert_eq!(named, 1, "{said}");
    }
}

// What is no filing is owed: a later step, another target, a filing's outcome, a landing's tick on its condition.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn what_truly_waits_is_owed() {
    let d = world("waits");
    for what in [
        "lift 496 T21's pool-hold once 494 T40 is in",
        "make pool-run TASKS=\"494 T1\"",
        "see why make task-add's id was taken twice",
        "make tick-report F=494",
    ] {
        let (said, code) = owe(&d, what, "", "2026-12-20", "");
        assert_eq!(code, 0, "{what}: {said}");
    }
    l7r_base::env::set("L7R_WAIT_FOR_POLL_S", "1");
    l7r_base::env::set("L7R_WAIT_FOR_CEILING_S", "1");
    let tick = "make tick F=490 T=T53";
    let (said, code) = owe(&d, tick, "", "landed:490 T51", "");
    assert_eq!(code, 1, "{said}");
    let owed = format!("owed #5: {tick} (when:");
    assert!(said.starts_with(&owed), "{said}");
    // a landing in words is sent to its condition, which the tick then takes
    let (said, code) = owe(&d, tick, "built in it", "490 T51 landed", "");
    assert_eq!(code, 2, "{said}");
    let again = format!("NOTE=\"{tick} - built in it\" WHEN=\"landed:490 T51\"");
    assert!(said.contains(&again), "{said}");
    // a filing beside the tick waits on no landing
    let both = format!("{tick}, then make task-add F=490");
    let (said, code) = owe(&d, &both, "", "landed:490 T51", "");
    assert_eq!(code, 2, "{said}");
    assert!(said.contains("\n  make task-add F=490\n"), "{said}");
    // a dated tick is told the condition that would hold it
    let (said, _) = owe(&d, tick, "", "2026-12-20", "");
    assert!(said.contains("WHEN=\"landed:<F> T<n>\""), "{said}");
}

// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn the_escape_takes_a_reason_of_two_words() {
    let d = world("escape");
    let what = "make task-add F=494";
    let (said, code) = owe(&d, what, "", "2026-12-20", "later");
    assert_eq!(code, 2, "{said}");
    assert!(said.contains("FILING_WAITS_OK"), "{said}");
    let (said, code) = owe(&d, what, "", "2026-12-20", "its title waits on the GM");
    assert_eq!(code, 0, "{said}");
    assert_eq!(list(&d).len(), 1);
}

// The item keeps WHAT= beside its note: an item holding its note alone does not say what is owed.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn what_is_owed_is_kept_with_its_note() {
    let d = world("what");
    let kept = |i: usize| field(&list(&d)[i], "note").to_owned();
    owe(&d, "lift the hold", "T40 is in", "2026-12-20", "");
    owe(&d, "lift the hold", "", "2026-12-20", "");
    assert_eq!(kept(0), "lift the hold - T40 is in");
    assert_eq!(kept(1), "lift the hold");
}

// Each branch of each pattern still matches through its word check.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn each_branch_of_a_filing_passes_its_word_check() {
    use crate::guards::escalation_hooks::builds::matched;
    matched(
        &super::FILING,
        &[
            "make task-add",
            "make -C x tick T=\"T5\"",
            "make file-staged",
        ],
    );
}
