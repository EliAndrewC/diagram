//! The builder count's own step (461 T231) on fixture histories, and its record written where the queue's count reads it.

use serde_json::{json, Value};

use super::{decide, seen, Adjuster, Seen, Step, HOST_DOWN_S, HOST_UP_S, QUIET_S, STEP_GAP_S};
use l7r_shared::builder_auto;

/// A history of samples every ten seconds over `secs`, ending at `end`, each from `f`.
fn hist(end: u64, secs: u64, f: impl Fn(u64) -> Seen) -> Vec<Seen> {
    (0..=secs / 10).map(|i| f(end - secs + i * 10)).collect()
}

fn calm(at: u64) -> Seen {
    Seen {
        at,
        host300: Some(1.0),
        busy: Vec::new(),
    }
}

fn busy(at: u64) -> Seen {
    Seen {
        busy: vec![("d0f463e1a723".to_owned(), 16.5, 0.4)],
        ..calm(at)
    }
}

#[test]
fn another_busy_container_steps_down_at_once_but_never_under_two_nor_within_the_gap() {
    let h = hist(10_000, 30, busy);
    let step = decide(&h, 4, 4, None, 10).unwrap();
    assert_eq!(step.to, 3);
    assert_eq!(
        step.why,
        "another container (d0f463e1a723) busy: io full avg60 16.5% (over 3), 0.40 cores (over 2)"
    );
    assert_eq!(decide(&h, 2, 4, None, 10), None);
    assert_eq!(decide(&h, 3, 4, Some(10_000 - STEP_GAP_S + 10), 10), None);
    assert_eq!(
        decide(&h, 3, 4, Some(10_000 - STEP_GAP_S), 10).unwrap().to,
        2
    );
    // a ceiling of one: the floor is the ceiling, no step down
    assert_eq!(decide(&h, 1, 1, None, 10), None);
    assert_eq!(decide(&[], 4, 4, None, 10), None);
}

#[test]
fn the_host_s_io_steps_down_only_once_it_has_stayed_over_for_its_window() {
    let hot = |at| Seen {
        host300: Some(6.0),
        ..calm(at)
    };
    let h = hist(10_000, HOST_DOWN_S, hot);
    assert_eq!(
        decide(&h, 4, 4, None, 10),
        Some(Step {
            to: 3,
            why: "host io full avg300 over 5% for 10 min (6.0% now)".to_owned()
        })
    );
    // a history short of the window (a sampler just started), or one calm sample inside it: no step
    assert_eq!(decide(&h[h.len() / 2..], 4, 4, None, 10), None);
    let mut dip = h.clone();
    dip[5].host300 = Some(4.0);
    assert_eq!(decide(&dip, 4, 4, None, 10), None);
    // both at once: both said
    let both = hist(10_000, HOST_DOWN_S, |at| Seen {
        host300: Some(6.0),
        ..busy(at)
    });
    assert!(decide(&both, 4, 4, None, 10)
        .unwrap()
        .why
        .contains("; host io full"));
}

#[test]
fn the_count_steps_back_up_once_quiet_and_calm_for_their_windows_never_past_the_ceiling() {
    let h = hist(10_000, HOST_UP_S, calm);
    let up = decide(&h, 3, 4, None, 10).unwrap();
    assert_eq!(up.to, 4);
    assert!(
        up.why.starts_with("no other container busy for 10 min"),
        "{}",
        up.why
    );
    assert_eq!(decide(&h, 4, 4, None, 10), None);
    // calm for the quiet window but not the host's: no step
    assert_eq!(
        decide(
            &h[h.len() - usize::try_from(QUIET_S / 10 + 1).unwrap()..],
            3,
            4,
            None,
            10
        ),
        None
    );
    // the host between 3% and 5%: neither down nor up
    let mid = hist(10_000, HOST_UP_S, |at| Seen {
        host300: Some(4.0),
        ..calm(at)
    });
    assert_eq!(decide(&mid, 3, 4, None, 10), None);
    // a busy container inside the quiet window, gone now: no step up yet
    let mut was = h.clone();
    let n = was.len();
    was[n - 3] = busy(was[n - 3].at);
    assert_eq!(decide(&was, 3, 4, None, 10), None);
}

