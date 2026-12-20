// Feature 472 T35: every `slot-wait` line of the window reconciled in the footnote - booked, tied to no run, or counted once.

use super::super::where_time::columns::Runs;
use super::slots::note;

#[test]
fn every_slot_wait_line_is_said_where_booked_loose_or_counted_once() {
    let runs = Runs {
        // inside: 60 + 60 + 120 (one cut at the window's end to 60); outside: before the window
        waits: vec![(100.0, 160.0), (130.0, 190.0), (940.0, 1060.0), (0.0, 50.0)],
        loose_waits: vec![(940.0, 1060.0)],
        ..Runs::default()
    };
    let got = note(&runs, 90.0, (60.0, 1000.0));
    assert!(got.contains("3 `slot-wait` lines, 3.0 min summed"), "{got}");
    let booked = "1.5 min booked as `waiting on a build slot`";
    assert!(got.contains(booked), "{got}");
    let loose = "1.0 min of 1 line tied to no run and no task";
    assert!(got.contains(loose), "{got}");
    assert!(got.contains("the other 0.5 min"), "{got}");
    // no waits in the window: no note
    assert_eq!(note(&runs, 0.0, (2000.0, 3000.0)), "");
}
