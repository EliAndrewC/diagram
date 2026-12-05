//! The builder count's own step (461 T231) on fixture histories, and its record written where the queue's count reads it.

use serde_json::{json, Value};

use super::{
    decide, seen, Adjuster, Owed, Reason, Seen, Step, COMPILE_PEAK_GIB, HOST_DOWN_S, HOST_UP_S,
    MEM_LINE_DOWN_S, MEM_MARGIN_GIB, MEM_UP_S, QUIET_S, SLOT_DOWN_S, SLOT_LINE, SLOT_RATE_S,
    SLOT_UP_S, STEP_GAP_S,
};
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
        held: 3,
        slot: Some(0.5),
        mem: Some((2.6, 10.0)),
        pids: None,
        line: None,
    }
}

fn busy(at: u64) -> Seen {
    Seen {
        busy: vec![("d0f463e1a723".to_owned(), 16.5, 2.4)],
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
        "another container (d0f463e1a723) busy: 2.40 cores (over 2), io full avg60 16.5% (reported only)"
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
            why: "host io full avg300 over 5% for 10 min (6.0% now)".to_owned(),
            owed: Owed::of(Reason::Host, 1)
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
        // b's io wait alone is reported, not busy (470 T144)
        {"id": "b", "io_full": [0.0, 3.5, 0.0]},
        {"id": "c", "cpu_cores": 2.5}]});
    assert_eq!(
        seen(&row, 5),
        Seen {
            at: 5,
            host300: Some(7.5),
            busy: vec![("c".to_owned(), 0.0, 2.5)],
            held: 0,
            slot: None,
            mem: None,
            pids: None,
            line: None,
        }
    );
    assert_eq!(
        seen(&json!({"others_unknown": "x"}), 5),
        Seen {
            at: 5,
            host300: None,
            busy: Vec::new(),
            held: 0,
            slot: None,
            mem: None,
            pids: None,
            line: None,
        }
    );
}

#[test]
fn a_step_is_written_where_the_queue_reads_it_and_on_the_lane_s_log() {
    let dir = l7r_shared::tempdir::TempDir::new("adjust-write");
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    let mut a = Adjuster::new();
    let mut hot = json!({"host": {"io_full": [1.0, 2.0, 1.0]}, "others": [{"id": "d0f463e1a723", "io_full": [9.0, 9.0, 9.0], "cpu_cores": 3.0}]});
    let said = a.after(&common, &mut hot, 1_795_694_400, 4, 10).unwrap();
    assert_eq!(said, "2026-11-26T12:00:00Z builders 4 -> 3 (ceiling 4): another container (d0f463e1a723) busy: 3.00 cores (over 2), io full avg60 9.0% (reported only)");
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
    assert_eq!(a.after(&common, &mut hot, 1_795_694_410, 4, 10), None);
    assert!(a
        .after(&common, &mut hot, 1_795_694_400 + STEP_GAP_S, 4, 10)
        .unwrap()
        .contains("builders 3 -> 2"));
    assert_eq!(
        a.after(&common, &mut hot, 1_795_694_400 + 3 * STEP_GAP_S, 4, 10),
        None
    );
    // the history is kept to the longest window
    assert!(a.hist.first().unwrap().at >= 1_795_694_400 + 3 * STEP_GAP_S - HOST_UP_S - 10);
    // the lane's log unwritable: the step still lands, and its line says so
    let blocked = dir.join("blocked");
    std::fs::create_dir_all(&blocked).unwrap();
    std::fs::write(blocked.join("l7r-lane"), "a file where the folder goes").unwrap();
    let said = Adjuster::new()
        .after(&blocked, &mut hot, 1_795_694_400, 4, 10)
        .unwrap();
    assert!(said.contains(" (the lane's log: "), "{said}");
    assert_eq!(builder_auto::record(&blocked).unwrap()["count"], 3);
}

fn slotted(at: u64, rate: Option<f64>) -> Seen {
    Seen {
        slot: rate,
        ..calm(at)
    }
}

