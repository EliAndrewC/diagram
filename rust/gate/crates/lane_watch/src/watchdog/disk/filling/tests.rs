// A disk that fills while its sweeps free next to nothing is a finding, for each disk once and then hourly.

use std::fmt::Write as _;

use l7r_base::tempdir::TempDir;
use serde_json::{json, Value};

use super::{found, Bounds, FALL_GB, KIND, TMP_LOW_GB};
use crate::dispatch::disk::LOW_GB;

const HOUR: f64 = 3600.0;
const BOUNDS: (f64, f64) = (3.0 * HOUR, HOUR);

// A sweep's line at `hour`: the gigabytes each disk was freed and has left.
fn sweep(hour: u32, image: (f64, f64), tmp: (f64, f64)) -> Value {
    json!({
        "utc": format!("2026-12-24T{hour:02}:00:00Z"),
        "freed": {"image": image.0 * 1e9, "tmp": tmp.0 * 1e9},
        "free_after": image.1 * 1e9,
        "tmp_free_after": tmp.1 * 1e9,
        "passed": {
            "image": {"largest": [{"folder": "b3", "bytes": 8.1e9, "why": "its own build runs"}], "unsized": 2},
            "tmp": {"largest": [], "unsized": 0},
        },
    })
}

// The findings at `hour` on a record of `lines`, the watchdog's log being `log`.
fn ask(lines: &[Value], log: &[Value], hour: f64) -> Vec<super::Finding> {
    let common = TempDir::new("watchdog-filling");
    std::fs::create_dir_all(common.join("l7r-lane")).unwrap();
    let text: String = lines.iter().fold(String::new(), |mut folded, l| {
        let _ = writeln!(folded, "{l}");
        folded
    });
    std::fs::write(common.join("l7r-lane/disk-sweep.jsonl"), text).unwrap();
    let now = l7r_base::iso::parse("2026-12-24T00:00:00Z").unwrap() + hour * HOUR;
    found(&common, log, now, BOUNDS, &Bounds::of(&|_| None))
}

// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn a_short_disk_its_sweep_did_not_relieve_is_said_with_its_space_and_what_was_passed_over() {
    let short = [sweep(10, (0.2, LOW_GB - 9.0), (0.0, 90.0))];
    let got = ask(&short, &[], 10.1);
    assert_eq!(got.len(), 1);
    for part in [
        "ended at 2026-12-24T10:00:00Z freed 0.2 GB of the image",
        "31.0 GB free, under 40 GB - ",
        "b3 8.1 GB (its own build runs); 2 more not sized",
    ] {
        assert!(got[0].line.contains(part), "{part}: {}", got[0].line);
    }
    // once an hour, counted from the first such sweep, whatever sweeps end meanwhile
    let said = json!({"event": "wake", "found": [{"kind": KIND, "evidence": got[0].evidence}]});
    let more = [short[0].clone(), sweep(11, (0.0, 30.0), (0.0, 90.0))];
    assert!(ask(&short, std::slice::from_ref(&said), 10.9).is_empty());
    assert_eq!(ask(&more, &[said], 11.1).len(), 1);
    // `/tmp` by its own bound
    let tmp = ask(
        &[sweep(10, (0.0, 90.0), (0.0, TMP_LOW_GB - 1.0))],
        &[],
        10.1,
    );
    assert!(tmp[0].line.contains("of /tmp, which") && tmp[0].line.contains("none sized - "));
}

// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn a_disk_with_room_is_said_only_once_it_falls_by_the_bound_over_the_last_sweeps() {
    let step = FALL_GB / 3.0 + 0.1;
    let falling: Vec<Value> = (0..4u32)
        .map(|i| sweep(10 + i, (0.0, 90.0 - step * f64::from(i)), (0.0, 90.0)))
        .collect();
    let got = ask(&falling, &[], 13.1);
    assert!(got[0].line.contains("down 10.3 GB over the last 3 sweeps"));
    assert!(!got[0].line.contains("under"));
    assert!(ask(&falling[..3], &[], 12.1).is_empty());
}

// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn a_sweep_that_freed_enough_an_old_one_and_a_line_without_the_figures_say_nothing() {
    assert!(ask(&[], &[], 10.0).is_empty());
    assert!(ask(&[sweep(10, (5.0, 9.0), (5.0, 9.0))], &[], 10.1).is_empty());
    let short = sweep(10, (0.0, 9.0), (0.0, 9.0));
    assert_eq!(ask(std::slice::from_ref(&short), &[], 10.1).len(), 2);
    // past the bound the missing sweep is what is said, and a clock behind the sweep's says nothing
    assert!(ask(std::slice::from_ref(&short), &[], 13.0).is_empty());
    assert!(ask(&[short], &[], 9.0).is_empty());
    assert!(ask(
        &[json!({"utc": "2026-12-24T10:00:00Z", "free_after": 1})],
        &[],
        10.1
    )
    .is_empty());
}
