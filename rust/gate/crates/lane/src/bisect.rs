//! A BISECTION BY PREFIX (feature 461 T137, plan D21 steps 1 and 2): the binary search over a first-parent chain `develop`..S, oldest
//! first, whose whole (S, the prefix of every change) ran red and whose empty prefix (`develop`) is green. A PREFIX of length `k` is
//! the chain's first `k` commits - the tree at `chain[k - 1]` - and the search finds the shortest red prefix, whose last commit is
//! the first red change. Pure: the caller's `probe` runs one prefix and says whether it was green (its run line, attempt file, and a
//! green prefix's move of `develop` are the caller's, `crate::snapshot`).
//!
//! RUNS: for a chain of `n` the search runs at most ceil(log2 n) prefixes (n = 1 runs none: the one change is the red). It reads a
//! red as monotone in the prefix - once a change has turned the chain red every longer prefix is red - the reading a bisection by
//! prefix rests on (the plan's; `git bisect`'s); a flaky red breaks it, and the change it names is then the repair's builder's to
//! clear (the record, not the search, holds the output).

/// The index in the chain of the first red change: `chain[index]` is the last commit of the shortest red prefix. `probe(k)`, for
/// `0 < k < n`, runs the prefix of length `k` and is true where it was green; it is called with increasing `k` after each green and
/// decreasing after each red, never twice with the same `k`.
///
/// # Errors
///
/// A chain of no change (nothing to bisect), or the probe's own error.
pub fn first_red(
    n: usize,
    probe: &mut dyn FnMut(usize) -> Result<bool, String>,
) -> Result<usize, String> {
    if n == 0 {
        return Err(
            "a bisection by prefix over no change - nothing between develop and the snapshot"
                .to_owned(),
        );
    }
    // `lo` a prefix known green (0: develop), `hi` one known red (n: the snapshot)
    let (mut lo, mut hi) = (0, n);
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if probe(mid)? {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok(hi - 1)
}

#[cfg(test)]
mod tests;
