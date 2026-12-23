// Similarity and its order.
//
// Exact ties are common, because the archive holds many passages more than once: in a capture's `text.txt` and its `served.txt`, or in two
// captures of one page. [`order`] keeps ties in the rows' order, so that the same search always prints the same copy;
// [`crate::index::find`], which merges the hits of several shards, then orders ties by path, descending.
//
// Copies embedded in different batches can differ in the last bits, and then they are no tie. The last bits also depend on the order in
// which [`sims`] adds: eight lanes, then the lanes.

use crate::npz::half_to_f32;
use std::sync::LazyLock;

// Every half-precision bit pattern's float, so that a stored vector is read by lookup.
static HALF: LazyLock<Vec<f32>> = LazyLock::new(|| (0..=u16::MAX).map(half_to_f32).collect());

// The similarity of each `dim`-long row of `vecs` (half-precision bits) with `q`.
#[must_use]
pub fn sims(vecs: &[u16], dim: usize, q: &[f32]) -> Vec<f32> {
    let half = &*HALF;
    vecs.chunks(dim.max(1))
        .map(|row| {
            let mut lanes = [0.0_f32; 8];
            let mut chunks = row.chunks_exact(8);
            let mut at = 0;
            for c in &mut chunks {
                for (j, lane) in lanes.iter_mut().enumerate() {
                    *lane += half[usize::from(c[j])] * q[at + j];
                }
                at += 8;
            }
            let mut s = ((lanes[0] + lanes[1]) + (lanes[2] + lanes[3]))
                + ((lanes[4] + lanes[5]) + (lanes[6] + lanes[7]));
            for (j, h) in chunks.remainder().iter().enumerate() {
                s += half[usize::from(*h)] * q[at + j];
            }
            s
        })
        .collect()
}

// The rows by similarity, the nearest first, ties in the rows' order.
#[must_use]
pub fn order(sims: &[f32]) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..sims.len()).collect();
    // `partial_cmp`, not `total_cmp`: -0.0 and 0.0 are a tie
    idx.sort_by(|&a, &b| {
        sims[b]
            .partial_cmp(&sims[a])
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.cmp(&b))
    });
    idx
}

#[cfg(test)]
mod tests;
