// What a batch's fix-up fixed, and a red only in it, on a bare directory's log (491 T11; 468 T119).

use l7r_base::tempdir::TempDir;
use serde_json::json;

use super::super::tests::{entry, lane, strings};
use super::*;

const ID: &str = "lane-9";

// Batch lane-9 with its fix-up asked for `a lint` and `b lint` and arrived, the run after it red in `again`.
fn arrived(tag: &str, again: &[&str]) -> TempDir {
    let dir = TempDir::new(tag);
    let repair = entry(dir.path(), &["a lint", "b lint"]);
    let l = lane(dir.path());
    for (event, fields) in [
        ("batch", json!({"batch": ID})),
        ("fixup", json!({"batch": ID, "n": 1, "repair": repair})),
        ("fixed", json!({"batch": ID, "commit": "c0ffee", "code": 0})),
        ("run", json!({"batch": ID, "n": 2, "red": again})),
    ] {
        l.append(event, &fields).unwrap();
    }
    dir
}

#[test]
fn the_units_asked_less_those_red_again_are_fixed_and_a_dropped_fix_up_fixed_none() {
    let dir = arrived("lane-fixed-units", &["b lint", "c test"]);
    let l = lane(dir.path());
    assert_eq!(units(&l, ID), ["a lint"]);
    assert!(units(&l, "lane-8").is_empty());
    l.append(
        "fixed",
        &json!({"batch": ID, "commit": "c0ffee", "code": 1}),
    )
    .unwrap();
    assert!(units(&l, ID).is_empty());
}

// Lane-125's shape: a set red only in what the fix-up fixed blames no change; any other unit beside it is read as before.
#[test]
fn a_red_only_in_what_the_fix_up_fixed_blames_no_change() {
    let dir = arrived("lane-fixed-unblamed", &[]);
    let l = lane(dir.path());
    let read = |red: &[&str]| unblamed(&l, ID, "0123456789ab", &strings(red), "at.log");
    let said = read(&["a lint"]).unwrap();
    assert!(
        said.contains("(develop's snapshot 0123456789) red only in what its fix-up fixed (a lint)")
    );
    let named = said.contains("nothing ejected") && said.ends_with("at.log");
    assert!(named, "{said}");
    assert_eq!(read(&["a lint", "c test"]), None);
    assert_eq!(read(&[]), None);
}
