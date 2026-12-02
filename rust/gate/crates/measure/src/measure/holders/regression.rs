//! THE REGRESSION of `measure holders` (470 T50, `holders.py`'s): `shared.used` at each sample = a floor + the sum over the kinds'
//! groups (a kind less its parenthesis) of the group's live spans times its mean cost, by ordinary least squares solved by
//! Gauss-Jordan on the normal equations. A group's coefficient is the MEAN memory one live span of it adds, not its peak: the
//! cross-check of the readings' peaks over the whole window, where few spans ran alone.

use std::fmt::Write as _;

use super::{Row, Span};

/// A count as a float: a sample's live spans and the rows, far below 2^32.
fn float(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// The least-squares coefficients of `y` on the columns of `x` (a column all zero, or one the others span, gets 0).
fn solve(x: &[Vec<f64>], y: &[f64]) -> Vec<f64> {
    let n = x.first().map_or(0, Vec::len);
    let mut m: Vec<Vec<f64>> = (0..n)
        .map(|i| {
            let mut line: Vec<f64> = (0..n)
                .map(|j| x.iter().map(|r| r[i] * r[j]).sum())
                .collect();
            line.push(x.iter().zip(y).map(|(r, v)| r[i] * v).sum());
            line
        })
        .collect();
    for c in 0..n {
        // the FIRST largest pivot: a column all zero keeps its own row in place (a later row moved there is never solved)
        let p = (c..n).fold(c, |p, r| if m[r][c].abs() > m[p][c].abs() { r } else { p });
        m.swap(c, p);
        if m[c][c] == 0.0 {
            continue;
        }
        let pivot = m[c].clone();
        for (r, line) in m.iter_mut().enumerate() {
            if r != c {
                let f = line[c] / pivot[c];
                line.iter_mut().zip(&pivot).for_each(|(a, b)| *a -= f * b);
            }
        }
    }
    (0..n)
        .map(|i| {
            if m[i][i] == 0.0 {
                0.0
            } else {
                m[i][n] / m[i][i]
            }
        })
        .collect()
}

/// The regression's lines, `live` each sample's live spans.
pub(super) fn write<'a>(
    out: &mut String,
    spans: &[Span],
    rows: &[Row],
    live: &dyn Fn(f64) -> Vec<&'a Span>,
) {
    let group = |k: &'a str| k.split(" (").next().unwrap_or(k);
    let mut groups: Vec<&str> = spans
        .iter()
        .map(|h| h.kind.split(" (").next().unwrap_or(&h.kind))
        .collect();
    groups.sort_unstable();
    groups.dedup();
    if rows.is_empty() {
        let _ = writeln!(out, "\nREGRESSION: no samples in the window");
        return;
    }
    let x: Vec<Vec<f64>> = rows
        .iter()
        .map(|r| {
            let mut line = vec![0.0; groups.len() + 1];
            line[0] = 1.0;
            for h in live(r.t) {
                if let Ok(g) = groups.binary_search(&group(&h.kind)) {
                    line[g + 1] += 1.0;
                }
            }
            line
        })
        .collect();
    let y: Vec<f64> = rows.iter().map(|r| r.used).collect();
    let beta = solve(&x, &y);
    let res: Vec<f64> = x
        .iter()
        .zip(&y)
        .map(|(r, v)| v - r.iter().zip(&beta).map(|(a, b)| a * b).sum::<f64>())
        .collect();
    let mean = res.iter().sum::<f64>() / float(res.len());
    let sd = (res.iter().map(|e| (e - mean).powi(2)).sum::<f64>() / float(res.len())).sqrt();
    let _ = writeln!(
        out,
        "\nREGRESSION over {} samples (residual sd {sd:.2} GiB): GiB a live span adds, on the mean",
        rows.len()
    );
    for (c, (name, b)) in std::iter::once("floor")
        .chain(groups.iter().copied())
        .zip(&beta)
        .enumerate()
    {
        let on_mean = x.iter().map(|r| r[c]).sum::<f64>() / float(x.len());
        let most = x.iter().map(|r| r[c]).fold(0.0, f64::max);
        let _ = writeln!(
            out,
            "  {name:<16} {b:6.2}   (live on the mean {on_mean:.2}, at most {most})"
        );
    }
}
