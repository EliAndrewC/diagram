use serde_json::{json, Map, Value};

use super::line;

fn said(rows: &[(f64, Value)]) -> String {
    let rows: Vec<(f64, &Map<String, Value>)> = rows
        .iter()
        .map(|(at, r)| (*at, r.as_object().unwrap()))
        .collect();
    line(&rows, 120.0)
}

// Catches a throttled time summed over a gap or a restart, an older line counted as a speed of zero, and a figure no sample holds told
// as a number.
#[test]
fn the_speed_heat_limit_and_throttling_of_a_window_are_one_line() {
    let old = (0.0, json!({"load1": 3.0}));
    let none = said(std::slice::from_ref(&old));
    assert!(none.contains("no speed in these samples"), "{none}");
    let at = |t: f64, ghz: f64, ms: u32| {
        let row = json!({"cpu_ghz": ghz, "cpu_temp_c": 80.0 + ghz, "pkg_throttle_ms": ms});
        (t, row)
    };
    let one = said(&[at(10.0, 1.0, 100)]);
    assert!(one.contains("the package throttled 0 ms"), "{one}");
    let got = said(&[
        old,
        at(10.0, 1.0, 100),
        at(20.0, 2.0, 150),
        // a restart, then a gap
        at(30.0, 3.0, 5),
        at(900.0, 6.0, 900),
        at(910.0, 3.0, 907),
    ]);
    for wanted in [
        "over the 5 samples that hold it",
        "speed 3.00 GHz at the mean (median 3.00, 1.00 to 6.00)",
        "temperature 83 C at the mean (median 83, 81 to 86)",
        "sustained power limit not on record",
        "the package throttled 57 ms",
    ] {
        assert!(got.contains(wanted), "{wanted}: {got}");
    }
}
