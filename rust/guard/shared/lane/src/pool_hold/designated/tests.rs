// The designation's record: kept from a tree that knows no designation, two filings at once, a moved task, and its end by the clock.

use super::super::{hold_filed, pause, paused, run, set};
use super::{
    change, filed, read, recorded, said_of_goal, turned, Designated, Goal, FILE, SHOWSTOPPER,
};
use karo_os::tempdir::TempDir;

const UTC: &str = "2026-12-27T15:00:00Z";

fn designated(common: &std::path::Path, names: &[&str], reset: Option<u64>) {
    let d = Designated {
        names: names.iter().map(|n| (*n).to_owned()).collect(),
        utc: UTC.to_owned(),
        changed: UTC.to_owned(),
        reset,
        ..Designated::default()
    };
    change(common, |was| *was = Some(d)).unwrap();
}

// Would catch: a hold written by a tree built before the mode ending it, the designation written into that tree's file, and a list such
// a tree sets taking the designation's place.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn a_writer_that_knows_no_designation_leaves_it_standing() {
    let dir = TempDir::new("designated-old-tree");
    let c = dir.path();
    designated(c, &["530"], None);
    run::write_priority(c, &["461 T81".to_owned()], UTC).unwrap();
    set(c, &["461 T9".to_owned()], "held", UTC).unwrap();
    let hold = std::fs::read_to_string(super::super::path(c)).unwrap();
    assert!(!hold.contains("530"), "{hold}");
    let list = r#"{"tasks": [], "run": {"tasks": ["461 T1"], "utc": "u"}}"#;
    std::fs::write(super::super::path(c), list).unwrap();
    let r = run::read(c).unwrap();
    assert!(r.designated.is_some() && r.stands_in() && r.tasks.is_empty());
    assert_eq!(r.priority, ["461 T81"]);
    assert!(run::worked(c).is_none());
    assert_eq!(run::list(c).unwrap().tasks, ["461 T1"]);
}

// Would catch: one of two filings at once lost, a filing held under the mode, or one marked with none standing.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn filings_at_once_are_each_kept_and_none_is_held() {
    let dir = TempDir::new("designated-filings");
    let c = dir.path();
    assert!(!filed(c, "530 T2", &[], None).unwrap());
    assert!(!c.join(FILE).exists());
    designated(c, &["530"], None);
    std::thread::scope(|s| {
        for n in 0..8 {
            s.spawn(move || {
                let of = ["530 T1".to_owned()];
                assert!(filed(c, &format!("standalone S{n}"), &of, Some(SHOWSTOPPER)).unwrap());
            });
        }
    });
    let d = read(c).unwrap();
    assert_eq!((d.parents.len(), d.marks.len()), (8, 8));
    assert_eq!(hold_filed(c, "461 T5", UTC).unwrap(), None);
    // a pause holds the filing as ever, and stands beside the designation
    pause(c, "the soft cap", UTC).unwrap();
    let said = hold_filed(c, "461 T6", UTC).unwrap().unwrap();
    assert!(said.contains("held as it is filed"), "{said}");
    assert!(paused(c).is_some() && read(c).is_some());
}

