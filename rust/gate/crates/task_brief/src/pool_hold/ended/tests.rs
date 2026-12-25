use l7r_lane::pool_hold::{ended::sweep, recorded, set_as, set_until};

use super::lines;

// The holds lifted are said by what ended them, once.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn the_holds_past_their_end_are_said_by_their_end_and_once() {
    let dir = l7r_base::tempdir::TempDir::new("hold-ended-said");
    let c: &std::path::Path = &dir;
    let run = ["run".to_owned()];
    let names = |n: &[&str]| n.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
    set_as(c, &names(&["9 T1"]), ("the list", "u"), (None, &run)).unwrap();
    set_until(c, &names(&["9 T2"]), ("a day", "u"), Some(1)).unwrap();
    set_as(c, &names(&["9 T3"]), ("the list", "u"), (None, &run)).unwrap();
    sweep(c, &recorded(c)).unwrap();
    assert_eq!(
        lines(c),
        "builder-next: 2 hold(s) lifted, past their end (run): 9 T1, 9 T3\nbuilder-next: 1 hold(s) lifted, past their end (1970-01-01T00:00:01Z): 9 T2\n"
    );
    assert_eq!(lines(c), "");
}
