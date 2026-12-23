use super::cli;
use std::os::unix::ffi::OsStringExt as _;
use std::path::Path;

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn it_says_its_version_and_refuses_what_it_does_not_know() {
    assert_eq!(cli(&words(&["--version"])).stdout, "l7r-gate 0.1.0\n");
    let unknown = cli(&words(&["no-such-verb"]));
    assert_eq!(unknown.code, 2);
    assert!(unknown
        .stderr
        .contains("l7r-gate: no subcommand no-such-verb"));
    assert!(cli(&[]).stderr.contains("(none given)"));
    // every door left with its last caller: `owed-door` with `entry_owed.py` (feature 449 T149), the checks and claims doors with
    // `review_snapshot.py` and `impl_check.py` (feature 449 T132)
    for gone in ["owed-door", "checks-door", "claims-door"] {
        assert_eq!(cli(&words(&[gone])).code, 2, "{gone}");
    }
    let bad = vec![std::ffi::OsString::from_vec(vec![0xff])];
    assert_eq!(super::cli_os(&bad).code, 101);
}

// 499 T38: `l7r-gate` answers every area's verbs - one of each program, each reaching its own command - and the lane's.
#[test]
fn every_area_s_verbs_are_answered_here() {
    assert_eq!(cli(&words(&["check"])).code, 2);
    assert_eq!(cli(&words(&["reviews"])).code, 2);
    assert_ne!(cli(&words(&["measure", "--no-such-word"])).code, 0);
    assert_eq!(cli(&words(&["escape"])).code, 2);
    assert_eq!(cli(&words(&["tick"])).code, 2);
    assert_eq!(cli(&words(&["task-add"])).code, 2);
    // 477 T115: `builder-next` asks the lane's close first, then the task crate's verb - outside a repository both answer from there
    let root = l7r_base::tempdir::TempDir::new("gate-builder-next");
    let lane = l7r_gate_program_lane::InProcess {
        exe: l7r_gate_program_lane::exe(),
    };
    let next = l7r_gate_program_task::dispatch_with(&words(&["builder-next"]), &lane, root.path())
        .unwrap();
    assert_eq!(
        next.code,
        l7r_gate_task::cli("builder-next", &[], root.path()).code
    );
}

// The lane (feature 461 T11): `lane status` reads the clone's lane from the working directory and ends 0; a verb it lacks is
// refused with its usage.
#[test]
fn the_lane_is_a_subcommand() {
    let status = cli(&words(&["lane", "status"]));
    assert_eq!(status.code, 0, "{}", status.stderr);
    // its `lane: ` line, after any line put ahead of it (477 T626: an open detection task's `detection:` line comes first)
    assert!(status.stdout.lines().any(|l| l.starts_with("lane: ")));
    assert_eq!(cli(&words(&["lane"])).code, 2);
    // a hand-in refused for its usage starts no runner (feature 461 T12): it passes through `land`'s own reply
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

// 499 T38: the launcher's `gate_program` hands each verb to the program that answers it - each arm's verbs are that program's
// `VERBS`, word for word, and no verb is two programs'.
#[test]
fn the_launcher_hands_each_verb_to_its_program() {
    let script = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/gates/l7r-gate.sh"),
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
        ("rest", l7r_gate_program_rest::VERBS),
        ("checks", l7r_gate_program_checks::VERBS),
        ("measure", l7r_gate_program_measure::VERBS),
        ("reviews", l7r_gate_program_reviews::VERBS),
        ("task", l7r_gate_program_task::VERBS),
        ("land", l7r_gate_program_land::VERBS),
        ("lane", l7r_gate_program_lane::VERBS),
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

// 502 T64: a program that asks another area's verb names the area (`l7r_gate_core::program`): each name is that program's, and the
// verbs asked through it are its own.
#[test]
fn each_area_asked_of_another_program_answers_the_verbs_asked() {
    use l7r_gate_core::program::{LAND, MEASURE};
    assert_eq!(l7r_gate_program_land::NAME, format!("l7r-gate-{LAND}"));
    assert_eq!(
        l7r_gate_program_measure::NAME,
        format!("l7r-gate-{MEASURE}")
    );
    for verb in ["land", "backup-push"] {
        assert!(l7r_gate_program_land::VERBS.contains(&verb), "{verb}");
    }
    assert!(l7r_gate_program_measure::VERBS.contains(&"measure"));
}
