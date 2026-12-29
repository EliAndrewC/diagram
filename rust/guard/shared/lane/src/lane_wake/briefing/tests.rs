// A repair's brief is under way only while its turn's lock is both marked and held.

use super::{cut_off, path, stamp, task_path, turn_cut_off, under_way, BRIEFS, MARK};
use karo_os::tempdir::TempDir;
use karo_os::tool::{flock, flock_within};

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

// Catches a brief whose runner is gone waited for as one still to start its builder, and a living runner's, another command's or a
// finished one's read as cut off.
#[test]
fn a_brief_is_cut_off_once_the_runner_that_made_it_is_gone() {
    let t = TempDir::new("s16-cut-off");
    let common = t.path().join(".git");
    let proc = t.path().join("proc");
    std::fs::create_dir_all(proc.join("7")).unwrap();
    let tasks = ["T1".to_owned(), "T2".to_owned()];
    let cut = || cut_off(&common, &proc, "528", &tasks);
    assert!(!cut());
    let at = task_path(&common, "528", "T2");
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    let write = |by: &str| std::fs::write(&at, by).unwrap();
    write(&format!("7 {BRIEFS}"));
    assert!(!cut(), "its runner lives");
    write(&format!("8 {BRIEFS}"));
    assert!(cut());
    write("8 make builder-brief");
    assert!(!cut(), "a hand's");
    write("8");
    assert_eq!(stamp(&at), (8, "another command".to_owned()));
    assert!(!cut());
    // a repair's turn: marked and let go by a death, held, and cleared at its brief's end
    assert!(!turn_cut_off(&common, "r9"));
    std::fs::write(path(&common, "r9"), MARK).unwrap();
    assert!(turn_cut_off(&common, "r9"));
    let holds = std::fs::File::open(path(&common, "r9")).unwrap();
    assert!(flock(&holds, "-n"));
    assert!(!turn_cut_off(&common, "r9"));
    assert!(flock(&holds, "-u"));
    std::fs::write(path(&common, "r9"), "").unwrap();
    assert!(!turn_cut_off(&common, "r9"));
}
