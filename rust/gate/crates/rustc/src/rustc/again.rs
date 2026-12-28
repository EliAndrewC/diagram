// A FAILED TEST RUN AGAIN AT ONCE, ALONE, in promotion. A test can fail for a reason no change brought (a comparison of two times, a loaded
// machine), and its batch was then searched for a culprit it did not have. So as soon as a test program ends with failed tests they are
// run once more: by name, in the program that stands built, one at a time, in a temporary directory of their own and under the same time
// limit. The other crates' tests and builds go on meanwhile.
//
// - Every one passes: the program counts as passed, and its crate keeps no green ([`passed`]), so the next run that asks for the crate
//   runs the test. What the failed run left behind (a file, a process) is named on the line and holds nothing: a failure cuts a test
//   short before it cleans up, the rerun shows what the tests leave when they pass, and a passing test's leftover comes back at the
//   crate's next run.
// - Some fail again: what is handed on is the second run's output, which names only those, so nothing charges a change with a test that
//   passed.
// - Not run again, and left as it is: a run whose failed tests cannot all be named (a build that failed, a program killed or crashed),
//   and a file or process left behind where no test failed.
//
// Each rerun is said at once on the check's own output, [`SAID`] and a JSON record, from which the runner files the test as a task
// (`rust/gate/crates/lane_tier/src/snapshot/again.rs`). Only promotion's runs do this ([`asked`]): its searches and its questions to
// `develop` go through the same goal.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::json;

use super::{failed, only, shown, Ran, World};

// The make goal under which promotion's runner starts every check (`lane_tier`'s `snapshot::GOAL`).
const GOAL: &str = "check-tier";

// What opens a rerun's line; its JSON record follows.
const SAID: &str = "rust-checks: AGAIN ";

// What opens the line of a crate that passed only in a rerun, in the crate's own output.
const PASSED: &str = "rust-checks: PASSED AGAIN ";

// How a program with a failed test closes its output.
pub(super) const NOT_OK: &str = "test result: FAILED.";

// What opens the line of a leftover (`leak_checked` in `run.rs`).
const LEFT: &str = "rust-checks: the tests left ";

// libtest's exit where a test failed, which `cargo test` hands on.
// PROCESS: NONE
const FAILED: i32 = 101;

// The records' numbers, so that two of one second have names of their own.
// PROCESS: NONE
static NTH: AtomicUsize = AtomicUsize::new(0);

// Whether this run is promotion's.
pub(super) fn asked(world: &World) -> bool {
    world.make == GOAL
}

// The line of `ran` that says its crate passed only in a rerun.
pub(super) fn passed(ran: &Ran) -> Option<&str> {
    ran.stderr.lines().find(|l| l.starts_with(PASSED))
}

// The number before `word` on a `test result:` line.
fn count(line: &str, word: &str) -> usize {
    line.split([';', '.'])
        .find_map(|part| part.trim().strip_suffix(word)?.trim().parse().ok())
        .unwrap_or(0)
}

// How many tests passed, over every program's closing line.
fn passes(stdout: &str) -> usize {
    let results = stdout.lines().filter(|l| l.starts_with("test result:"));
    results.map(|l| count(l, "passed")).sum()
}

// The failed tests of `stdout`, as the list before each program's closing line names them, as many as that line counts; none where one
// cannot be read. A test may print another run's output, so no other line is taken for a failure.
pub(super) fn listed(stdout: &str) -> Option<Vec<String>> {
    let lines: Vec<&str> = stdout.lines().collect();
    let mut names: Vec<String> = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        if !line.starts_with(NOT_OK) {
            continue;
        }
        let above: Vec<&str> = lines[..at]
            .iter()
            .rev()
            .skip_while(|l| l.is_empty())
            .map_while(|l| l.strip_prefix("    "))
            .collect();
        let headed = lines[..at]
            .iter()
            .rev()
            .skip_while(|l| l.is_empty())
            .nth(above.len());
        if above.len() != count(line, "failed") || headed != Some(&"failures:") {
            return None;
        }
        for name in above.into_iter().rev().map(str::to_owned) {
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    (!names.is_empty()).then_some(names)
}

// The words that run `names` alone, after a program's own.
fn words(names: &[String]) -> Vec<String> {
    let mut words = names.to_vec();
    words.extend(super::own(&["--exact", "--test-threads=1"]));
    words
}

// What `first`, a test run of `manifest`, comes to: itself where no test of it is run again (the module's doc), else the outcome of `go`,
// which runs the tests its words name.
pub(super) fn once(
    world: &World,
    manifest: &Path,
    first: Ran,
    go: impl FnOnce(&[String]) -> Ran,
) -> Ran {
    // a run that asks its tests by name is itself such a second run
    if !asked(world) || first.code != FAILED || only::by_name(world.only_of(manifest)) {
        return first;
    }
    let Some(names) = listed(&first.stdout) else {
        return first;
    };
    // the load the tests failed under, read before the rerun changes it
    let load = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
    let nth = NTH.fetch_add(1, Ordering::Relaxed);
    let kept =
        |ran: &Ran, which: &str| failed::written(world, manifest, ran, &format!("-{nth}-{which}"));
    let first_at = kept(&first, "first");
    let mut second = go(&words(&names));
    let second_at = kept(&second, "again");
    let clean = passes(&second.stdout) >= names.len() && !second.stdout.contains(NOT_OK);
    let named = if clean { None } else { listed(&second.stdout) };
    let failed_again = match &named {
        Some(named) => named.clone(),
        None if clean => Vec::new(),
        None => names.clone(),
    };
    let (failed_again, held): (Vec<String>, Vec<String>) =
        names.into_iter().partition(|n| failed_again.contains(n));
    let krate = shown(world, manifest);
    let left: Vec<&str> = first
        .stderr
        .lines()
        .filter(|l| l.starts_with(LEFT))
        .collect();
    let at = |p: Option<PathBuf>| p.map(|p| p.display().to_string());
    let load: Vec<&str> = load.split_whitespace().take(3).collect();
    let said = json!({"crate": krate, "passed": held, "failed": failed_again, "first": at(first_at), "second": at(second_at), "load": load.join(" "), "left": left});
    (world.at_once)(&format!("{SAID}{said}"));
    if !clean && named.is_none() {
        // the second run names nothing, so the first's output, which does, is handed on
        return first;
    }
    if clean && second.code == 0 {
        second.stderr.push_str(&format!(
            "{PASSED}on {krate}: {} failed, then passed when run again alone, so the crate's result is not kept\n",
            only::first_three(&held)
        ));
    }
    second
}

// `line` on this process's own stdout, at once: the attempt's file, where the runner started the check.
pub(super) fn to_stdout(line: &str) {
    use std::io::Write as _;
    let _ = writeln!(std::io::stdout().lock(), "{line}");
}
