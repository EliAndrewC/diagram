use std::collections::BTreeSet;

use super::super::{clear, holding, named, read, run, set};
use super::{taken, within, FILE};

fn common(tag: &str) -> karo_os::tempdir::TempDir {
    karo_os::tempdir::TempDir::new(&format!("pool-lists-{tag}"))
}

// Catches a name lost to another writer: eight writers at once put their own tasks first, last, beside another and on hold, and mark
// them, and every one of them stands afterwards.
// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn writers_at_once_lose_no_name() {
    let dir = common("writers");
    let c: &std::path::Path = &dir;
    run::write_priority(c, &["900 T1".to_owned()], "u").unwrap();
    std::thread::scope(|s| {
        for w in 1..=8 {
            s.spawn(move || {
                for i in 0..5 {
                    let name = |k: u32| format!("90{w} T{}", k * 10 + i);
                    run::put_first(c, &[name(1)], &BTreeSet::new(), "u").unwrap();
                    run::last(c, &name(2), "u").unwrap();
                    run::beside(c, &name(3), &["900 T1".to_owned()], "u").unwrap();
                    set(c, &[name(4)], "why", "u").unwrap();
                    named::set(c, &name(5), "words", "u").unwrap();
                }
            });
        }
    });
    let (list, held, marks) = (run::standing_priority(c), read(c), named::read(c));
    assert_eq!(list.len(), 1 + 8 * 5 * 3, "{list:?}");
    for w in 1..=8 {
        for i in 0..5 {
            let name = |k: u32| format!("90{w} T{}", k * 10 + i);
            assert!((1..=3).all(|k| list.contains(&name(k))));
            assert!(holding(&held, &name(4)).is_some());
            assert!(marks.iter().any(|m| m.name == name(5)));
        }
    }
}

// A change within a change of the same lists takes no second lock, and the inner one's end leaves the outer one's lock held; another
// thread is refused meanwhile, naming the file, and has it once the outer one ends. Of a directory that is missing none is taken, and it is not made.
// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn one_change_holds_the_lock_to_its_end_and_another_waits() {
    let dir = common("nested");
    let c: &std::path::Path = &dir;
    let other = || std::thread::scope(|s| s.spawn(|| within(c, 0.0).map(drop)).join().unwrap());
    let outer = taken(c).unwrap();
    drop(taken(c).unwrap());
    let no = other().unwrap_err();
    assert!(no.contains(FILE) && no.contains("held by another"), "{no}");
    drop(outer);
    assert_eq!(other(), Ok(()));
    drop(taken(&c.join("none")).unwrap());
    assert!(!c.join("none").exists());
}

// A lock that cannot be had changes nothing: a hold is not lifted, and a write names the lock.
// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn a_lock_that_cannot_be_had_changes_nothing() {
    let dir = common("stuck");
    let c: &std::path::Path = &dir;
    let one = ["900 T1".to_owned()];
    set(c, &one, "why", "u").unwrap();
    std::fs::remove_file(c.join(FILE)).unwrap();
    std::fs::create_dir(c.join(FILE)).unwrap();
    assert!(clear(c, &one).is_empty());
    assert_eq!(read(c).len(), 1);
    assert!(run::last(c, "900 T2", "u").unwrap_err().contains(FILE));
}