#[test]
fn build_slot_waits_over_the_line_for_their_window_step_down_one() {
    let over = SLOT_LINE + 6.0;
    let h = hist(10_000, SLOT_DOWN_S, |at| slotted(at, Some(over)));
    assert_eq!(
        decide(&h, 4, 4, None, 10),
        Some(Step {
            to: 3,
            why: format!(
                "build-slot waits over {SLOT_LINE} min a tree-hour for 10 min ({over:.1} now)"
            ),
            owed: Owed::of(Reason::Slot, 1)
        })
    );
    // never under two, nor within the gap
    assert_eq!(decide(&h, 2, 4, None, 10), None);
    assert_eq!(decide(&h, 4, 4, Some(10_000 - 10), 10), None);
    // a history short of the window, or one sample under the line inside it: no step
    assert_eq!(decide(&h[h.len() / 2..], 4, 4, None, 10), None);
    let mut dip = h.clone();
    dip[4].slot = Some(SLOT_LINE - 0.5);
    assert_eq!(decide(&dip, 4, 4, None, 10), None);
    // no tree held (no reading) is not over
    let none = hist(10_000, SLOT_DOWN_S, |at| slotted(at, None));
    assert_eq!(decide(&none, 4, 4, None, 10), None);
    // with the host's io too: both said
    let both = hist(10_000, HOST_DOWN_S.max(SLOT_DOWN_S), |at| Seen {
        host300: Some(6.0),
        ..slotted(at, Some(over))
    });
    let why = decide(&both, 4, 4, None, 10).unwrap().why;
    assert!(why.starts_with("host io full") && why.contains("; build-slot waits over"),);
}

#[test]
fn the_count_steps_back_up_only_once_the_slot_waits_have_stayed_under_the_line() {
    let h = hist(10_000, HOST_UP_S, calm);
    let up = decide(&h, 3, 4, None, 10).unwrap();
    assert!(
        up.why.contains(&format!(
            "build-slot waits under {SLOT_LINE} min a tree-hour for 10 min (0.5 now) and "
        )),
        "{}",
        up.why
    );
    // one sample over the line inside the up window: no step up, and none down (not held over)
    let mut was = h.clone();
    let n = was.len();
    was[n - usize::try_from(SLOT_UP_S / 10).unwrap() + 2].slot = Some(SLOT_LINE + 1.0);
    assert_eq!(decide(&was, 3, 4, None, 10), None);
    // over the line earlier than the up window: up
    was[n - usize::try_from(SLOT_UP_S / 10).unwrap() - 5].slot = Some(SLOT_LINE + 1.0);
    was[n - usize::try_from(SLOT_UP_S / 10).unwrap() + 2].slot = Some(0.0);
    assert_eq!(decide(&was, 3, 4, None, 10).unwrap().to, 4);
    // no tree held (no reading) does not hold the count low
    let empty = hist(10_000, HOST_UP_S, |at| slotted(at, None));
    assert!(decide(&empty, 3, 4, None, 10)
        .unwrap()
        .why
        .contains("(none now) and "));
}

/// The clone `common` with a pool of `trees` (each held by `461 T1`) and an event log `log` holding `lines`.
fn pool_with(common: &std::path::Path, trees: &[&str]) {
    std::fs::create_dir_all(common.join("l7r-events")).unwrap();
    let trees: Vec<Value> = trees
        .iter()
        .map(|t| json!({"tree": format!("/c/{t}"), "feature": "461", "tasks": ["T1"], "since": ""}))
        .collect();
    std::fs::write(
        common.join(l7r_shared::builder_pool::FILE),
        json!({ "trees": trees }).to_string(),
    )
    .unwrap();
}

fn wait_line(tree: &str, t0: &str, t1: &str, scratch: bool) -> String {
    let mut v = json!({"ev": "Phase", "src": "rust", "step": "slot-wait", "t0": t0, "t1": t1, "clone": format!("/c/{tree}")});
    if scratch {
        v["scratch"] = Value::Bool(true);
    }
    format!("{v}\n")
}

fn append(path: &std::path::Path, text: &str) {
    use std::io::Write as _;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    f.write_all(text.as_bytes()).unwrap();
}

