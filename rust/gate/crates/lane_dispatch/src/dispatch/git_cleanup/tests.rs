// Git's nightly cleanup: when one is due, and that a look starts it once.

use std::time::{Duration, SystemTime};

use karo_os::tempdir::TempDir;

use super::{due, look, seconds, sweep, STARTED};

// The seconds since 1970 of `hour` on the GM's clock, the day after `after`.
fn at(hour: i64, after: i64) -> i64 {
    let day = after.div_euclid(86400) + 1;
    day * 86400 + (hour - karo_os::iso::gm_utc_offset_hours()) * 3600
}

// Asserts DISK_SWEPT_BY_AGE.git_cleaned_nightly.
// Catches a cleanup by day, a second one in a night, and a night passed over after the last.
#[test]
fn a_cleanup_is_due_once_a_night_and_never_by_day() {
    let hours: Vec<i64> = (0..24).filter(|&h| due(at(h, 0), None)).collect();
    assert_eq!(hours, [3, 4, 5]);
    let first = at(3, 0);
    assert!(!due(first + 60, Some(first)) && !due(at(6, 0) - 1, Some(first)));
    // begun at the night's end, the next is still the next night's
    assert!(due(at(3, 86400), Some(at(6, 0) - 1)));
}

// Asserts DISK_SWEPT_BY_AGE.git_cleaned_nightly.
// Catches a start that cleans nothing, one with no stamp, and one made again at the next look.
#[test]
fn a_look_by_night_packs_the_loose_objects_and_the_next_look_starts_none() {
    let t = TempDir::new("git-cleanup");
    karo_gate_core::ci::fixtures::git(&t, &["init", "-q"]);
    let set = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let commit = ["commit", "-q", "--allow-empty", "-m", "a"];
    karo_gate_core::ci::fixtures::git(&t, &[&set[..], &commit[..]].concat());
    let common = t.join(".git");
    std::fs::create_dir_all(common.join("karo-lane")).unwrap();
    let night = at(4, seconds(SystemTime::now()));
    assert!(!look(&common, night + 12 * 3600));
    assert!(!common.join("karo-lane").join(STARTED).exists());
    assert!(look(&common, night));
    // waited for to its end, so that none writes into the directory once it is dropped: git drops its lock last
    let packed = || {
        let packs = std::fs::read_dir(common.join("objects/pack")).unwrap();
        packs.count() > 0 && !common.join("gc.pid").exists()
    };
    let began = SystemTime::now();
    while !packed() {
        assert!(began.elapsed().unwrap() < Duration::from_secs(60));
        std::thread::sleep(Duration::from_millis(20));
    }
    let stamp = std::fs::File::open(common.join("karo-lane").join(STARTED)).unwrap();
    let started = u64::try_from(night).unwrap();
    stamp
        .set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(started))
        .unwrap();
    assert!(!look(&common, night + 60));
    // no test harness is a runner
    assert!(!sweep(&common));
}
