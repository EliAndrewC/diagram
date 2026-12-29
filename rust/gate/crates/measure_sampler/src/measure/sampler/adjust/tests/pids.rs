// The process slots step the builder count down: past `karo_base::pids::DOWN_FRAC` of `pids.max` at once, and an up held until they
// have stayed under it for `PIDS_UP_S`.

use serde_json::{json, Value};

use super::super::{decide, seen, Seen};

// A calm row with the process slots at `current` of 2048.
fn row(current: u64) -> Value {
    json!({"host": {"io_full": [0.0, 0.0, 1.0]}, "others": [], "held": ["a", "b"],
        "slot_wait": {"per_tree_hour": 0.5}, "shared": {"used": 2_000_000_000_u64, "max": 10_737_418_240_u64},
        "pids": {"current": current, "max": 2048}})
}

fn hist(end: u64, secs: u64, current: impl Fn(u64) -> u64) -> Vec<Seen> {
    (0..=secs / 10)
        .map(|i| {
            let at = end - secs + i * 10;
            seen(&row(current(at)), at, 2.0)
        })
        .collect()
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn process_slots_past_their_fraction_step_down_at_once() {
    let h = hist(10_000, 1300, |at| if at == 10_000 { 1500 } else { 300 });
    let step = decide(&h, 4, 4, None, 10).unwrap();
    assert_eq!(step.to, 3);
    assert_eq!(
        step.why,
        "the container's process slots: 1500 of 2048 tasks in use (pids.current), over 0.7 of pids.max (1433)"
    );
    // under the line, or no limit read: no step down, and with the rest calm an up
    let calm = hist(10_000, 1300, |_| 300);
    assert_eq!(decide(&calm, 4, 4, None, 10), None);
    assert_eq!(decide(&calm, 3, 4, None, 10).unwrap().to, 4);
    let unread: Vec<Seen> = (0..=130)
        .map(|i| {
            seen(
                &json!({"host": {"io_full": [0.0, 0.0, 1.0]}, "pids": {"current": 1900}}),
                8_700 + i * 10,
                2.0,
            )
        })
        .collect();
    assert_eq!(decide(&unread, 4, 4, None, 10), None);
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn the_count_steps_back_up_only_once_the_process_slots_have_stayed_under_their_line() {
    // over the line five minutes ago, under since: no up yet
    let h = hist(10_000, 1300, |at| if at == 9_700 { 1500 } else { 300 });
    assert_eq!(decide(&h, 3, 4, None, 10), None);
    let h = hist(10_000, 1300, |at| if at == 9_300 { 1500 } else { 300 });
    let up = decide(&h, 3, 4, None, 10).unwrap();
    assert_eq!(up.to, 4);
    assert!(
        up.why
            .ends_with(" and process slots under 0.7 of pids.max for 10 min (300 of 2048 now)"),
        "{}",
        up.why
    );
}
