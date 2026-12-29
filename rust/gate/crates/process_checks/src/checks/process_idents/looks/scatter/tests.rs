// A mean judged with its scatter: how it is read, which misses it lets off, and what is counted of them afterwards.

use karo_lane_facts::watch_filing::waiting;
use serde_json::json;

use super::super::take::counted as on_record;
use super::super::tests::{at, records, trigger, world};
use super::*;

// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
// Would catch the error of another number taken for this one's, and one read out of a line that prints none.
#[test]
fn the_error_is_read_right_behind_its_own_number() {
    let row = "| a | 1.25 | 84.62 ± 7.91 |\n| b | 2.00 | 3.00 |\n| c | 2.1% ± 0.31 |\n";
    assert_eq!(beside(row, r"a \| [0-9.]+ \| ([0-9.]+)"), Some(7.91));
    assert_eq!(beside(row, r"c \| ([0-9.]+)%"), Some(0.31));
    let list = "BY CAUSE: news 1.0 ± 0.71, session 0.0 ± 0.50\n";
    assert_eq!(beside(list, "news ([0-9.]+)"), Some(0.71));
    for none in [
        r"a \| ([0-9.]+)",
        r"b \| [0-9.]+ \| ([0-9.]+)",
        "d ([0-9]+)",
        "(",
    ] {
        assert_eq!(beside(row, none), None, "{none}");
    }
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
// Would catch S2538's miss filed again, a miss far past its line let off, and one let off at the last look or as ongoing damage.
#[test]
fn a_miss_within_its_scatter_is_no_miss_until_the_last_look() {
    use Stands::{CannotTell, Damage, Good, Missed};
    let (above, below) = (json!({"above": 130}), json!({"below": 130}));
    for (how, f, n, x, error, want) in [
        (Missed, &above, 1, 138.92, 21.7, CannotTell),
        (Missed, &above, 2, 138.92, 21.7, CannotTell),
        (Missed, &above, 3, 138.92, 21.7, Missed),
        (Missed, &above, 1, 138.92, 4.0, Missed),
        (Missed, &below, 1, 121.0, 21.7, CannotTell),
        (Missed, &below, 1, 80.0, 21.7, Missed),
        (Damage, &above, 1, 261.0, 90.0, Damage),
        (Good, &above, 1, 129.0, 21.7, Good),
        (Missed, &json!({}), 1, 1.0, 21.7, Missed),
    ] {
        assert_eq!(weighed(how, f, n, x, error), want, "{how:?} {f} {n} {x}");
    }
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
// Would catch a look that files a miss its own command says is within its scatter, one that keeps no error on record, and a real miss
// let off for good.
#[test]
fn a_look_files_no_miss_within_its_scatter_and_the_next_one_judges_it() {
    let mut t = trigger("T1");
    t["figures"]["works"]["ongoing"] = json!(false);
    let dir = world("looks-scatter", &[t]);
    at(&dir, 3.0, "N 4 ± 0.8").unwrap();
    let first = records(&dir)[0]["figures"].clone();
    assert_eq!(first["works"]["stands"], "cannottell");
    assert_eq!(first["works"][ERROR], 0.8);
    assert!(first["used"][ERROR].is_null());
    assert!(waiting(&dir.join(".git")).is_empty());
    at(&dir, 72.0, "N 4 ± 0.2").unwrap();
    assert_eq!(waiting(&dir.join(".git")).len(), 1);
    let count = on_record(&dir).stdout;
    let said = count.contains(" SCATTERED 2 LETOFF 1 TURNED 0 BORNE 1 ");
    assert!(said, "{count}");
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
// Would catch a false alarm not counted as one, and the looks of two changes or two figures taken for one another's.
#[test]
fn a_miss_that_a_later_look_found_good_is_counted() {
    let look = |task: &str, name: &str, how: &str| json!({"task": task, "rule": "A.one", "figures": {name: {"stands": how, "error": 1.0}}});
    let all = [
        look("T1", "works", "missed"),
        look("T2", "works", "good"),
        look("T1", "unbroken", "good"),
        look("T1", "works", "good"),
        json!({"task": "T1", "rule": "A.one", "figures": {"works": {"stands": "missed"}}}),
    ];
    assert_eq!(counted(&all), "SCATTERED 4 LETOFF 0 TURNED 1 BORNE 0");
}
