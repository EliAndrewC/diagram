// The bisection by prefix: every place of one bad change among n found in at most ceil(log2 n) runs, no prefix run twice, the
// snapshot and develop never run.

use super::{first_red, first_red_from};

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

// Every place of the bad change past a green prefix, one likely change named or none: found all the same, nothing run twice or outside
// what is left to search, and a likely change that is the bad one found in two runs at most.
#[test]
fn a_likely_change_is_asked_first_and_a_wrong_guess_finds_the_bad_one_still() {
    for (from, n) in [(0, 9), (2, 9), (8, 9)] {
        for bad in from..n {
            for likely in from..n {
                let mut ran: Vec<usize> = Vec::new();
                let found = first_red_from(from, n, &[likely], &mut |k| {
                    assert!(k > from && k < n && !ran.contains(&k), "n {n} k {k}");
                    ran.push(k);
                    Ok(k <= bad)
                });
                assert_eq!(found, Ok(bad), "from {from} likely {likely}");
                let most = if likely == bad { 2 } else { 2 + ceil_log2(n) };
                assert!(ran.len() <= most, "bad {bad} likely {likely}: {ran:?}");
            }
        }
    }
    assert!(first_red_from(3, 3, &[], &mut |_| Ok(true)).is_err());
}
