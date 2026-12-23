// The hand-ins' turns (501 T91): the line kept in the order they came, a killed hand-in's ticket stopping nobody, and the ways one
// goes on without a turn. Each catches a hand-in that starts while another applies, or one held up by a hand-in that has ended.

use std::path::Path;
use std::sync::mpsc::channel;
use std::time::Duration;

use l7r_base::tempdir::TempDir;

use super::*;

fn tickets(common: &Path) -> Vec<String> {
    let all = std::fs::read_dir(common.join(DIR)).unwrap().flatten();
    let mut names: Vec<String> = all
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n != LOCK)
        .collect();
    names.sort();
    names
}

#[test]
fn hand_ins_go_on_one_at_a_time_in_the_order_they_came() {
    let dir = TempDir::new("hand-in-turn");
    let common = dir.path();
    let first = taken(common).unwrap();
    let (tell, told) = channel();
    std::thread::scope(|s| {
        for n in 2..=3 {
            let tell = tell.clone();
            s.spawn(move || {
                let turn = taken(common);
                tell.send((n, turn.is_some(), tickets(common))).unwrap();
            });
            // the next one comes once this one stands in line
            while tickets(common).len() < n {
                std::thread::sleep(Duration::from_millis(2));
            }
        }
        assert!(told.try_recv().is_err());
        drop(first);
    });
    let said: Vec<_> = told.try_iter().collect();
    let names = |all: &[&str]| all.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
    assert_eq!(said[0], (2, true, names(&["2", "3"])));
    assert_eq!((said[1].0, said[1].1), (3, true));
    assert!(tickets(common).is_empty());
}

// The third hand-in, already past the first's ticket and waiting for the second, does not hold the second up. Seen wrong on this
// task's first code (2026-12-22): it kept the first ticket's lock, and both waited until the test run was killed at 900 s.
#[test]
fn a_hand_in_waiting_for_the_one_before_it_holds_that_one_up_for_nothing() {
    let dir = TempDir::new("hand-in-turn-between");
    let line = dir.path().join(DIR);
    let (first, _) = ticket(&line).unwrap();
    let (second, before_second) = ticket(&line).unwrap();
    let (_third, before_third) = ticket(&line).unwrap();
    drop(first);
    std::thread::scope(|s| {
        let third = s.spawn(|| ended(before_third, 20));
        // time for the third to take the first's lock
        std::thread::sleep(Duration::from_millis(50));
        assert!(ended(before_second, 5));
        drop(second);
        assert!(third.join().unwrap());
    });
}

#[test]
fn a_killed_hand_in_s_ticket_stops_nobody_and_its_number_is_not_given_again() {
    let dir = TempDir::new("hand-in-turn-stale");
    std::fs::create_dir_all(dir.path().join(DIR)).unwrap();
    std::fs::write(dir.path().join(DIR).join("7"), "").unwrap();
    let _turn = taken_within(dir.path(), 0).unwrap();
    assert_eq!(tickets(dir.path()), ["7", "8"]);
}

#[test]
fn a_hand_in_goes_on_without_a_turn_past_its_wait_inside_another_or_with_no_line() {
    let dir = TempDir::new("hand-in-turn-none");
    let common = dir.path();
    let first = taken(common);
    assert!(first.is_some());
    // one run inside it, on its thread, waits for none
    assert!(taken(common).is_none());
    // one behind it that waited its time out leaves no ticket
    let past = std::thread::scope(|s| s.spawn(|| taken_within(common, 0).is_none()).join());
    assert!(past.unwrap());
    assert_eq!(tickets(common), ["1"]);
    drop(first);
    assert!(taken(common).is_some());
    // no line can be kept where its directory is a file
    let file = common.join("a-file");
    std::fs::write(&file, "").unwrap();
    assert!(taken(&file).is_none());
}
