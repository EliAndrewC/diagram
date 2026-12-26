// Whether a check that failed in two trees failed for the same: every finding of the one is among the other's ([`alike`]). The
// correctness tier asks it of a snapshot's failed check and of `develop`'s (`rust/gate/crates/lane_tier/src/snapshot/early.rs`): a
// finding that `develop` has too was brought by no change of the snapshot.
//
// A finding is a line of the check's own. Its figures are left out, since a file that is too long in `develop` is a few bytes longer in
// the snapshot and is the same fault. The lines of `make` and the runner's header are no findings. An output with none says nothing of
// why the check failed, and is like no other.

use std::collections::BTreeSet;

// Whether each finding of `one` is among those of `other`, and `one` has any.
// PROCESS: GATE_PREFLIGHT_FIRST.promotion_cheap_first
#[must_use]
pub fn alike(one: &str, other: &str) -> bool {
    let (one, other) = (findings(one), findings(other));
    !one.is_empty() && one.is_subset(&other)
}

// The findings of a check's `output`, their figures left out.
fn findings(output: &str) -> BTreeSet<String> {
    let lines = output.lines().map(str::trim);
    lines
        .filter(|l| !l.is_empty() && !l.starts_with("== make ") && !of_make(l))
        .map(plain)
        .collect()
}

// Whether `line` is one of `make`'s own: `make: ...` or `make[<level>]: ...`.
fn of_make(line: &str) -> bool {
    line.strip_prefix("make")
        .is_some_and(|rest| rest.starts_with(": ") || rest.starts_with('['))
}

// `line` with `#` for each word that is a figure. A number inside a word (`part-10.md`, `2026-12-25`) is part of a name and stays.
fn plain(line: &str) -> String {
    let apart = |c: char| c.is_whitespace() || ":()[]\"'`=;".contains(c);
    line.split_inclusive(apart)
        .map(|piece| {
            let word = piece.trim_end_matches(apart);
            let end = &piece[word.len()..];
            let figure = word.starts_with(|c: char| c.is_ascii_digit())
                && word
                    .chars()
                    .all(|c| c.is_ascii_digit() || ".,%".contains(c));
            format!("{}{end}", if figure { "#" } else { word })
        })
        .collect()
}

#[cfg(test)]
mod tests;
