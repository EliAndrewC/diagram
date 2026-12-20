// THE FIX-UP'S CHECKS IN THE ORDER THAT FAILS FASTEST (468 T230): lane-217's fix-up (r261, 2026-12-05) ran `make crate-checks` 11.7
// min - coverage green - then failed on rustfmt alone and ran it again; across the day's 11 fix-ups the reruns came from rustfmt,
// clippy or a new test, never from coverage. So the real Makefile's recipe runs `make lint-fix`'s step (clippy's machine fixes, the
// format, the strict lint) first, then the tests, then coverage, stopping at the first red. Run here with a stub gate script.

use std::path::Path;

use l7r_gate_core::ci::fixtures::git;
use l7r_gate_core::write_executable;

// `make crate-checks CRATE="rust/a rust/b"` in a repository holding the real Makefile and a gate stub red on any call holding
// `red` (none where empty); the exit and the gate's calls in order.
fn checks(root: &Path, red: &str) -> (Option<i32>, Vec<String>) {
    made(root, red, &["crate-checks"])
}

// The same, `goal` the target and its knobs.
fn made(root: &Path, red: &str, goal: &[&str]) -> (Option<i32>, Vec<String>) {
    let seen = root.join(format!("seen-{}", red.replace(' ', "_")));
    write_executable(
        &root.join("scripts/gates/l7r-gate.sh"),
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\ncase \"$*\" in *'{red}'*) [ -n '{red}' ] && exit 1;; esac\nexit 0\n",
            seen.display()
        ),
    );
    let ran = std::process::Command::new("make")
        .args(["--no-print-directory", "CRATE=rust/a rust/b"])
        .args(goal)
        .current_dir(root)
        .env_remove("MAKEFLAGS")
        .env_remove("MFLAGS")
        .env_remove("MAKELEVEL")
        .output()
        .unwrap();
    let calls = std::fs::read_to_string(&seen).unwrap_or_default();
    // the Makefile's own goal logging (`log goals ...`) aside
    let called = calls
        .lines()
        .filter(|l| !l.starts_with("log "))
        .map(str::to_owned)
        .collect();
    (ran.status.code(), called)
}

// A repository holding the real Makefile, committed: a builder's tree always has a HEAD, and with none `make builder-checks` reads
// every path as the tree's own work, l7r-gate's sources among them, and asks a fresh build's process-idents first (495 T88, T95).
fn with_makefile(tag: &str) -> l7r_base::tempdir::TempDir {
    let dir = l7r_base::tempdir::TempDir::new(tag);
    git(dir.path(), &["init", "-q", "."]);
    let makefile = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../Makefile");
    std::fs::copy(&makefile, dir.path().join("Makefile")).unwrap();
    std::fs::create_dir_all(dir.path().join("scripts/gates")).unwrap();
    git(dir.path(), &["add", "Makefile"]);
    git(
        dir.path(),
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "--no-verify",
            "-m",
            "the Makefile",
        ],
    );
    dir
}

// `make builder-checks` asks each crate it is given for the tests its change reaches (489 T80), every test only where coverage
// follows.
#[test]
fn builder_checks_runs_the_tests_the_change_reaches() {
    let tested = |goal: &[&str]| -> Vec<String> {
        let dir = with_makefile("builder-checks-reaching");
        let (_, calls) = made(dir.path(), "", goal);
        calls
            .into_iter()
            .filter(|c| c.starts_with("rust test "))
            .collect()
    };
    let crates = "--crate rust/a --crate rust/b";
    let dependents = format!("rust test --dependents {crates}");
    let reaching = format!("rust test --reaching {crates}");
    assert_eq!(tested(&["builder-checks"]), [reaching, dependents.clone()]);
    let covered = format!("rust test --cover-next {crates}");
    assert_eq!(
        tested(&["builder-checks", "BUILDER_COVER=1"]),
        [covered, dependents]
    );
}

#[test]
fn crate_checks_fixes_and_lints_first_then_tests_then_covers_stopping_at_the_first_red() {
    let dir = with_makefile("crate-checks-order");
    let root = dir.path();
    let crates = "--crate rust/a --crate rust/b";
    let all = [
        // 497 T37: a function the batch holds too long is asked of first, with no compile
        "rust fn-length --held".to_owned(),
        format!("rust lint --fix {crates}"),
        // 489 T61: the coverage step behind it runs every test of a crate this one leaves to it
        format!("rust test --cover-next {crates}"),
        format!("rust cover {crates}"),
    ];
    // every step green: each once, in order
    assert_eq!(checks(root, ""), (Some(0), all.to_vec()));
    // a lint or format red the fixes leave: no test or coverage run
    assert_eq!(checks(root, "lint"), (Some(2), all[..2].to_vec()));
    // a test red: no coverage build
    assert_eq!(checks(root, "test"), (Some(2), all[..3].to_vec()));
    assert_eq!(checks(root, "rust cover"), (Some(2), all.to_vec()));
    // a function still too long: nothing compiled
    assert_eq!(checks(root, "fn-length"), (Some(2), all[..1].to_vec()));
}

// `make lint-fix` asks it too (497 T37), red where it is, and runs clippy's machine fixes whatever it says.
#[test]
fn lint_fix_asks_of_a_function_too_long_and_fixes_the_rest_all_the_same() {
    let dir = with_makefile("lint-fix-fn-length");
    let both = [
        "rust fn-length --held",
        "rust lint --fix --crate rust/a --crate rust/b",
    ]
    .map(str::to_owned)
    .to_vec();
    let asked = |red: &str| made(dir.path(), red, &["lint-fix"]);
    assert_eq!(asked(""), (Some(0), both.clone()));
    assert_eq!(asked("fn-length"), (Some(2), both.clone()));
    assert_eq!(asked("lint"), (Some(2), both));
}
