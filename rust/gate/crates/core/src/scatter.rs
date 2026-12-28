// HOW FAR CHANCE MOVES A REPORT'S FIGURE: the standard error of a mean, a ratio of sums, a median, a share and an hourly rate, and the form it is
// printed in, ` ± 1.23` right behind the figure (behind its `%`, where it has one). A look at a landed change reads it there and files no task for a miss
// that chance explains (`process_checks`' `looks/scatter.rs`; S2620, S2714). A figure over fewer than two cases shows no scatter and gets none.
//
// Each takes the cases for independent. Tasks that ran side by side are not quite, so the true scatter is somewhat wider.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

// The error of the mean of `of`.
#[must_use]
pub fn mean(of: &[f64]) -> Option<f64> {
    let pairs: Vec<(f64, f64)> = of.iter().map(|x| (*x, 1.0)).collect();
    ratio(&pairs)
}

// The error of the sum of the first numbers over that of the second, a pair a case: of a share of the minutes, a task's own and all of its.
#[must_use]
pub fn ratio(of: &[(f64, f64)]) -> Option<f64> {
    let n = count(of.len());
    let (part, whole) = of.iter().fold((0.0, 0.0), |(a, b), (x, y)| (a + x, b + y));
    if of.len() < 2 || whole <= 0.0 {
        return None;
    }
    let r = part / whole;
    let off: f64 = of.iter().map(|(x, y)| (x - r * y).powi(2)).sum();
    Some((off * n / (n - 1.0)).sqrt() / whole)
}

// The error of the median of `of`: half the way between the cases that stand half a root of their number to either side of the middle, which is one
// standard error of its rank. No shape of the cases is taken for granted, so one task of ten hours moves it little.
#[must_use]
pub fn median(of: &[f64]) -> Option<f64> {
    if of.len() < 2 {
        return None;
    }
    let mut v = of.to_vec();
    v.sort_by(f64::total_cmp);
    let side = count(v.len()).sqrt() / 2.0;
    let middle = count(v.len() - 1) / 2.0;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a rank within the list"
    )]
    let at = |rank: f64| v[(rank.max(0.0) as usize).min(v.len() - 1)];
    Some((at((middle + side).ceil()) - at((middle - side).floor())) / 2.0)
}

// The error, in percent, of `part` of `all` cases. One case of each kind is added to them: none or all of a few would else be certain.
#[must_use]
pub fn share(part: usize, all: usize) -> Option<f64> {
    let n = count(all) + 2.0;
    let p = (count(part) + 1.0) / n;
    (all > 1).then(|| 100.0 * (p * (1.0 - p) / n).sqrt())
}

// The error of `n` things in `hours`, by the hour: the root of their number, of one at least.
#[must_use]
pub fn rate(n: usize, hours: f64) -> Option<f64> {
    (hours > 0.0).then(|| count(n.max(1)).sqrt() / hours)
}

// `error` as it stands behind its figure; nothing where there is none.
#[must_use]
pub fn behind(error: Option<f64>) -> String {
    error.map_or_else(String::new, |e| format!(" ± {e:.2}"))
}

#[cfg(test)]
mod tests {
    use super::{behind, mean, median, rate, ratio, share};

    fn said(error: Option<f64>) -> String {
        behind(error)
    }

    // Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
    // Would catch a deviation told for an error, a share's error that forgets the tasks' sizes, and a certainty made of one case.
    #[test]
    fn each_kind_of_figure_has_its_own_error() {
        // deviation 10 over four cases, by hand
        assert_eq!(said(mean(&[10.0, 10.0, 30.0, 30.0])), " ± 5.77");
        // every task with the same share scatters nothing, however unlike their sizes
        assert_eq!(said(ratio(&[(1.0, 10.0), (10.0, 100.0)])), " ± 0.00");
        assert_eq!(said(ratio(&[(0.0, 10.0), (10.0, 10.0)])), " ± 0.50");
        // nine cases: ranks 2 and 6 of 0 to 8, and the far one moves nothing
        let nine = [9.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 900.0];
        assert_eq!(said(median(&nine)), " ± 2.00");
        assert_eq!(said(median(&[1.0, 4.0])), " ± 1.50");
        assert_eq!(said(share(0, 2)), " ± 21.65");
        assert_eq!(said(share(49, 98)), " ± 5.00");
        assert_eq!(said(rate(4, 2.0)), " ± 1.00");
        assert_eq!(said(rate(0, 2.0)), " ± 0.50");
        for none in [
            mean(&[1.0]),
            ratio(&[(0.0, 0.0), (0.0, 0.0)]),
            median(&[1.0]),
            share(1, 1),
            rate(3, 0.0),
        ] {
            assert_eq!(said(none), "");
        }
    }
}
