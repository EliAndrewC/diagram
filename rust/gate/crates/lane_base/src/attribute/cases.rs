// THE FAILING CASES A RED RUN'S OUTPUT NAMES (497 T61), finer than its red units: a guard suite's `FAIL  <case>` lines under its
// `HOOK TESTS FAILED: <job>` line, and a crate's failing test by its name and file. The correctness tier reads by them whether a red is
// one an unreverted change's repair already answers (`lane_tier`'s `snapshot/red/on_top.rs`): check-3359's unit `hooks l7r-gate.sh` named
// 497 T09, while its one failing case was the one 494 T22's repair r660 was open for.
//
// A SHELL CHECK'S FINDING (497 T44, `findings.rs`) is a case too, `<file>:<line>` held by its unit `<file> named by <check>`: check-3343
// filed r656 for 497 T30's `pipe-race` finding at `scripts/hooks/lib/tool-source.sh:600`, and the snapshots after it, red in that same line,
// read no case and bisected 23 to 33 changes.

use super::{findings, plain, suite_of, PANICKED, SUITE, WORKSPACE};

// A case line of a hook suite's printed log: each suite writes its own, `FAIL  <case>` or `FAIL: <case>`.
const FAIL: [&str; 2] = ["FAIL ", "FAIL:"];

// One failing case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Case {
    // The suite's unit (`hooks <guard file>`), or the failing test's file from the tree's root.
    pub(super) place: String,
    // The case's own words, or the test's name.
    pub(super) name: String,
}

impl Case {
    // The case's own words, or the failing test's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    // Whether it is a failing Rust test, its place the test's file (a check's finding's place ends with the check's name).
    #[must_use]
    pub fn is_test(&self) -> bool {
        self.place.ends_with(".rs")
    }

    // Whether the red unit `unit` ([`super::Red::unit`], as a repair entry's `units` write it) holds this case: its suite's, its test
    // file's or that of a crate the file lies under.
    #[must_use]
    pub fn is_of(&self, unit: &str) -> bool {
        unit == self.place
            || unit.strip_suffix(" test").is_some_and(|said| {
                said.split(' ').any(|dir| {
                    self.place
                        .strip_prefix(dir)
                        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
                })
            })
    }
}

// The failing cases `output` names, each once, in its order.
#[must_use]
pub fn cases(output: &str) -> Vec<Case> {
    let mut out: Vec<Case> = Vec::new();
    let mut suite: Option<String> = None;
    let text = plain(output);
    for line in text.lines() {
        let found = if let Some((_, job)) = line.split_once(SUITE) {
            let job = job.split_whitespace().next().unwrap_or_default();
            suite = Some(format!("hooks {}", suite_of(job)));
            None
        } else if let Some((thread, at)) = line.split_once(PANICKED) {
            let file = at.split(':').next().unwrap_or_default().trim();
            Some(Case {
                place: format!("{WORKSPACE}{file}"),
                name: thread.trim_start().to_owned(),
            })
        } else {
            let said = line.trim_start();
            let case = FAIL.iter().find_map(|f| said.strip_prefix(f));
            case.zip(suite.as_ref()).map(|(name, place)| Case {
                place: place.clone(),
                name: name.trim().to_owned(),
            })
        };
        if let Some(case) = found.filter(|c| !out.contains(c)) {
            out.push(case);
        }
    }
    for (place, name) in findings::located(&text) {
        let case = Case { place, name };
        if !out.contains(&case) {
            out.push(case);
        }
    }
    out
}

// The red suites `output` names (499 T04), each its unit `hooks <guard file>` once, in its order: a suite red with no `FAIL` line its
// case reads is red all the same.
#[must_use]
pub fn suites(output: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in plain(output).lines() {
        let Some((_, job)) = line.split_once(SUITE) else {
            continue;
        };
        let unit = format!(
            "hooks {}",
            suite_of(job.split_whitespace().next().unwrap_or_default())
        );
        if !out.contains(&unit) {
            out.push(unit);
        }
    }
    out
}

#[cfg(test)]
mod tests;