#[test]
fn a_sample_reads_the_pool_trees_slot_waits_a_tree_hour_from_the_event_logs_as_they_grow() {
    // 2026-11-26T12:00:00Z
    let t = 1_795_694_400;
    let dir = l7r_shared::tempdir::TempDir::new("adjust-slots");
    let common = dir.join("git");
    pool_with(&common, &["c-t1", "c-t2"]);
    let log = common.join("l7r-events/461-landing-lane.jsonl");
    // a wait written before the sampler started is not read back (the logs are about 150 MB)
    append(
        &log,
        &wait_line(
            "c-t1",
            "2026-11-26T11:59:00Z",
            "2026-11-26T11:59:50Z",
            false,
        ),
    );
    let mut a = Adjuster::new();
    let mut row = json!({"held": ["461 T1", "461 T2"]});
    a.after(&common, &mut row, t, 4, 10);
    assert_eq!(row["slot_wait"]["wait_min"], 0.0);
    // within the window: a pool tree's two minutes, plus half of one straddling the window's start; the lane's tree, a scratch
    // hold, another event and a line not yet ended are not counted - in a new log as in the old
    append(
        &log,
        &wait_line(
            "c-t1",
            "2026-11-26T12:00:10Z",
            "2026-11-26T12:02:10Z",
            false,
        ),
    );
    append(
        &log,
        &wait_line(
            "diagram-backlog-lane",
            "2026-11-26T12:00:10Z",
            "2026-11-26T12:09:10Z",
            false,
        ),
    );
    append(
        &log,
        &wait_line("c-t2", "2026-11-26T12:00:10Z", "2026-11-26T12:09:10Z", true),
    );
    append(
        &log,
        "{\"ev\":\"Phase\",\"step\":\"build\",\"note\":\"slot-wait\"}\n",
    );
    let other = common.join("l7r-events/464-three-tiers.jsonl");
    append(
        &other,
        &wait_line(
            "c-t2",
            "2026-11-26T11:59:00Z",
            "2026-11-26T12:01:00Z",
            false,
        ),
    );
    append(
        &other,
        "{\"ev\":\"Phase\",\"step\":\"slot-wait\",\"t0\":\"2026-11-26T12:00:00Z\"",
    );
    let mut at = t;
    for _ in 0..60 {
        at += 10;
        row = json!({"held": ["461 T1", "461 T2"]});
        a.after(&common, &mut row, at, 4, 10);
    }
    // 10 min of samples at two trees: 1/3 tree-hour; the waits inside the window from 12:00:00 to 12:10:00: 2 + 1 min
    let r = &row["slot_wait"];
    assert_eq!(r["wait_min"], 3.0, "{r}");
    assert_eq!(
        r["tree_h"].as_f64().map(|h| (h * 3.0 * 100.0).round()),
        Some(100.0),
    );
    assert_eq!(r["per_tree_hour"].as_f64().map(f64::round), Some(9.0),);
    assert_eq!(r["line"], SLOT_LINE);
    assert_eq!(a.hist.last().unwrap().slot, r["per_tree_hour"].as_f64());
    // the half line ended: read once it is whole; ten seconds on, the window from 12:00:10 holds 120 + 50 + 50 s of the three
    append(
        &other,
        ",\"t1\":\"2026-11-26T12:01:00Z\",\"clone\":\"/c/c-t2\"}\n",
    );
    row = json!({"held": ["461 T1", "461 T2"]});
    a.after(&common, &mut row, at + 10, 4, 10);
    assert_eq!(row["slot_wait"]["wait_min"], 220.0 / 60.0,);
    // past the window the waits are gone; no tree held is no reading
    row = json!({"held": []});
    let late = at + SLOT_RATE_S + 200;
    a.hist.clear();
    a.after(&common, &mut row, late, 4, 10);
    assert_eq!(row["slot_wait"]["per_tree_hour"], Value::Null);
    assert_eq!(row["slot_wait"]["wait_min"], 0.0);
    assert_eq!(a.hist.last().unwrap().slot, None);
}

#[test]
fn a_step_on_slot_waits_records_their_figures() {
    let dir = l7r_shared::tempdir::TempDir::new("adjust-slot-step");
    let common = dir.join("git");
    pool_with(&common, &["c-t1"]);
    let t = 1_795_694_400;
    let mut a = Adjuster::new();
    // the sampler's first sample: the logs' ends taken
    assert_eq!(
        a.after(
            &common,
            &mut json!({"held": []}),
            t - SLOT_DOWN_S - 10,
            4,
            10
        ),
        None
    );
    for i in 0..SLOT_DOWN_S / 10 {
        a.hist.push(Seen {
            at: t - SLOT_DOWN_S + i * 10,
            slot: Some(SLOT_LINE * 3.0),
            ..calm(0)
        });
    }
    // the sample now reads the wait written since: one of three trees waited four minutes of the last ten
    append(
        &common.join("l7r-events/461-landing-lane.jsonl"),
        &wait_line(
            "c-t1",
            "2026-11-26T11:55:00Z",
            "2026-11-26T11:59:00Z",
            false,
        ),
    );
    let mut row = json!({"held": ["461 T1", "461 T2", "461 T3"]});
    let said = a.after(&common, &mut row, t, 4, 10).unwrap();
    assert!(said.contains("builders 4 -> 3 (ceiling 4): build-slot waits over"),);
    let rec = builder_auto::record(&common).unwrap();
    let fig = &rec["figures"]["slot_wait"];
    assert_eq!(
        (fig["line"].as_f64(), fig["wait_min"].as_f64()),
        (Some(SLOT_LINE), Some(4.0)),
    );
    // 600 s of three trees: half a tree-hour, so 8 min a tree-hour
    assert_eq!(fig["per_tree_hour"].as_f64().map(f64::round), Some(8.0),);
}