#[test]
fn a_row_is_read_for_its_host_and_its_busy_others() {
    let row = json!({"host": {"io_full": [1.0, 2.0, 7.5]}, "others": [
        {"id": "a", "io_full": [0.0, 1.0, 0.0], "cpu_cores": 0.5},
        {"id": "b", "io_full": [0.0, 3.5, 0.0]},
        {"id": "c", "cpu_cores": 2.5}]});
    assert_eq!(
        seen(&row, 5),
        Seen {
            at: 5,
            host300: Some(7.5),
            busy: vec![("b".to_owned(), 3.5, 0.0), ("c".to_owned(), 0.0, 2.5)]
        }
    );
    assert_eq!(
        seen(&json!({"others_unknown": "x"}), 5),
        Seen {
            at: 5,
            host300: None,
            busy: Vec::new()
        }
    );
}

#[test]
fn a_step_is_written_where_the_queue_reads_it_and_on_the_lane_s_log() {
    let dir = l7r_shared::tempdir::TempDir::new("adjust-write");
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    let mut a = Adjuster { hist: Vec::new() };
    let hot = json!({"host": {"io_full": [1.0, 2.0, 1.0]}, "others": [{"id": "d0f463e1a723", "io_full": [9.0, 9.0, 9.0]}]});
    let said = a.after(&common, &hot, 1_795_694_400, 4, 10).unwrap();
    assert_eq!(said, "2026-11-26T12:00:00Z builders 4 -> 3 (ceiling 4): another container (d0f463e1a723) busy: io full avg60 9.0% (over 3), 0.00 cores (over 2)");
    let rec = builder_auto::record(&common).unwrap();
    assert_eq!(
        (
            rec["count"].as_u64(),
            rec["from"].as_u64(),
            rec["at"].as_u64()
        ),
        (Some(3), Some(4), Some(1_795_694_400))
    );
    let lane: Value = serde_json::from_str(
        std::fs::read_to_string(l7r_shared::lane_log::write::path(&common))
            .unwrap()
            .trim(),
    )
    .unwrap();
    assert_eq!(
        (
            lane["event"].as_str(),
            lane["knob"].as_str(),
            lane["from"].as_str(),
            lane["to"].as_str()
        ),
        (Some("knob"), Some("builders-auto"), Some("4"), Some("3"))
    );
    assert_eq!(lane["figures"]["others"][0]["id"], "d0f463e1a723");
    // inside the gap: nothing; past it, still busy: down to the floor, and at the floor nothing more
    assert_eq!(a.after(&common, &hot, 1_795_694_410, 4, 10), None);
    assert!(a
        .after(&common, &hot, 1_795_694_400 + STEP_GAP_S, 4, 10)
        .unwrap()
        .contains("builders 3 -> 2"));
    assert_eq!(
        a.after(&common, &hot, 1_795_694_400 + 3 * STEP_GAP_S, 4, 10),
        None
    );
    // the history is kept to the longest window
    assert!(a.hist.first().unwrap().at >= 1_795_694_400 + 3 * STEP_GAP_S - HOST_UP_S - 10);
    // the lane's log unwritable: the step still lands, and its line says so
    let blocked = dir.join("blocked");
    std::fs::create_dir_all(&blocked).unwrap();
    std::fs::write(blocked.join("l7r-lane"), "a file where the folder goes").unwrap();
    let said = Adjuster { hist: Vec::new() }
        .after(&blocked, &hot, 1_795_694_400, 4, 10)
        .unwrap();
    assert!(said.contains(" (the lane's log: "), "{said}");
    assert_eq!(builder_auto::record(&blocked).unwrap()["count"], 3);
}
