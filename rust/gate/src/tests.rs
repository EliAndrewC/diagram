use super::cli;
use std::os::unix::ffi::OsStringExt as _;
use std::path::Path;

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn it_says_its_version_and_refuses_what_it_does_not_know() {
    let _none = karo_gate_core::ci::fixtures::no_repo("program-verbs");
    assert_eq!(cli(&words(&["--version"])).stdout, "karo-gate 0.1.0\n");
    let unknown = cli(&words(&["no-such-verb"]));
    assert_eq!(unknown.code, 2);
    assert!(unknown
        .stderr
        .contains("karo-gate: no subcommand no-such-verb"));
    assert!(cli(&[]).stderr.contains("(none given)"));
    // names that are no verb are refused, so a caller that still uses one fails and does not pass
    for gone in ["owed-door", "checks-door", "claims-door"] {
        assert_eq!(cli(&words(&[gone])).code, 2, "{gone}");
    }
    let bad = vec![std::ffi::OsString::from_vec(vec![0xff])];
    assert_eq!(super::cli_os(&bad).code, 101);
}

// `karo-gate` answers every area's verbs - one of each program, each reaching its own command - and the lane's.
// Asserts CRATE_SPLIT_BY_ITS_USERS.program_per_area.
#[test]
fn every_area_s_verbs_are_answered_here() {
    let _none = karo_gate_core::ci::fixtures::no_repo("program-verbs");
    assert_eq!(cli(&words(&["check"])).code, 2);
    assert_eq!(cli(&words(&["reviews"])).code, 2);
    assert_ne!(cli(&words(&["measure", "--no-such-word"])).code, 0);
    assert_eq!(cli(&words(&["escape"])).code, 2);
    assert_eq!(cli(&words(&["tick"])).code, 2);
    assert_eq!(cli(&words(&["task-add"])).code, 2);
    // `builder-next` asks the lane's close first, then the task crate's verb: outside a repository both answer alike
    let root = karo_os::tempdir::TempDir::new("gate-builder-next");
    let lane = karo_gate_program_lane::InProcess {
        exe: karo_gate_program_lane::exe(),
    };
    let next = karo_gate_program_task::dispatch_with(&words(&["builder-next"]), &lane, root.path())
        .unwrap();
    assert_eq!(
        next.code,
        karo_gate_task::cli("builder-next", &[], root.path()).code
    );
}

// `lane status` reaches the lane, which asks for the repository of the working directory (its `lane: ` line on one: the lane crate's own
// tests); a verb the lane lacks is refused with its usage.
// Asserts CRATE_SPLIT_BY_ITS_USERS.program_per_area.
#[test]
fn the_lane_is_a_subcommand() {
    let _none = karo_gate_core::ci::fixtures::no_repo("program-verbs");
    let status = cli(&words(&["lane", "status"]));
    assert_eq!(status.code, 1);
    assert!(status.stderr.ends_with(" is in no git repository\n"));
    assert_eq!(cli(&words(&["lane"])).code, 2);
    // a hand-in refused for its usage starts no runner: it passes through `land`'s own reply
    let hand_in = cli(&words(&["land", "--hand-in"]));
    assert_eq!(hand_in.code, 2);
    assert!(!hand_in.stdout.contains("the runner"));
    // the runner's own verb on a directory that is none: an error, nothing created
    let nowhere = "/no/such/lane-dir-499";
    let work = cli(&words(&["lane", "--work", &format!("{nowhere}/.git")]));
    assert_eq!(work.code, 1);
    assert!(!Path::new(nowhere).exists());
    assert_eq!(cli(&words(&["lane-step"])).code, 2);
}

// The launcher's `gate_program` hands each verb to the program that answers it: each arm's verbs are that program's `VERBS`, word for
// word, and no verb is two programs'.
// Asserts CRATE_SPLIT_BY_ITS_USERS.program_per_area.
#[test]
fn the_launcher_hands_each_verb_to_its_program() {
    let script = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/gates/karo-gate.sh"),
    )
    .unwrap();
    let arm = |area: &str| -> Vec<String> {
        let tail = format!(") GATE_AREA={area} ;;");
        let mut out: Vec<String> = script
            .lines()
            .filter_map(|l| l.trim().strip_suffix(tail.as_str()))
            .flat_map(|l| l.split('|').map(str::to_owned).collect::<Vec<_>>())
            .collect();
        out.sort();
        out
    };
    let sorted = |v: &[&str]| {
        let mut v: Vec<String> = v.iter().map(|s| (*s).to_owned()).collect();
        v.sort();
        v
    };
    let programs: [(&str, &[&str]); 7] = [
        ("rest", karo_gate_program_rest::VERBS),
        ("checks", karo_gate_program_checks::VERBS),
        ("measure", karo_gate_program_measure::VERBS),
        ("reviews", karo_gate_program_reviews::VERBS),
        ("task", karo_gate_program_task::VERBS),
        ("land", karo_gate_program_land::VERBS),
        ("lane", karo_gate_program_lane::VERBS),
    ];
    let mut all = Vec::new();
    for (area, verbs) in programs {
        assert_eq!(arm(area), sorted(verbs), "{area}");
        all.extend_from_slice(verbs);
    }
    let n = all.len();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), n, "a verb in two programs");
}

// A program that asks another area's verb names the area (`karo_gate_core::program`): each name is that program's, and the verbs asked
// through it are its own.
// Asserts CRATE_SPLIT_BY_ITS_USERS.program_per_area.
#[test]
fn each_area_asked_of_another_program_answers_the_verbs_asked() {
    let _none = karo_gate_core::ci::fixtures::no_repo("program-verbs");
    use karo_gate_core::program::{LAND, MEASURE};
    assert_eq!(karo_gate_program_land::NAME, format!("karo-gate-{LAND}"));
    assert_eq!(
        karo_gate_program_measure::NAME,
        format!("karo-gate-{MEASURE}")
    );
    for verb in ["land", "backup-push"] {
        assert!(karo_gate_program_land::VERBS.contains(&verb), "{verb}");
    }
    assert!(karo_gate_program_measure::VERBS.contains(&"measure"));
}

mod operations;
