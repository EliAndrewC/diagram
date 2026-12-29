// What a refresh of the shared tools removes of its own target, on units and incremental directories of given ages.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use karo_os::tempdir::TempDir;
use karo_os::tool::flock_within;

use super::{run, within, Config};

// `path` last written `hours` ago.
fn aged(path: &Path, hours: u64) {
    let at = SystemTime::now() - Duration::from_secs(hours * 3600);
    std::fs::File::open(path).unwrap().set_modified(at).unwrap();
}

// A unit of the package `name`, its kind `kind`, built `hours` ago: its fingerprint and its library.
fn unit(p: &Path, name: &str, kind: &str, hash: u64, hours: u64) {
    let dir = p.join(format!(".fingerprint/{name}-{hash:016x}"));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::create_dir_all(p.join("deps")).unwrap();
    std::fs::write(p.join(format!("deps/lib{name}-{hash:016x}.rlib")), "x").unwrap();
    let json = dir.join(format!("{kind}.json"));
    std::fs::write(&json, r#"{"deps":[]}"#).unwrap();
    aged(&json, hours);
    aged(&dir, hours);
}

// An incremental directory of the crate `name`, written `hours` ago.
fn dir(p: &Path, name: &str, hours: u64) {
    let dir = p.join(format!("incremental/{name}-{hours}h"));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("x.o"), "x").unwrap();
    aged(&dir.join("x.o"), hours);
    aged(&dir, hours);
}

fn names(dir: PathBuf) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    out.sort();
    out
}

// A target with one crate built at five times, a library and its program.
fn world(tag: &str) -> (TempDir, PathBuf, Config) {
    let base = TempDir::new(&format!("replaced-{tag}"));
    let p = base.join("target/tool");
    for (n, hours) in [(1, 90), (2, 80), (3, 20), (4, 9), (5, 2)] {
        unit(&p, "a-b", "lib-a_b", n, hours);
        dir(&p, "a_b", hours);
    }
    let mut c = Config::from_env(&|_| None, 4242);
    c.cargo_wait = 0.0;
    (base, p, c)
}

// Asserts DISK_SWEPT_BY_AGE.tools_replaced.
#[test]
fn the_newest_two_builds_stay_and_all_that_is_under_six_hours_old() {
    let (base, p, c) = world("newest");
    // a third build within the hours stays beside the newest two, and a crate built once stays however old
    for (n, hours) in [(11, 5), (12, 4), (13, 3)] {
        unit(&p, "busy", "lib-busy", n, hours);
        dir(&p, "busy", hours);
    }
    unit(&p, "once", "lib-once", 21, 900);
    dir(&p, "once", 900);
    let said = run(&c, &base.join("target"), SystemTime::now());
    assert!(said.starts_with("l7r-tools: 0.00 GB that later builds replaced removed from "));
    let left = [
        "a-b-0000000000000004",
        "a-b-0000000000000005",
        "busy-000000000000000b",
        "busy-000000000000000c",
        "busy-000000000000000d",
        "once-0000000000000015",
    ];
    assert_eq!(names(p.join(".fingerprint")), left);
    assert_eq!(names(p.join("deps")), left.map(|n| format!("lib{n}.rlib")));
    let dirs = [
        "a_b-2h",
        "a_b-9h",
        "busy-3h",
        "busy-4h",
        "busy-5h",
        "once-900h",
    ];
    assert_eq!(names(p.join("incremental")), dirs);
    // with nothing left to take it says nothing, nor of a target that is not there
    assert_eq!(run(&c, &base.join("target"), SystemTime::now()), "");
    assert_eq!(run(&c, &base.join("none"), SystemTime::now()), "");
}

// Asserts DISK_SWEPT_BY_AGE.tools_replaced.
#[test]
fn a_crate_keeps_as_many_incremental_directories_as_it_has_units_left() {
    let (base, p, c) = world("program");
    // the program of the same name, its last build older than three of the library's
    unit(&p, "a-b", "bin-a-b", 31, 30);
    run(&c, &base.join("target"), SystemTime::now());
    assert_eq!(
        names(p.join("incremental")),
        ["a_b-20h", "a_b-2h", "a_b-9h"]
    );
}

// Asserts DISK_SWEPT_BY_AGE.tools_replaced.
#[test]
fn a_run_out_of_time_or_beside_a_build_takes_nothing_and_the_next_takes_it() {
    let (base, p, c) = world("bounds");
    let target = base.join("target");
    let now = SystemTime::now();
    assert_eq!(within(&c, &target, now, Duration::ZERO), "");
    let lock = flock_within(&p.join(".cargo-lock"), 60.0).unwrap().unwrap();
    assert_eq!(run(&c, &target, now), "");
    assert_eq!(names(p.join(".fingerprint")).len(), 5);
    // by name, not a drop: a child another test forks holds a copy of the handle past the close
    karo_os::tool::flock_released(&lock);
    // what a run cut short left: a unit's fingerprint gone and its library not, which keeps no later run from its work
    std::fs::remove_dir_all(p.join(".fingerprint/a-b-0000000000000001")).unwrap();
    assert_ne!(run(&c, &target, now), "");
    assert_eq!(names(p.join(".fingerprint")).len(), 2);
}

// Asserts DISK_SWEPT_BY_AGE.only_under_root.
#[test]
fn a_store_that_is_a_link_loses_nothing() {
    let (base, p, c) = world("link");
    let away = base.join("away");
    std::fs::rename(p.join("incremental"), &away).unwrap();
    std::os::unix::fs::symlink(&away, p.join("incremental")).unwrap();
    run(&c, &base.join("target"), SystemTime::now());
    assert_eq!(names(away).len(), 5);
}
