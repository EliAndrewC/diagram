// Which later hand-ins may repair an ejected change (`later.rs`), read from the two logs alone.

use serde_json::json;

use super::*;
use crate::snapshot::later::Logs;

const X: &str = "aaaaaaa";

fn done(commit: &str, detail: &str, repair_of: &str) -> Value {
    let own = !detail.starts_with("main");
    json!({"event": "done", "handed_in": own, "commit": commit, "detail": detail, "repair_of": repair_of})
}

fn eject(change: &str, repair: Option<&str>) -> Value {
    json!({"event": "eject", "change": change, "repair": repair})
}

// The commits named after `X`, those of `refused` kept out, each with the repair its own ejection filed.
fn after(pool: Vec<Value>, lane: &[Value], refused: &[&str]) -> Vec<(String, Option<String>)> {
    let pool = pool.into();
    let logs = Logs::new(&pool, lane);
    logs.after(X, |c, _| !refused.contains(&c))
        .map(|l| (l.commit.to_owned(), l.ejected))
        .collect()
}

fn named(commit: &str, ejected: Option<&str>) -> (String, Option<String>) {
    (commit.to_owned(), ejected.map(str::to_owned))
}

#[test]
fn a_chain_of_ejected_repairs_is_followed_to_the_one_that_stands() {
    let pool = vec![
        done(X, "77 T58", ""),
        done("bbbbbbb", "main r1", "r1"),
        done("ccccccc", "main r2", "r2"),
        done("ddddddd", "main r3", "r3"),
    ];
    let lane = [
        eject(X, Some("r1")),
        eject("bbbbbbb", Some("r2")),
        eject("ccccccc", Some("r3")),
    ];
    let whole = [
        named("bbbbbbb", Some("r2")),
        named("ccccccc", Some("r3")),
        named("ddddddd", None),
    ];
    assert_eq!(after(pool.clone(), &lane, &[]), whole);
    // one refused is not followed: what repaired it is no repair of the first change
    assert!(after(pool, &lane, &["bbbbbbb"]).is_empty());
}

#[test]
fn an_ejected_hand_in_s_other_task_is_no_repair_of_the_first_change() {
    let pool = vec![
        done(X, "77 T58", ""),
        done("bbbbbbb", "77 T58,T59", "r1"),
        done("ccccccc", "77 T59", ""),
    ];
    let lane = [eject(X, Some("r1")), eject("bbbbbbb", None)];
    // the ejection that filed no repair names none, and is followed to nothing
    assert_eq!(after(pool, &lane, &[]), [named("bbbbbbb", Some(""))]);
}

// Two ejections that joined one repair entry: the walk ends, each hand-in named once.
#[test]
fn a_repair_ejected_into_the_entry_it_answered_is_named_once() {
    let pool = vec![done(X, "main r0", "r1"), done("bbbbbbb", "main r1", "r1")];
    let lane = [eject(X, Some("r1")), eject("bbbbbbb", Some("r1"))];
    assert_eq!(after(pool, &lane, &[]), [named("bbbbbbb", Some("r1"))]);
}

fn revert(change: &str) -> Value {
    json!({"event": "revert", "branch": STAGING, "reverted": change, "to": "fffffff"})
}

// What the last of `chain` is fixed on top of, by its index.
fn under(chain: &[&str], pool: Vec<Value>, lane: &[Value]) -> Vec<usize> {
    let pool = pool.into();
    let chain: Vec<String> = chain.iter().map(|c| (*c).to_owned()).collect();
    let found = Logs::new(&pool, lane).under(&chain, chain.len() - 1);
    assert!(found.iter().all(|(i, c)| chain[*i] == *c), "{found:?}");
    found.into_iter().map(|(i, _)| i).collect()
}

// A mend's way back: each red change it answers, and what that one answered, oldest first. One a revert took out is not named, but is
// followed; one the chain lacks (`develop` holds it) is not named, nor is a change ejected into another repair.
#[test]
fn a_mend_is_fixed_on_top_of_each_ejected_repair_never_reverted() {
    let pool = vec![
        done(X, "77 T58", ""),
        done("bbbbbbb", "main r1", "r1"),
        done("ccccccc", "main r2", "r2"),
        done("eeeeeee", "77 T59", ""),
        done("ddddddd", "main r3", "r3"),
    ];
    let mut lane = vec![
        eject(X, Some("r1")),
        eject("bbbbbbb", Some("r2")),
        eject("ccccccc", Some("r3")),
        eject("eeeeeee", Some("r4")),
    ];
    let chain = [X, "bbbbbbb", "ccccccc", "eeeeeee", "ddddddd"];
    assert_eq!(under(&chain, pool.clone(), &lane), [0, 1, 2]);
    assert_eq!(under(&chain[1..], pool.clone(), &lane), [0, 1]);
    // a hand-in that answers no repair, its task no other's
    assert!(under(&chain[..4], pool.clone(), &lane).is_empty());
    lane.push(revert("ccccccc"));
    assert_eq!(under(&chain, pool, &lane), [0, 1]);
}

// A mend that shares the task alone, its `done` line answering no repair, is fixed on top of the ejected hand-ins of that task, but not of
// one that another hand-in answers, nor of another task's.
#[test]
fn a_mend_that_shares_the_task_alone_is_fixed_on_top_of_its_ejected_hand_ins() {
    let mut pool = vec![
        done(X, "77 T58", ""),
        done("bbbbbbb", "77 T58", "r1"),
        done("eeeeeee", "77 T59", ""),
        done("ddddddd", "77 T58", ""),
    ];
    let lane = [
        eject(X, Some("r1")),
        eject("bbbbbbb", Some("r2")),
        eject("eeeeeee", Some("r3")),
    ];
    let chain = [X, "bbbbbbb", "eeeeeee", "ddddddd"];
    // the way on from the second hand-in names the first, which it answers
    assert_eq!(under(&chain, pool.clone(), &lane), [0, 1]);
    pool.push(done("ccccccc", "main r2", "r2"));
    assert!(under(&chain, pool, &lane).is_empty());
}
