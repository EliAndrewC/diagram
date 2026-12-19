// 497 T08: a repair's brief is under way only while its turn's lock is both marked and held.

use super::{path, under_way, MARK};
use l7r_base::tempdir::TempDir;
use l7r_base::tool::{flock, flock_within};

#[test]
fn a_brief_is_under_way_while_its_turn_is_marked_and_held() {
    let t = TempDir::new("t08-briefing");
    let common = t.path().join(".git");
    // no directory: none
    assert!(under_way(&common).is_empty());
    let lock = |r: &str| flock_within(&path(&common, r), 0.0).unwrap().unwrap();
    let mark = |r: &str| std::fs::write(path(&common, r), MARK).unwrap();
    // r646 and r12 marked and held; r7 held alone, the run list's; r9 marked by a runner since killed
    let held = [lock("r646"), lock("r12"), lock("r7")];
    for r in ["r646", "r12", "r9"] {
        mark(r);
    }
    // a task's lock (`run_held.rs`) holds its runner's pid and is no repair's
    let task = path(&common, "x").with_file_name("497-T08.lock");
    std::fs::write(&task, "4242").unwrap();
    let of_task = std::fs::File::open(&task).unwrap();
    assert!(flock(&of_task, "-n"));
    assert_eq!(under_way(&common), ["r12", "r646"]);
    // asked again: the reader kept no lock
    assert_eq!(under_way(&common), ["r12", "r646"]);
    for f in &held {
        assert!(flock(f, "-u"));
    }
    assert!(under_way(&common).is_empty());
}
