//! The bisection by prefix (461 T137): every place of one bad change among n found in at most ceil(log2 n) runs, no prefix run
//! twice, the snapshot and develop never run.

use super::first_red;

fn ceil_log2(n: usize) -> usize {
    let mut k = 0;
    while (1 << k) < n {
        k += 1;
    }
    k
}

#[test]
fn one_bad_change_is_found_in_at_most_ceil_log2_n_runs() {
    for n in 1..=9 {
        for bad in 0..n {
            let mut ran: Vec<usize> = Vec::new();
            let found = first_red(n, &mut |k| {
                assert!(k > 0 && k < n && !ran.contains(&k), "n {n} k {k}");
                ran.push(k);
                Ok(k <= bad)
            })
            .unwrap();
            assert_eq!(found, bad, "n {n}");
            assert!(ran.len() <= ceil_log2(n), "n {n} bad {bad}: {ran:?}");
        }
    }
}

#[test]
fn no_change_or_a_failed_probe_is_an_error() {
    // the probe a chain of no change never asks: asked here once, so no line of the test goes unreached
    let mut green = |_: usize| Ok(true);
    assert_eq!(green(1), Ok(true));
    assert!(first_red(0, &mut green)
        .unwrap_err()
        .contains("over no change"));
    assert_eq!(
        first_red(4, &mut |_| Err("gone".to_owned())),
        Err("gone".to_owned())
    );
}