// Would catch: a moved task losing its place, or a record standing past its reset with no runner to end it.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn a_moved_task_keeps_its_place_and_the_reset_ends_it() {
    let dir = TempDir::new("designated-moved");
    let c = dir.path();
    let to = |n: &str| (n == "530 T1").then(|| "531 T7".to_owned());
    turned(c, &to).unwrap();
    designated(c, &["530 T1", "503"], None);
    filed(c, "530 T1", &["530 T1".to_owned()], Some(SHOWSTOPPER)).unwrap();
    said_of_goal(c, &["530 T1".to_owned()]).unwrap();
    assert!(read(c).unwrap().goal.is_none());
    change(c, |d| {
        let d = d.as_mut().unwrap();
        d.finishing = vec!["530 T1".to_owned()];
        let left = [("530 T1".to_owned(), "small".to_owned())].into();
        d.goal = Some(Goal {
            words: "tokens".to_owned(),
            left,
            ..Goal::default()
        });
    })
    .unwrap();
    said_of_goal(c, &["530 T1".to_owned()]).unwrap();
    turned(c, &to).unwrap();
    let d = read(c).unwrap();
    let g = d.goal.unwrap();
    assert_eq!(d.finishing, ["531 T7"]);
    assert!(g.left.contains_key("531 T7") && g.said.contains("531 T7"));
    assert_eq!(d.names, ["531 T7", "503"]);
    assert_eq!(d.parents["531 T7"], ["531 T7"]);
    assert!(d.marks.contains_key("531 T7"));
    change(c, |d| d.as_mut().unwrap().reset = Some(1)).unwrap();
    assert!(read(c).is_none() && run::read(c).is_none());
    assert!(recorded(c).is_some());
    change(c, |d| *d = None).unwrap();
    assert!(recorded(c).is_none());
    // a record that cannot be written is said
    std::fs::write(c.join("file"), "no directory").unwrap();
    let no = change(&c.join("file"), |d| *d = None).unwrap_err();
    assert!(no.contains(FILE), "{no}");
}

// Would catch: a change that holds the lock while it is worked out, so that a write meanwhile is refused; that write lost under it; or a
// change that never ends because others keep writing (S2672).
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn a_change_is_worked_out_with_no_lock_and_keeps_what_was_written_meanwhile() {
    let dir = TempDir::new("designated-from");
    let c = dir.path();
    designated(c, &["530"], None);
    let add = |d: &mut Option<super::Designated>, n: usize| {
        d.as_mut().unwrap().names.push(format!("plan {n}"));
        n
    };
    let plans = std::cell::Cell::new(0);
    let times = |writes: usize| {
        plans.set(0);
        super::change_from(
            c,
            |_| {
                let n = plans.get();
                plans.set(n + 1);
                if n < writes {
                    // refused at once where the plan is made under the lock
                    let lock = c.join(format!("{FILE}.lock"));
                    let free = karo_os::tool::flock_within(&lock, 0.0).unwrap();
                    karo_os::tool::flock_released(&free.unwrap());
                    let name = format!("standalone S{writes}{n}");
                    assert!(filed(c, &name, &[], Some(SHOWSTOPPER)).unwrap());
                }
                n
            },
            add,
        )
        .unwrap()
    };
    assert_eq!((times(0), times(1), times(99)), (0, 1, super::AGAIN));
    let d = read(c).unwrap();
    assert_eq!(d.names, ["530", "plan 0", "plan 1", "plan 3"]);
    assert_eq!(d.marks.len(), 1 + super::AGAIN + 1);
}

// Would catch: a listing that names nothing new to the session waiting for another's lock (S2672).
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn what_was_said_of_a_goal_already_asks_no_lock() {
    let dir = TempDir::new("designated-said");
    let c = dir.path();
    let said = |n: &[&str]| {
        let n: Vec<String> = n.iter().map(|n| (*n).to_owned()).collect();
        super::said_of_goal(c, &n).unwrap();
        read(c).and_then(|d| d.goal).map(|g| g.said.len())
    };
    assert_eq!(said(&["530 T1"]), None);
    designated(c, &["530"], None);
    assert_eq!(said(&["530 T1"]), None);
    super::change(c, |d| {
        d.as_mut().unwrap().goal = Some(super::Goal::default());
    })
    .unwrap();
    assert_eq!(said(&["530 T1", "530 T2"]), Some(2));
    let lock = c.join(format!("{FILE}.lock"));
    let held = karo_os::tool::flock_within(&lock, 0.0).unwrap().unwrap();
    assert_eq!(said(&["530 T2"]), Some(2));
    karo_os::tool::flock_released(&held);
}
