// The failing cases a red run's output names, finer than its red units: a guard suite's `FAIL  <case>` lines under its
// `HOOK TESTS FAILED: <job>` line, a crate's failing test by its name and file, and a shell check's finding by its
// `<file>:<line>` (`findings.rs`), held by the unit `<file> named by <check>`. The correctness tier reads by them whether a red
// is one that an open repair already answers (`rust/gate/crates/lane_tier/src/snapshot/red/on_top.rs`). The unit alone would not
// do: one suite can be red in a case under repair and, another time, in a different one.

use super::{findings, plain, suite_of, PANICKED, SUITE, WORKSPACE};

// How a hook suite's printed log opens a failing case: some suites write `FAIL  <case>`, others `FAIL: <case>`.
const FAIL: [&str; 2] = ["FAIL ", "FAIL:"];

// One failing case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Case {
    // The suite's unit (`hooks <guard file>`), the failing test's file from the tree's root, or a check's unit
    // (`<file> named by <check>`).
    pub(super) place: String,
    // The case's own words, the test's name, or the finding's `<file>:<line>`.
    pub(super) name: String,
}

impl Case {
    // The case's own words, the test's name, or the finding's `<file>:<line>`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    // Whether it is a failing Rust test: only then is its place a bare `.rs` file, since a check's finding's place ends with the
    // check's name.
    #[must_use]
    pub fn is_test(&self) -> bool {
        self.place.ends_with(".rs")
    }

    // Whether the red unit `unit` ([`super::Red::unit`], as a repair entry's `units` write it) holds this case: it is the case's
    // own place, or a `test` unit of the failing test's file or of a crate that file lies under.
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

// The red suites `output` names, each its unit `hooks <guard file>` once, in its order. Asked beside [`cases`] because a suite
// can be red with no `FAIL` line that [`cases`] reads.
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
