// THE TESTS THAT START THE REAL GIT, COUNTED. A crate's test program tells a file of each `git` it starts, by the test that did
// (`l7r_os::testkit::git::starting`), and a crate with more than [`MOST`] such tests in one module is red: the rule was written down on
// 2026-12-16 with nothing to hold it, and ten days later one new module's 39 tests started 1,115 a run. The modules that stood over it when the
// count began are in `git_starts_standing.txt`, each with its own number, which goes down as they are mended and never up. The number
// of starts goes on the run's `test` line.
//
// NOT SEEN: a `git` started past `l7r_os` (a test's own `Command`, a script, a `make`), and one from a thread a test made, which is counted
// for the crate and for no test. A run of the tests that a hand names (`ONLY=`, `AGAIN=`) counts those alone. The coverage run counts nothing.
//
// A BUILDER'S RUN OF THE TESTS A CHANGE REACHES (`reaching.rs`) counts a module as a whole run does: where one of its tests started git and the
// module's others could take it past its number, those are run too, for their count alone ([`others`]). Counted by the reached tests alone, a
// module past its number was green for its builder and red in promotion, for every change beside it.
// PROCESS: TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::Ran;

// The variable that names the file, as `l7r_os`'s test build reads it.
pub(super) const TO: &str = "L7R_GIT_STARTS";
// The tests of one module that may start it: a GUESS (`docs/process/TESTS_DECIDE_ON_VALUES/why.md`).
// PROCESS: TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few
const MOST: usize = 5;
// A row a module that stood over [`MOST`]: its crate, the module (`*`: every one of the crate) and how many it may hold.
const STANDING: &str = include_str!("git_starts_standing.txt");

// How many tests of `module` of the crate `krate` may start it, by the rows of `standing`.
fn most(standing: &str, krate: &str, module: &str) -> usize {
    let rows = standing.lines().filter(|l| !l.starts_with('#'));
    rows.filter_map(|l| <[&str; 3]>::try_from(l.split(' ').collect::<Vec<_>>()).ok())
        .find(|[c, m, _]| *c == krate && (*m == module || *m == "*"))
        .and_then(|[_, _, n]| n.parse().ok())
        .unwrap_or(MOST)
}

// How many tests of each module `told` names, a line a start.
fn counted(told: &str) -> BTreeMap<&str, usize> {
    let tests: BTreeSet<&str> = told.lines().collect();
    let mut modules: BTreeMap<&str, usize> = BTreeMap::new();
    for (module, _) in tests.iter().filter_map(|t| t.rsplit_once("::")) {
        *modules.entry(module).or_default() += 1;
    }
    modules
}

// The tests of `krate` that a run of some of them left out and its count wants, by what it `told`, the lines of the tests that `ran` and the
// program's own list, `all`: those of each module within its number that could pass it with them.
fn left_out(standing: &str, krate: &str, told: &str, ran: &[String], all: &str) -> Vec<String> {
    let ran: BTreeSet<&str> = ran.iter().filter_map(|l| named(l)).collect();
    let all: Vec<&str> = all
        .lines()
        .filter_map(|l| l.strip_suffix(": test"))
        .collect();
    let mut wanted = Vec::new();
    for (module, n) in counted(told) {
        let own = |t: &&&str| t.rsplit_once("::").is_some_and(|(m, _)| m == module);
        let rest = all.iter().filter(own).filter(|t| !ran.contains(**t));
        let rest: Vec<String> = rest.map(|t| (*t).to_owned()).collect();
        let most = most(standing, krate, module);
        if n <= most && n + rest.len() > most {
            wanted.extend(rest);
        }
    }
    wanted
}

// The name of the test a line of a run's tells of, as the program lists it.
fn named(line: &str) -> Option<&str> {
    let (name, _) = line.strip_prefix("test ")?.split_once(" ... ")?;
    Some(name.strip_suffix(" - should panic").unwrap_or(name))
}

// After a green run of some of the tests of `krate`, whose lines are `ran`, the others that its count wants, run by `program`, which takes a
// test program's words and tells of its starts in the file `at` too. Only what they tell is kept: whether they pass is the whole run's to say.
pub(super) fn others(krate: &str, at: &Path, ran: &[String], program: &dyn Fn(&[String]) -> Ran) {
    let told = std::fs::read_to_string(at).unwrap_or_default();
    if told.is_empty() {
        return;
    }
    let all = program(&["--list".to_owned()]).stdout;
    let mut words = left_out(STANDING, krate, &told, ran, &all);
    if !words.is_empty() {
        words.push("--exact".to_owned());
        program(&words);
    }
}

// The modules of `krate` with more tests than they may that started it, by the names `told`, a line a start: each with what to do.
fn over(standing: &str, krate: &str, told: &str) -> Vec<String> {
    let past = counted(told).into_iter().filter_map(|(module, n)| {
        let most = most(standing, krate, module);
        (n > most).then(|| format!("rust-checks: {krate}: {n} tests of `{module}` start the real git, {most} may\n  fix: hand the code \
            its values, or hold the repository in memory (`l7r_gate_core::ci::fixtures::held_repo`, in a guard `l7r_os::testkit::git::run`)\n"))
    });
    past.collect()
}

// The starts told to the file `at` by the tests of `krate`, whose run `ran` is red where a module holds too many of them.
pub(super) fn judged(krate: &str, at: &Path, ran: &mut Ran) -> usize {
    let told = std::fs::read_to_string(at).unwrap_or_default();
    let over = over(STANDING, krate, &told);
    if !over.is_empty() {
        ran.code = if ran.code == 0 { 1 } else { ran.code };
        ran.stderr.push_str(&over.concat());
    }
    told.lines().count()
}

#[cfg(test)]
mod tests;
