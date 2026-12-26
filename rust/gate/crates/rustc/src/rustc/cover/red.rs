// A red coverage run says which step failed. A run can go red with every test green, where `cargo llvm-cov report` itself fails, and one
// line for every failure would send its reader looking for a failing test that does not exist. So a run's failures are told apart
// where they happen ([`Step`]), and each says its own fix. The red run's whole output is kept in a file its line names ([`keep`]),
// since the end of a failed report's output can be warnings alone.
//
// Where the report refuses a profile cut short, the crate's coverage is run again, once ([`cut_profiles`], `run_one`). It would be
// cheaper to drop the cut profiles and report over the rest, but a cut profile loses its process's counts, so a line that only that
// process reached would be listed as unreached. That could never pass a crate falsely, but it would be a red that names lines a test
// does reach. A second run of the tests writes whole profiles, or shows that the cut is no accident of a busy disk, and the line says
// which. That it is run once more and not twice is a guess.

use std::fmt::Write as _;
use std::path::Path;

use super::super::{alive, tail, Ran};

// The step of a crate's coverage run that went red: its build, its tests, its report, or - both green - what the tests left behind
// (`leak_checked`'s pin).
#[derive(Clone, Copy, PartialEq)]
pub(in crate::rustc) enum Step {
    Build,
    Tests,
    Report,
    Left,
}

// How many names a line lists before it counts the rest.
const NAMED: usize = 5;

// PROCESS: COVERAGE_FLOOR_FULL.cut_profile_rerun
// The profiles a failed report's merge refused, by file name: `llvm-profdata`'s `warning: <path>.profraw: <why>` lines.
pub(super) fn cut_profiles(stderr: &str) -> Vec<String> {
    stderr
        .lines()
        .filter_map(|l| l.strip_prefix("warning: ")?.split_once(".profraw: "))
        .map(|(path, _)| format!("{}.profraw", path.rsplit('/').next().unwrap_or(path)))
        .collect()
}

// The tests a red run names: libtest's `---- <test> stdout ----` line, one a failing test.
fn failing(stdout: &str) -> Vec<String> {
    stdout
        .lines()
        .filter_map(|l| l.strip_prefix("---- ")?.strip_suffix(" stdout ----"))
        .map(str::to_owned)
        .collect()
}

// The first [`NAMED`] names, the rest counted.
fn some(names: &[String]) -> String {
    let mut said = names[..names.len().min(NAMED)].join(", ");
    if names.len() > NAMED {
        let _ = write!(said, " (+{} more)", names.len() - NAMED);
    }
    said
}

// The timing-log line of a report's second run: said whether or not the second run is green, so a green landing still shows it.
pub(super) fn again(tag: &str, cut: &[String]) -> String {
    format!(
        "rust-checks: cover report {tag} failed with every test green: it refused {} profile(s) cut short or empty ({}) - the \
         crate's coverage, tests and report, is run again once (462 T584)\n",
        cut.len(),
        some(cut)
    )
}

// The red run's whole output, kept at `at` for its line to name; a green run's removes the last red's, so the file never describes
// a run that passed.
pub(super) fn keep(at: &Path, red: Option<&Ran>) {
    let _ = match red {
        Some(done) => std::fs::write(at, format!("{}{}", done.stdout, done.stderr)),
        None => std::fs::remove_file(at),
    };
}

// A failed report's own words: its `error` lines, the last [`NAMED`] of them - or of all its lines where it wrote none. The tests' `SLOW`
// lines stand in its stderr too (`run_once`) and are none of its words.
fn errors(stderr: &str) -> String {
    let mut lines: Vec<&str> = stderr.lines().filter(|l| l.starts_with("error")).collect();
    if lines.is_empty() {
        lines = stderr
            .lines()
            .filter(|l| !l.starts_with(alive::SLOW))
            .collect();
    }
    let from = lines.len().saturating_sub(NAMED);
    lines[from..]
        .iter()
        .fold(String::new(), |all, l| all + l + "\n")
}

// What a red coverage run of the crate `name` (its directory `dir`, from the tree's root) says: which step failed, that step's own
// words, its fix, and the file its whole output is kept in.
pub(super) fn said(step: Step, (name, dir): (&str, &str), done: &Ran, kept: &Path) -> String {
    let (out, err) = (tail(&done.stdout), tail(&done.stderr));
    let mut said = match step {
        Step::Build => format!(
            "rust-checks: the coverage BUILD failed on {name} - no test ran and no line is judged; fix what the compiler names, \
             then ask again:\n{out}{err}"
        ),
        Step::Tests => {
            let failing = failing(&done.stdout);
            let which = if failing.is_empty() {
                "and names no failing test (a run killed at its ceiling, or one that crashed) - read its last output below, fix \
                 that"
                    .to_owned()
            } else {
                format!(
                    "- failing: {} - fix what fails there (`make rust-test CRATE={dir} ONLY=<test>` runs one alone)",
                    some(&failing)
                )
            };
            format!("rust-checks: the coverage run's TESTS failed on {name} {which}, then ask again:\n{out}{err}")
        }
        Step::Report => format!(
            "rust-checks: the coverage REPORT failed on {name} - every test passed; `cargo llvm-cov report` itself failed, so no \
             line is judged and no test is to fix:\n{}{}{}",
            errors(&done.stderr),
            report_fix(done),
            alive::slow_lines(&done.stderr)
        ),
        Step::Left => format!(
            "rust-checks: the coverage run on {name} passed its tests and wrote its report, then failed on what the tests left \
             behind - the fix is in its lines:\n{err}"
        ),
    };
    let _ = writeln!(said, "  the red run's whole output: {}", kept.display());
    said
}

// A failed report's fix: the cut profiles it refused, after the second run `run_one` gave it; a report that exited 0 with nothing
// written; or its own error.
fn report_fix(done: &Ran) -> String {
    let cut = cut_profiles(&done.stderr);
    if !cut.is_empty() {
        return format!(
            "  it refused {} profile(s) cut short or empty: {}\n  the crate's coverage was run again once before this line, tests \
             and report, and the report failed the same way (a report over the profiles left would list lines a test reaches as \
             unreached: a cut profile loses its process's counts)\n  fix: a process the tests start is killed, or ends, before \
             its profile is written - wait for its exit where a clock kills it (462 T575, rust/browser/src/cdp.rs `close`); \
             where the tests start none, ask again\n",
            cut.len(),
            some(&cut)
        );
    }
    if done.code == 0 {
        return "  it exited 0 and wrote no report this check can read\n  fix: run it by hand for its own words - `cargo llvm-cov \
                report --lcov`, in the crate's directory - then ask again\n"
            .to_owned();
    }
    "  fix: what `cargo llvm-cov report` names above - its own failure, not a test's - then ask again\n".to_owned()
}
