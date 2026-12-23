// The changes of an open batch that are still to run: those that its own lines did not eject, that no hold-out took off its
// candidate, and that `origin/main` does not hold.
//
// A hold-out takes the changes of its `held-out` line (`held` and `built_on`, read by [`held_all`], a picked copy as the change it
// was picked from) off the batch's candidate, as an ejection does. A resume that ran them again would gate a candidate that does
// not hold them: they would be refused and ejected or, where the run landed, named as landed though main lacks their work.

use std::collections::BTreeSet;

use crate::log::Batch;
use crate::run::snapshot_base::held_all;

// Two names of one commit: equal, or one a prefix of the other (a run's `set` holds short shas).
#[must_use]
pub fn same(a: &str, b: &str) -> bool {
    !a.is_empty() && !b.is_empty() && (a.starts_with(b) || b.starts_with(a))
}

// The changes of `b` still to run: not ejected by its own lines, not held out of its candidate by them, and not among `on_main`
// (already landed).
#[must_use]
pub fn remaining(b: &Batch, on_main: &BTreeSet<String>) -> Vec<String> {
    let mut gone: Vec<String> = b
        .lines
        .iter()
        .filter(|l| l["event"] == "eject")
        .filter_map(|l| l["change"].as_str())
        .map(str::to_owned)
        .collect();
    gone.extend(held_all(&b.lines, &b.id));
    b.changes
        .iter()
        .filter(|c| !gone.iter().any(|e| same(c, e)))
        .filter(|c| !on_main.iter().any(|m| same(c, m)))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests;
