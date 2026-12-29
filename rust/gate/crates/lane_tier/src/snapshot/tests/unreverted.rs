// Which red changes fixed on top still stand (`unreverted.rs`), read from the repair entries and the two logs alone.

use serde_json::json;

use super::*;
use crate::snapshot::unreverted;

const X: &str = "aaaaaaa";

fn done(commit: &str, repair_of: &str) -> Value {
    json!({"event": "done", "commit": commit, "repair_of": repair_of})
}

fn eject(change: &str, repair: Option<&str>) -> Value {
    json!({"event": "eject", "change": change, "repair": repair})
}

fn moot(key: &str, of: &str) -> Value {
    json!({"event": "moot", key: of, "moot": "mended on staging"})
}

// The change `X`, its repair r1 fixed on top, where it stands: the commit that answers it, none where none does. `Err` where it
// stands no longer.
fn standing(pool: &[Value], lane: &[Value]) -> Result<Option<String>, ()> {
    let dir = karo_os::tempdir::TempDir::new("unreverted");
    let file = crate::repairs::path(&dir);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let entry = json!({"utc": "2026-12-24T01:21:11Z", "repair": "r1", "feature": "", "tasks": [], "kind": "integrate",
        "ejected": [X], "batch": "check-1", "why": "on-top", "units": ["rust-test"], "attempt": "/a"});
    std::fs::write(&file, format!("{entry}\n")).unwrap();
    let chain = [X, "bbbbbbb", "ccccccc", "ddddddd"].map(str::to_owned);
    let mut all = unreverted::standing(&dir, &chain, pool, lane);
    assert!(all.len() < 2);
    all.pop().map(|u| u.fixed.map(|f| f.1)).ok_or(())
}

// Asserts DEPENDENT_WAITS_FOR_REPAIR.unreverted_waits_too.
#[test]
fn a_moot_anywhere_along_the_repairs_answers_the_change() {
    let pool = [done("bbbbbbb", "r1"), done("ccccccc", "r2")];
    let lane = [
        eject(X, Some("r1")),
        eject("bbbbbbb", Some("r2")),
        eject("ccccccc", Some("r3")),
    ];
    let with = |m: Value| standing(&[&pool[..], &[m]].concat(), &lane);
    assert_eq!(standing(&pool, &lane), Ok(None));
    for (key, of) in [
        ("repair_of", "r1"),
        ("change_of", X),
        ("repair_of", "r2"),
        ("change_of", "bbbbbbb"),
        ("repair_of", "r3"),
        ("change_of", "ccccccc"),
    ] {
        assert_eq!(with(moot(key, of)), Err(()), "{key} {of}");
    }
    assert_eq!(with(moot("repair_of", "r4")), Ok(None));
}

// Two hand-ins answer r1: the ejected one's repair was answered moot, the other stands and is the mend.
// Asserts DEPENDENT_WAITS_FOR_REPAIR.unreverted_waits_too.
#[test]
fn a_repair_that_stands_is_the_mend_beside_one_answered_moot() {
    let pool = [
        done("bbbbbbb", "r1"),
        done("ccccccc", "r1"),
        moot("repair_of", "r2"),
    ];
    let lane = [eject(X, Some("r1")), eject("bbbbbbb", Some("r2"))];
    assert_eq!(standing(&pool, &lane), Ok(Some("ccccccc".to_owned())));
}

// An ejection held for the round arbiter files no repair: a `done` line that answers none is no repair of it, and a moot of the
// change is what answers it.
// Asserts DEPENDENT_WAITS_FOR_REPAIR.unreverted_waits_too.
#[test]
fn an_ejected_repair_that_filed_none_is_answered_by_its_change_alone() {
    let pool = [done("bbbbbbb", "r1"), done("ccccccc", "")];
    let lane = [eject(X, Some("r1")), eject("bbbbbbb", None)];
    assert_eq!(standing(&pool, &lane), Ok(None));
    let mooted = [&pool[..], &[moot("change_of", "bbbbbbb")]].concat();
    assert_eq!(standing(&mooted, &lane), Err(()));
}

// A change held for the round arbiter with nothing reverted stands as one with a repair filed does: open under its trigger, then answered
// by the ruling's repair. Without it a change behind it would be ejected for its red.
// Asserts DEPENDENT_WAITS_FOR_REPAIR.unreverted_waits_too.
#[test]
fn a_held_change_nothing_reverted_stands_until_the_ruling_s_repair_is_in() {
    let dir = karo_os::tempdir::TempDir::new("unreverted-held");
    let chain = [X, "bbbbbbb"].map(str::to_owned);
    let held = |batch: &str, on_top: bool| {
        json!({"event": "eject", "change": X, "batch": batch, "repair": null, "why": "red",
            "arbiter": "ask:lane-1-T1", "units": ["rust-test"], "on_top": on_top})
    };
    let ask = |pool: &[Value], lane: &[Value]| {
        let mut all = unreverted::standing(&dir, &chain, pool, lane);
        assert!(all.len() < 2);
        all.pop().map(|u| (u.repair, u.fixed.map(|f| f.1)))
    };
    let open = held("check-2", true);
    let trigger = "ask:lane-1-T1".to_owned();
    assert_eq!(ask(&[], std::slice::from_ref(&open)), Some((trigger, None)));
    // one that was reverted is off the branch, and a landing batch's is no snapshot's
    assert_eq!(ask(&[], &[held("check-2", false)]), None);
    assert_eq!(ask(&[], &[held("lane-2", true)]), None);
    // the ruling's repair filed, then handed in
    let ruled = json!({"event": "eject", "of_batch": "check-2", "change": X, "repair": "r7", "why": "arbiter"});
    let lane = [open, ruled];
    assert_eq!(ask(&[], &lane), Some(("r7".to_owned(), None)));
    let mend = Some("bbbbbbb".to_owned());
    let pool = [done("bbbbbbb", "r7")];
    assert_eq!(ask(&pool, &lane), Some(("r7".to_owned(), mend)));
    assert_eq!(ask(&[moot("repair_of", "r7")], &lane), None);
}
