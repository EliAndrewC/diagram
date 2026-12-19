// The set's names on hand-ins held in memory (491 T08, plan D4): no git, no `make`.

use super::super::bare::hand_in;
use super::*;

#[test]
fn a_task_two_changes_of_the_set_share_is_named_once() {
    let tasks = ["T13", "T13", "T03", "T14", "T03"].map(str::to_owned);
    assert_eq!(once(tasks.into_iter()), ["T13", "T03", "T14"]);
}

// `set`'s landing where each hand-in's message completes `completes`, as `make land`'s `F=` and `T=`.
fn landing_of(set: &[HandIn], completes: &[&[&str]]) -> (String, bool, String) {
    let narrow = |(h, tasks): (&HandIn, &&[&str])| HandIn {
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        ..h.clone()
    };
    let narrowed: Vec<HandIn> = set.iter().zip(completes).map(narrow).collect();
    let (features, mixed, tasks) = ticked_of(&set.iter().collect::<Vec<_>>(), &narrowed);
    (features.join(" "), mixed, tasks.join(" "))
}

fn is(f: &str, mixed: bool, t: &str) -> (String, bool, String) {
    (f.to_owned(), mixed, t.to_owned())
}

// 461 T101, T250, T262: what a batch lands is what its hand-ins' messages complete, each task under its own feature in a set of
// several; a hand-in completing nothing leaves its feature off, and a batch completing nothing names its filing feature alone.
#[test]
fn a_landing_names_what_each_hand_in_completes_under_its_own_feature() {
    let one = hand_in("461", &["T01", "T02", "T03"], "a");
    let two = hand_in("462", &["T01", "T02"], "b");
    let three = hand_in("461", &["T02"], "c");
    let set = [one.clone(), two.clone(), three];
    let got = landing_of(&set, &[&["T01"], &["T01"], &["T02"]]);
    assert_eq!(got, is("461 462", true, "461:T01 462:T01 461:T02"));
    let got = landing_of(&[one.clone()], &[&["T03"]]);
    assert_eq!(got, is("461", false, "T03"));
    let set = [one.clone(), two];
    let got = landing_of(&set, &[&["T01"], &["T02"]]);
    assert_eq!(got, is("461 462", true, "461:T01 462:T02"));
    let got = landing_of(&set, &[&["T01"], &[]]);
    assert_eq!(got, is("461", false, "T01"));
    let got = landing_of(&set, &[&[], &[]]);
    assert_eq!(got, is("461", false, ""));
}

// 464 T129: a hand-in's task of another feature is named as that feature's, on the landing and on the status line.
#[test]
fn a_hand_in_s_task_of_another_feature_is_named_as_that_feature_s() {
    let one = hand_in("461", &["T01", "462:T02"], "a");
    let got = landing_of(&[one.clone()], &[&["T01", "462:T02"]]);
    assert_eq!(got, is("461 462", true, "461:T01 462:T02"));
    assert_eq!(named(&[&one]), "461 T01, 462 T02");
    assert_eq!(features(&[&one]), ["461"]);
    assert!(mixed(&[&one]));
}
