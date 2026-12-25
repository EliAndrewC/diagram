use super::super::{recorded, set_as, set_until};
use super::{sweep, take, FILE};

// A hold past its end leaves the hold's file for the record, which is read once; one set again since it was read stays.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_hold_past_its_end_is_taken_out_and_said_once() {
    let dir = l7r_base::tempdir::TempDir::new("hold-ended");
    let c: &std::path::Path = &dir;
    let name = |n: &str| [n.to_owned()];
    set_until(c, &name("501 T1"), ("days of samples", "u"), Some(1)).unwrap();
    set_as(c, &name("501 T2"), ("the list", "u"), (None, &name("run"))).unwrap();
    set_until(c, &name("501 T3"), ("another day", "u"), Some(1)).unwrap();
    let past = recorded(c);
    set_until(
        c,
        &name("501 T3"),
        ("another day", "u"),
        Some(32_472_144_000),
    )
    .unwrap();
    sweep(c, &past).unwrap();
    let left: Vec<_> = recorded(c).into_iter().map(|h| h.name).collect();
    assert_eq!(left, ["501 T3"]);
    let said = |n: &str, e: &str| (n.to_owned(), e.to_owned());
    assert_eq!(
        take(c),
        [
            said("501 T1", "1970-01-01T00:00:01Z"),
            said("501 T2", "run")
        ]
    );
    sweep(c, &past).unwrap();
    assert!(take(c).is_empty() && !c.join(FILE).exists());
    // a record that cannot be written leaves the hold where it is
    std::fs::create_dir(c.join(FILE)).unwrap();
    assert!(sweep(c, &recorded(c)).unwrap_err().contains(FILE));
    assert_eq!(recorded(c).len(), 1);
}
