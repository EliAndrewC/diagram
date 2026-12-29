// The hourly disk sweep's start: when one is due, and what is started.

use std::path::Path;
use std::time::{Duration, SystemTime};

use karo_os::tempdir::TempDir;

use super::{due, free, guard, look, sweep, AGAIN_S, EVERY_S, LOW_GB, STARTED};

// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn a_sweep_is_due_each_hour_or_at_once_on_a_short_disk_and_never_twice_within_its_bound() {
    let asks = |since, gb: f64| due(since, Some(gb * 1e9), EVERY_S, LOW_GB);
    assert!(asks(None, 500.0) && asks(Some(EVERY_S), 500.0));
    assert!(!asks(Some(EVERY_S - 1.0), 500.0) && !asks(Some(EVERY_S - 1.0), LOW_GB));
    assert!(asks(Some(AGAIN_S), LOW_GB - 1.0) && !asks(Some(AGAIN_S - 1.0), LOW_GB - 1.0));
    // a disk that does not read waits for the hour, and an hour of 0 starts none
    assert!(!due(Some(AGAIN_S), None, EVERY_S, LOW_GB));
    assert!(!due(None, Some(0.0), 0.0, LOW_GB));
}

// A git directory with its lane folder, and a stand-in guard at `at` that writes its words to `<dir>/said`.
fn world(tag: &str, at: &str) -> TempDir {
    use std::os::unix::fs::PermissionsExt as _;
    let t = TempDir::new(tag);
    std::fs::create_dir_all(t.join("common/karo-lane")).unwrap();
    let guard = t.join(at);
    std::fs::create_dir_all(guard.parent().unwrap()).unwrap();
    let said = t.join("said");
    let text = format!(
        "#!/bin/sh\necho \"$@\" > {0}.part && mv {0}.part {0}\n",
        said.display()
    );
    std::fs::write(&guard, text).unwrap();
    std::fs::set_permissions(&guard, std::fs::Permissions::from_mode(0o755)).unwrap();
    t
}

// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn a_look_starts_the_shared_guard_s_sweep_stamps_it_and_starts_no_other_within_the_hour() {
    let t = world("disk-look", "home/.cache/l7r-tools/good/karo-guard");
    let (common, home) = (t.join("common"), t.join("home").display().to_string());
    // the knob of the short disk off, whatever the machine's disk holds
    let env = |k: &str| match k {
        "HOME" => Some(home.clone()),
        "KARO_SWEEP_LOW_GB" => Some("0".to_owned()),
        "KARO_SWEEP_EVERY_S" => Some("no number".to_owned()),
        _ => None,
    };
    let exe = t.join("karo-gate");
    // a sweep started is waited for, so that none writes into the directory once it is dropped
    let swept = || {
        let began = SystemTime::now();
        while !t.join("said").exists() {
            assert!(began.elapsed().unwrap() < Duration::from_secs(60));
            std::thread::sleep(Duration::from_millis(20));
        }
        let said = std::fs::read_to_string(t.join("said")).unwrap();
        assert_eq!(said, "--scratch-sweep hourly act\n");
        std::fs::remove_file(t.join("said")).unwrap();
    };
    assert!(look(&common, Some(&exe), &env));
    swept();
    assert!(!look(&common, Some(&exe), &env));
    // an hour on
    let stamp = std::fs::File::open(common.join("karo-lane").join(STARTED)).unwrap();
    stamp
        .set_modified(SystemTime::now() - Duration::from_secs(3601))
        .unwrap();
    assert!(look(&common, Some(&exe), &env));
    swept();
    // no test harness is a runner
    assert!(!sweep(&common, &env));
}

// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn with_no_shared_guard_the_runner_s_own_neighbor_sweeps_and_with_neither_nothing_starts() {
    let t = world("disk-guard", "bin/karo-guard");
    let none = |_: &str| None;
    let (exe, own) = (t.join("bin/karo-gate"), t.join("bin/karo-guard"));
    assert_eq!(guard(&exe, &none), Some(own));
    let tools = t.join("tools").display().to_string();
    let env = |k: &str| (k == "KARO_TOOLS_DIR").then(|| tools.clone());
    assert_eq!(guard(Path::new("/none/karo-gate"), &env), None);
    assert!(!look(
        &t.join("common"),
        Some(Path::new("/none/karo-gate")),
        &env
    ));
    assert!(!t.join("common/karo-lane").join(STARTED).exists());
    assert!(free(&t).is_some() && free(&t.join("none")).is_none());
}
