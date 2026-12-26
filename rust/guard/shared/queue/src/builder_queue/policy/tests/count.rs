// The status line's queued count, kept beside the ranking that made it.

use super::left_rest::handed_in;
use super::*;
use crate::builder_queue::policy::count::{queued, read, write, COUNT_KEPT_S, FILE};
use l7r_lane::lane_wake::Reading;

fn now(clone: &Path) -> usize {
    queued(clone, &Reading::new(clone.join(".git")))
}

// The kept count dated `secs` back.
fn date_back(clone: &Path, secs: f64) {
    let file = clone.join(".git").join(FILE);
    let text = std::fs::read_to_string(&file).unwrap();
    let (at, rest) = text.split_once(' ').unwrap();
    let at: f64 = at.parse().unwrap();
    put(&file, &format!("{} {rest}", at - secs));
}

// The count is shown as last made until it is COUNT_KEPT_S old or another run list stands, then made again; a torn file is no count.
#[test]
fn the_count_is_kept_till_it_is_old_or_the_run_list_is_another() {
    let (_dir, clone) = handed_in("count-kept", "- [ ] T01 first\n- [ ] T03 third\n", &[]);
    let first = now(&clone);
    assert!(first >= 2, "{first}");
    let tasks = clone.join("specs/open/features/462-efficiency-backlog/tasks.md");
    let had = std::fs::read_to_string(&tasks).unwrap();
    put(&tasks, &format!("{had}- [ ] T09 ninth\n"));
    assert_eq!(now(&clone), first, "kept");
    date_back(&clone, COUNT_KEPT_S + 5.0);
    assert_eq!(now(&clone), first + 1, "made again once old");
    put(
        &clone.join(".git/pool-hold.json"),
        r#"{"tasks": [], "run": {"tasks": ["462 T01"], "reason": "r", "utc": "u"}}"#,
    );
    assert_eq!(now(&clone), 1, "of the run list now standing");
    put(&clone.join(".git").join(FILE), "torn");
    assert_eq!(now(&clone), 1);
}

// Whoever ranks keeps the count for the line; under a run list, which counts by its own rule, a ranking writes none.
#[test]
fn a_ranking_keeps_the_count_but_not_over_a_run_list() {
    let (_dir, clone) = handed_in("count-ranked", "- [ ] T01 first\n", &[]);
    let common = clone.join(".git");
    let rank = || {
        let _ = crate::builder_queue::policy::kept::ranked(&clone, &Reading::new(common.clone()));
        std::fs::read_to_string(common.join(FILE)).ok()
    };
    let kept = rank().unwrap();
    let count = kept.split(' ').nth(1).unwrap().to_owned();
    assert_eq!(now(&clone).to_string(), count);
    std::fs::remove_file(common.join(FILE)).unwrap();
    put(
        &common.join("pool-hold.json"),
        r#"{"tasks": [], "run": {"tasks": ["462 T01"], "reason": "r", "utc": "u"}}"#,
    );
    assert_eq!(rank(), None);
}

// A count is read back at the very moment it was made, whatever the part of the second, and to its last second, and not after.
#[test]
fn a_count_is_read_from_the_moment_it_is_made_to_its_last_second() {
    let dir = l7r_os::tempdir::TempDir::new("count-moment");
    write(dir.path(), 7, 1_000.9);
    assert_eq!(read(dir.path(), 1_000.9), Some(7));
    assert_eq!(read(dir.path(), 1_000.0 + COUNT_KEPT_S), Some(7));
    assert_eq!(read(dir.path(), 1_001.0 + COUNT_KEPT_S), None);
}
