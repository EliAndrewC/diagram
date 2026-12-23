// A bisection by prefix: the binary search over a chain of changes, oldest first, for the first red one. A prefix of length `k`
// ends at the `k`th place where the caller may cut the chain, for the correctness tier each commit. The search takes the whole
// chain as red and the empty prefix (the base the chain stands on) as green, and asks neither: a caller not sure of its base
// checks it itself. The search runs nothing and writes nothing: the caller's `probe` does.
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