#[test]
fn a_log_is_read_only_by_its_whole_lines_and_again_from_its_start_once_rewritten_shorter() {
    let dir = l7r_shared::tempdir::TempDir::new("adjust-slot-logs");
    let common = dir.join("git");
    pool_with(&common, &["c-t1"]);
    let mut w = super::slots::Waits::default();
    w.scan(&common);
    let log = common.join("l7r-events/461-landing-lane.jsonl");
    let line = wait_line(
        "c-t1",
        "2026-11-26T12:00:00Z",
        "2026-11-26T12:01:00Z",
        false,
    );
    // a first line not yet ended: nothing taken
    append(&log, line.trim_end());
    w.scan(&common);
    assert!(w.waits.is_empty());
    append(&log, "\n");
    // a torn line naming a wait is no wait
    append(&log, "{\"step\":\"slot-wait\",\"t0\n");
    w.scan(&common);
    assert_eq!(w.waits.len(), 1);
    // rewritten shorter: read from its start
    std::fs::write(&log, "{}\n").unwrap();
    w.scan(&common);
    append(&log, &line);
    w.scan(&common);
    assert_eq!(w.waits.len(), 2);
    assert!((w.within(1_795_694_400.0, 1_795_694_430.0) - 60.0).abs() < 1e-6);
    w.prune(1_795_694_461.0);
    assert!(w.waits.is_empty());
}

/// A calm sample whose shared cap holds `used` of 10 GiB.
fn filled(at: u64, used: f64) -> Seen {
    Seen {
        mem: Some((used, 10.0)),
        ..calm(at)
    }
}

#[test]
fn the_shared_memory_cap_short_of_a_compile_s_peak_and_margin_steps_down_at_once_and_back_up_once_it_has_room(
) {
    // 461 T257: 2026-11-30 12:45:28Z, character-sheet 8.3 GB of the containers' 10.0 GB cap (memwatch: 9.8 in use)
    let line = COMPILE_PEAK_GIB + MEM_MARGIN_GIB;
    let full = hist(10_000, 30, |at| filled(at, 9.8));
    let step = decide(&full, 4, 4, None, 10).unwrap();
    assert_eq!(step.to, 3);
    assert_eq!(
        step.why,
        format!("the containers' shared memory cap: 9.80 of 10.00 GiB in use (anon + kernel), 0.20 GiB of room, under a compile's peak {COMPILE_PEAK_GIB} + margin {MEM_MARGIN_GIB} GiB")
    );
    // never under the floor, never within the gap
    assert_eq!(decide(&full, 2, 4, None, 10), None);
    assert_eq!(
        decide(&full, 3, 4, Some(10_000 - STEP_GAP_S + 10), 10),
        None
    );
    // just over the line: no step down; just under: one
    let room_at = |r: f64| hist(10_000, 30, move |at| filled(at, 10.0 - r));
    assert_eq!(decide(&room_at(line + 0.01), 4, 4, None, 10), None);
    assert_eq!(decide(&room_at(line - 0.01), 4, 4, None, 10).unwrap().to, 3);
    // back up only once the room has held for its window: one tight sample inside it holds the count
    let h = hist(10_000, HOST_UP_S, calm);
    const { assert!(MEM_UP_S <= HOST_UP_S) };
    assert_eq!(decide(&h, 3, 4, None, 10).unwrap().to, 4);
    let mut was = h.clone();
    let n = was.len();
    was[n - 3] = filled(was[n - 3].at, 9.8);
    assert_eq!(decide(&was, 3, 4, None, 10), None);
    let why = decide(&h, 3, 4, None, 10).unwrap().why;
    let want = "shared memory room over 3.04 GiB for 10 min (7.40 GiB now)";
    assert!(why.contains(want), "{why}");
    // an unread cap (host-diag down, an older sample) holds nothing low
    let unread = hist(10_000, HOST_UP_S, |at| Seen {
        mem: None,
        ..calm(at)
    });
    assert_eq!(decide(&unread, 3, 4, None, 10).unwrap().to, 4);
    assert!(decide(&unread, 3, 4, None, 10)
        .unwrap()
        .why
        .contains("(unread now)"));
}

