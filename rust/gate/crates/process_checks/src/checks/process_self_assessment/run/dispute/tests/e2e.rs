// The dispute's one test kept on a repository on disk, by the real `git` and `make` (491 plan D4): the Makefile's recipes ask git from a
// shell, which no answer given in this process reaches.

use std::path::Path;

use super::{closed_in, has, lines, to_cap, ITEM, RUN, TRIGGER};
use crate::checks::tests::{put, repo};

// The env var that makes [`the_gate_s_arbiter_command_line_as_the_make_recipe_runs_it`] the gate binary: the recipe's command line,
// its words one a line.
const SHIM: &str = "KARO_DISPUTE_TEST_SHIM_ARGS";

// The gate binary as the real `make self-assessment-dispute`, `make arbiter-ask` and `make arbiter-ruled` recipes run it: this test
// binary, asked for this test alone with [`SHIM`] set by the stub `scripts/gates/karo-gate.sh`, runs `karo-gate check
// process-self-assessment ...` (this crate's check) or `karo-gate arbiter ...` (the arbiter crate's) in its working directory, its
// stdout to fd 3 (the stub sends the harness's own lines to stderr), and exits with its code; any other command (the Makefile's goal
// logging) does nothing. Run as a test of the suite, with no [`SHIM`], it does nothing.
#[test]
fn the_gate_s_arbiter_command_line_as_the_make_recipe_runs_it() {
    let Ok(words) = std::env::var(SHIM) else {
        return;
    };
    // the child stands in for the program, so it reads the environment it was given
    karo_text::env::started();
    let args: Vec<String> = words.lines().map(str::to_owned).collect();
    let said = match args.first().map(String::as_str) {
        Some("arbiter") => karo_gate_arbiter::arbiter::cli(&args[1..]),
        // the recipes ask `check process-self-assessment` alone, this crate's own check
        Some("check") if args.get(1).is_some_and(|a| a == "process-self-assessment") => {
            let o = crate::checks::process_self_assessment::cli(&args[2..]);
            karo_gate_core::Reply {
                stdout: o.stdout,
                stderr: o.stderr,
                code: o.code,
            }
        }
        _ => std::process::exit(0),
    };
    let mut out = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/fd/3")
        .unwrap();
    std::io::Write::write_all(&mut out, said.stdout.as_bytes()).unwrap();
    eprint!("{}", said.stderr);
    std::process::exit(said.code);
}

// A run at the cap in a repository holding the real Makefile, a stub gate running
// [`the_gate_s_arbiter_command_line_as_the_make_recipe_runs_it`], and feature 999 active.
fn real_arbiter(tag: &str) -> karo_os::tempdir::TempDir {
    let root = to_cap(closed_in(repo(tag)));
    let tree = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    karo_text::makefile::copy(&tree, &root);
    put(
        &root,
        ".tooling/feature.json",
        r#"{"feature_directory": "specs/open/features/999-some-feature"}"#,
    );
    put(
        &root,
        "specs/open/features/999-some-feature/spec.md",
        "# a feature\n",
    );
    let stub = root.join("scripts/gates/karo-gate.sh");
    // the feature pointers a session exports are emptied, so the ask is filed in the fixture's active feature alone
    put(
        &root,
        "scripts/gates/karo-gate.sh",
        &format!(
            "#!/bin/sh\nKARO_FEATURE_DIRECTORY= SPECIFY_FEATURE= {SHIM}=\"$(printf '%s\\n' \"$@\")\" exec '{}' --exact \
             checks::process_self_assessment::run::dispute::tests::e2e::the_gate_s_arbiter_command_line_as_the_make_recipe_runs_it \
             --nocapture --test-threads=1 3>&1 >&2\n",
            std::env::current_exe().unwrap().display()
        ),
    );
    std::fs::set_permissions(&stub, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    root
}

// `make <args>` run in `root` as a session runs it: its exit's success, its stdout, and stdout and stderr together.
fn make(root: &Path, args: &[&str]) -> (bool, String, String) {
    let ran = std::process::Command::new("make")
        .arg("-C")
        .arg(root)
        .arg("--no-print-directory")
        .args(args)
        .env_remove("MAKEFLAGS")
        .env_remove("MFLAGS")
        .env_remove("MAKELEVEL")
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&ran.stdout).into_owned();
    let both = out.clone() + &String::from_utf8_lossy(&ran.stderr);
    (ran.status.success(), out, both)
}

// A dispute past the cap asked through the REAL recipes end to end - `make self-assessment-dispute`, whose ask runs the real `make
// arbiter-ask` (its `--check-ask`, the ask filed in the active feature, the bundle built), not a stand-in; the question reaches the
// bundle as written, a `$` in an answer's why whole; and the ruling recorded through the real `make arbiter-ruled` is the one the
// dispute reads back.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.assessment_dispute_capped.
#[test]
fn a_dispute_past_the_cap_is_asked_through_the_real_make_arbiter_ask_and_its_real_ruling_read_back()
{
    let root = real_arbiter("psd-real-ask");
    let dispute = [
        "self-assessment-dispute",
        "IDENT=SOME_RULE",
        "ITEM=ten minutes",
    ];
    let (ok, asked, said) = make(&root, &dispute);
    assert!(ok, "{said}");
    has(&asked, &format!("arbiter-ask: {TRIGGER} recorded"));
    has(
        &asked,
        "arbiter-bundle: dispatch `round-arbiter` on that MANIFEST",
    );
    has(&asked, "run this again once it has ruled");
    let manifest = asked.lines().find(|l| l.ends_with("MANIFEST.md"));
    assert!(manifest.is_some(), "{asked}");
    let manifest = manifest.unwrap();
    let bundle = std::fs::read_to_string(manifest).unwrap();
    for needle in [
        TRIGGER,
        ITEM,
        "continue: the assessor's NOT MET stands",
        "round 2: 9 minutes, costs $(nothing))",
        &format!("{RUN}/figures.md"),
    ] {
        has(&bundle, needle);
    }
    let doubled = bundle.contains("$$");
    assert!(!doubled, "{bundle}");
    let owed = karo_check_rounds::checks::arbiter::owed(&root);
    assert!(owed.contains_key(TRIGGER), "{owed:?}");
    assert_eq!(lines(&root).pop().unwrap()["kind"], "asked");
    put(
        &root,
        "ruling.json",
        r#"{"ruling": "continue", "why": "figures.md measures 14 minutes", "what": "the assessor's verdict stands"}"#,
    );
    let trigger = format!("TRIGGER={TRIGGER}");
    let (ok, _, said) = make(
        &root,
        &[
            "arbiter-ruled",
            &trigger,
            "FILE=ruling.json",
            "AS=round-arbiter",
        ],
    );
    assert!(ok, "{said}");
    has(&said, &format!("arbiter-ruled: {TRIGGER} - continue"));
    let (ok, read, said) = make(&root, &dispute);
    assert!(ok, "{said}");
    has(&read, "ruled continue: the assessor's NOT MET stands");
    let last = lines(&root).pop().unwrap();
    assert_eq!(last["kind"], "ruled");
    assert_eq!(last["stands"], "NOT MET");
    assert_eq!(last["why"], "figures.md measures 14 minutes");
}
