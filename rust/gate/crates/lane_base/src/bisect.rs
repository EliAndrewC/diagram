// A bisection by prefix: the binary search over a chain of changes, oldest first, for the first red one. A prefix of length `k`
// ends at the `k`th place where the caller may cut the chain, for the correctness tier each commit. The search takes the whole
// chain as red and the empty prefix (the base the chain stands on) as green, and asks neither: a caller not sure of its base
// checks it itself. The search runs nothing and writes nothing: the caller's `probe` does.
//
// A caller that knows a longer prefix green starts there, and may name the changes likelier than the rest ([`first_red_from`]).
//
// It runs at most ceil(log2 n) prefixes of a chain of `n`, and none where `n` is 1. Like `git bisect` it takes a red to be
// monotone, every prefix longer than a red one being red too. A flaky red breaks that, and the search may then name an innocent
// change, which the repair's builder has to clear from the kept output.

// The index in the chain of the first red change: `chain[index]` is the last commit of the shortest red prefix. `probe(k)`, for
// `0 < k < n`, runs the prefix of length `k` and is true where it was green; it is called with increasing `k` after each green and
// decreasing after each red, never twice with the same `k`.
//
// # Errors
//
// A chain of no change (nothing to bisect), or the probe's own error.
pub fn first_red(
    n: usize,
    probe: &mut dyn FnMut(usize) -> Result<bool, String>,
) -> Result<usize, String> {
    first_red_from(0, n, &[], probe)
}

// [`first_red`] of a chain whose prefix of length `from` is known green, its `likely` changes, by their index, asked first: while one's
// start or end lies in what is left to search, the middle one of those is run, and then the middle of the rest. A red one of `m` likely
// changes is so found in about log2 of 2m runs, and any other change in at most that many more than without them.
//
// # Errors
//
// As [`first_red`]'s; a prefix `from` as long as the chain leaves no change to find.
pub fn first_red_from(
    from: usize,
    n: usize,
    likely: &[usize],
    probe: &mut dyn FnMut(usize) -> Result<bool, String>,
) -> Result<usize, String> {
    if n <= from {
        return Err(
            "a bisection by prefix over no change - nothing between develop and the snapshot"
                .to_owned(),
        );
    }
    let mut cuts: Vec<usize> = likely.iter().flat_map(|i| [*i, i + 1]).collect();
    cuts.sort_unstable();
    cuts.dedup();
    // `lo` a prefix known green (0: develop), `hi` one known red (n: the snapshot)
    let (mut lo, mut hi) = (from, n);
    while hi - lo > 1 {
        cuts.retain(|c| lo < *c && *c < hi);
        let middle = cuts.get(cuts.len() / 2).copied();
        let mid = middle.unwrap_or(lo + (hi - lo) / 2);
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
