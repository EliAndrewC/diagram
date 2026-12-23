// What a gate's phases left unnamed. A gate can fail in a phase and say nothing of what was red in it, as when `make hooks-test`
// is killed before its summary, and a fix-up briefed on the reds that were read would take that list for the whole. So for the
// batch's fix-up:
//
// - each red suite is given with its kept log ([`suites`]), a shard its own, so its builder opens the failing cases at once;
// - each phase the gate's last line names that no red unit belongs to becomes a unit that says so ([`unread`]). A phase that no
//   unit is ever read of (`counters-inert`, `seeds`) is always such a one; `preflight` never is, since its refusal has readers of
//   its own ([`PREFLIGHT`]).

use super::{plain, Kind, Red, PREFLIGHT, SUITE};

const FAILED: &str = "GATE FAILED:";
// The FAIL line's words before a suite's kept log (the Makefile's `hooks-test`).
const KEPT: &str = " (whole log kept: ";

// Each `HOOK TESTS FAILED: <job>` line of `output` as a unit, `hooks <job> (log <path>)`, once; `hooks <job>` where no log was kept.
#[must_use]
pub fn suites(output: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in plain(output).lines() {
        let Some((_, said)) = line.split_once(SUITE) else {
            continue;
        };
        let job = said.split_whitespace().next().unwrap_or_default();
        let log = said
            .split_once(KEPT)
            .map(|(_, l)| l.trim_end().trim_end_matches(')'));
        let unit = log.map_or_else(
            || format!("hooks {job}"),
            |l| format!("hooks {job} (log {l})"),
        );
        if !out.contains(&unit) {
            out.push(unit);
        }
    }
    out
}

// Whether `red` is one that the phase `phase` of `make done` shows.
fn is_of(red: &Red, phase: &str) -> bool {
    match (phase, &red.kind) {
        ("static", Kind::Crates(_) | Kind::File(_) | Kind::Test(_))
        | ("hooks-test", Kind::Suite(_) | Kind::Message { .. }) => true,
        ("format", Kind::Crates(_)) => red.of_step("format"),
        // one named by a Rust test's message belongs to static, one named by a shell check to hooks-test
        ("static", Kind::Named { test, .. }) => test.contains('/'),
        ("hooks-test", Kind::Named { test, .. }) => !test.contains('/'),
        _ => false,
    }
}

// The phases `output`'s `GATE FAILED:` line names that none of `reds` belongs to, each a unit saying that the list of reds is not
// whole.
#[must_use]
pub fn unread(output: &str, reds: &[Red]) -> Vec<String> {
    let text = plain(output);
    let Some(said) = text
        .lines()
        .filter(|l| !l.starts_with(PREFLIGHT))
        .find_map(|l| l.strip_prefix(FAILED))
    else {
        return Vec::new();
    };
    said.split(" (")
        .next()
        .unwrap_or_default()
        .split_whitespace()
        .filter(|p| !reds.iter().any(|r| is_of(r, p)))
        .map(|p| format!("phase {p} unread: it failed and named no red, so this list is not whole"))
        .collect()
}