#[test]
fn a_row_s_shared_cap_is_read_in_gib_and_a_step_on_it_records_its_figures() {
    let row = json!({"shared": {"max": 10_737_418_240_u64, "used": 10_522_669_875_u64}});
    let s = seen(&row, 5);
    let (used, max) = s.mem.unwrap();
    let near = (max - 10.0).abs() < 1e-9 && (used - 9.8).abs() < 1e-6;
    assert!(near, "{used} {max}");
    assert_eq!(seen(&json!({"shared": {"used": 1}}), 5).mem, None);
    let dir = l7r_shared::tempdir::TempDir::new("adjust-mem");
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    let mut a = Adjuster::new();
    let mut tight = json!({"host": {"io_full": [1.0, 2.0, 1.0]}, "others": [], "shared": {"max": 10_737_418_240_u64, "used": 10_522_669_875_u64}});
    let said = a.after(&common, &mut tight, 1_795_694_400, 4, 10).unwrap();
    let want = "builders 4 -> 3 (ceiling 4): the containers' shared memory cap: 9.80 of 10.00 GiB";
    assert!(said.contains(want), "{said}");
    let rec = builder_auto::record(&common).unwrap();
    assert_eq!(rec["figures"]["shared"]["used"], 10_522_669_875_u64);
}

mod host_report_only;
mod idle_io;
mod mirror;
mod pids;
mod reasons;
mod report_only;

/// A calm sample whose handout reading is `used` GiB against a 4.19 GiB line, a fixture value: the line 470 T41 set at 0.6 of 10 GiB less both runners' 0.97e9 bytes reserved, kept
/// though 470 T69's 0.7 puts the live line at 5.19 - the step judges a reading against whatever line the sample carries.
fn lined(at: u64, used: f64) -> Seen {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a test's GiB figure"
    )]
    let used = (used * 1_073_741_824.0) as u64;
    Seen {
        line: Some((used, 4_502_450_944)),
        ..calm(at)
    }
}

/// THE HANDOUT'S LINE HELD AGAINST RUNNING BUILDERS (470 T38): at 2026-12-02 about 09:43 laptop time memguard killed the tier
/// runner at 9.0 GB in use with five builders running, the handout line held only for new trees.
#[test]
fn a_reading_past_the_handout_line_for_its_window_steps_down_one_and_holds_the_count_up() {
    // RED FIRST: past the line for its window, no step - the shared cap's room (2.6 of 10 GiB) is wide
    let past = hist(10_000, MEM_LINE_DOWN_S, |at| lined(at, 5.0));
    let step = decide(&past, 4, 4, None, 10).unwrap();
    assert_eq!(step.to, 3);
    assert_eq!(
        step.why,
        "the handout's memory reading past its line for 3 min: 5.00 of a 4.19 GiB line (0.7 of the cap less the lane gate's and tier's unheld peaks, 470 T38)"
    );
    // a passing peak: one sample under it inside the window steps nothing
    let mut brief = past.clone();
    brief[2] = lined(brief[2].at, 2.0);
    assert_eq!(decide(&brief, 4, 4, None, 10), None);
    // a history short of the window steps nothing
    assert_eq!(
        decide(
            &hist(10_000, MEM_LINE_DOWN_S - 30, |at| lined(at, 5.0)),
            4,
            4,
            None,
            10
        ),
        None
    );
    // up only once the reading has stayed under its line too
    let calm_h = hist(10_000, HOST_UP_S, |at| lined(at, 2.0));
    assert_eq!(decide(&calm_h, 3, 4, None, 10).unwrap().to, 4);
    let mut once = calm_h.clone();
    let n = once.len();
    once[n - 3] = lined(once[n - 3].at, 5.0);
    assert_eq!(decide(&once, 3, 4, None, 10), None);
    // the row's mem_use read as the reading and its line
    let row = json!({"mem_use": {"used": 5, "max": 10, "from": "own", "line": 4, "reserve": 2}});
    assert_eq!(seen(&row, 1).line, Some((5, 4)));
}
