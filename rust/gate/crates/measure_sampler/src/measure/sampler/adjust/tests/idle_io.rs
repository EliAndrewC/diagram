// An idle container's io wait is reported, not deciding: a container using 0.02 to 0.11 cores can show an io full avg60 of 3 to 7%,
// which is the host's io and not its own. Another container is busy on its CPU alone.

use serde_json::json;

use super::super::{decide, seen, Seen};

// The others of a sampler's row, each `(id, io full, cores)`.
fn row(others: &[(&str, [f64; 3], f64)]) -> serde_json::Value {
    let others: Vec<_> = others
        .iter()
        .map(|(id, io, cores)| json!({"id": id, "io_full": io, "cpu_cores": cores}))
        .collect();
    json!({"host": {"io_full": [1.0, 1.0, 1.0]}, "others": others})
}

// A real row of idle containers, the highest io full avg60 7.0% at 0.11 cores.
fn at_2204() -> serde_json::Value {
    row(&[
        ("278e6f894816", [0.0, 0.0, 0.0], 0.02),
        ("442119b53894", [0.0, 0.11, 0.34], 0.021),
        ("dc6e13224c48", [24.5, 6.95, 4.25], 0.108),
    ])
}

// A real row of idle containers, the highest io full avg60 3.4% at 0.02 cores.
fn at_2236() -> serde_json::Value {
    row(&[
        ("278e6f894816", [0.0, 0.0, 0.0], 0.026),
        ("442119b53894", [4.01, 3.4, 1.37], 0.02),
        ("dc6e13224c48", [0.0, 0.0, 0.18], 0.026),
    ])
}

// A history of `secs` of the one row, a sample every ten seconds.
fn hist(row: &serde_json::Value, end: u64, secs: u64) -> Vec<Seen> {
    (0..=secs / 10)
        .map(|i| seen(row, end - secs + i * 10, 2.0))
        .collect()
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn an_idle_container_s_io_wait_alone_steps_nothing_down() {
    for row in [at_2204(), at_2236()] {
        assert_eq!(seen(&row, 5, 2.0).busy, Vec::new());
        assert_eq!(decide(&hist(&row, 10_000, 600), 5, 5, None, 10), None);
    }
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn a_container_over_its_cpu_line_still_steps_down_its_io_reported() {
    let row = row(&[("dc6e13224c48", [24.5, 6.95, 4.25], 2.5)]);
    let step = decide(&hist(&row, 10_000, 30), 5, 5, None, 10).unwrap();
    assert_eq!(step.to, 4);
    assert_eq!(
        step.why,
        "another container (dc6e13224c48) busy: 2.50 cores (over 2), io full avg60 7.0% (reported only)"
    );
}
