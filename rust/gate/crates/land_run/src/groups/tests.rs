// `F=` and `T=` read as groups.

use std::path::PathBuf;

use super::{named, of, parse, plain, Group};

fn ids(t: &[&str]) -> Vec<String> {
    t.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn one_feature_takes_every_task_as_written() {
    assert_eq!(
        parse("461", &ids(&["T01", "T02"])),
        Ok(vec![("461".to_owned(), ids(&["T01", "T02"]))])
    );
    // the same feature named twice is one feature, and its tasks are left as they stand
    assert_eq!(
        parse(" 461 461 ", &ids(&["T01"])),
        Ok(vec![("461".to_owned(), ids(&["T01"]))])
    );
    let d = PathBuf::from("/r/specs/open/features/461-x");
    let one = of(vec![("461".to_owned(), ids(&["T01", "T02"]), d.clone())]);
    assert_eq!(one, vec![Group::one(&d, &ids(&["T01", "T02"]))]);
    assert_eq!(named(&one), ids(&["T01", "T02"]));
}

#[test]
fn several_features_take_their_tasks_by_feature_in_f_s_order() {
    let asked = ids(&["462:T01", "461:T01", "462:T02", "462:T01"]);
    let parsed = parse("461,462", &asked).unwrap();
    assert_eq!(
        parsed,
        vec![
            ("461".to_owned(), ids(&["T01"])),
            ("462".to_owned(), ids(&["T01", "T02"]))
        ]
    );
    let groups = of(parsed
        .into_iter()
        .map(|(f, t)| {
            let d = PathBuf::from(format!("/r/specs/open/features/{f}-x"));
            (f, t, d)
        })
        .collect());
    assert_eq!(groups[1].prefix, "462:");
    assert_eq!(groups[1].token("T02"), "462:T02");
    assert_eq!(named(&groups), ids(&["461:T01", "462:T01", "462:T02"]));
    assert_eq!(plain(&groups), ids(&["T01", "T01", "T02"]));
}

#[test]
fn a_task_of_no_named_feature_and_a_feature_of_no_task_are_refused_with_the_form() {
    let form = "in a landing of several features each task is <feature>:<task>, the feature as F= names it (make land F=\"461 462\" T=\"461:T01 ...\")";
    for bad in ["T01", "463:T01", "462:"] {
        let why = parse("461 462", &ids(&["461:T01", bad])).unwrap_err();
        assert_eq!(why, format!("land: refused - T= names `{bad}`: {form}"));
    }
    let why = parse("461 462", &ids(&["461:T01"])).unwrap_err();
    assert_eq!(
        why,
        format!("land: refused - F= names 462 and T= names no task of it: {form}")
    );
}

// A landing of one feature reads a `<feature>:<task>` as that feature's task: another feature's (a repair spanning features,
// `make land F=462 T="T621 464:T82"`) makes its own group after `F=`'s, and `F=`'s own qualified is its plain id, so each is
// looked for in its own tasks.md.
#[test]
fn one_feature_reads_a_qualified_task_as_its_own_feature_s() {
    assert_eq!(
        parse("462", &ids(&["T621", "464:T82", "462:T05"])),
        Ok(vec![
            ("462".to_owned(), ids(&["T621", "T05"])),
            ("464".to_owned(), ids(&["T82"])),
        ])
    );
}

// A landing of one feature whose every task is another feature's: `F=`'s empty group dropped, the landing that feature's.
#[test]
fn one_feature_whose_every_task_is_another_s_lands_as_that_feature() {
    assert_eq!(
        parse("462", &ids(&["464:T82", "464:T83"])),
        Ok(vec![("464".to_owned(), ids(&["T82", "T83"]))])
    );
}
