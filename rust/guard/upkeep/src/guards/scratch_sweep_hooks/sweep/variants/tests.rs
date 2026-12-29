// The variants rule on a fixture: a main checkout with one builder's tree `b1`, its Cargo.lock, and a `debug/` profile built within
// the hour holding more units of one crate than the rule keeps.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::guards::scratch_sweep_hooks::{with, Config};
use karo_os::tempdir::TempDir;

const LOCK: &str =
    "[[package]]\nname = \"karo-a\"\ndependencies = [\n \"serde\",\n]\n\n[[package]]\nname = \"serde\"\n";
// One unit's library, far past what its directories hold.
const LIB: usize = 400_000;

// Write `path` and set it and every directory from it up to `top` to `hours` ago.
fn put(top: &Path, path: &Path, hours: u64, size: usize) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, vec![b'x'; size]).unwrap();
    age(top, path, hours);
}

fn age(top: &Path, path: &Path, hours: u64) {
    let when = SystemTime::now() - Duration::from_secs(hours * 3600);
    for p in path.ancestors().take_while(|p| p.starts_with(top)) {
        File::open(p).unwrap().set_modified(when).unwrap();
    }
}

fn world() -> (TempDir, Config) {
    karo_os::log::quiet();
    let base = TempDir::new("guard-sweep-variants");
    let mut c = Config::from_env(&|_| None, 4242);
    c.cargo = base.join("cargo");
    c.mirror = base.join("karo");
    c.clones = c.mirror.join(".clones");
    c.state = base.join("state");
    c.lock_wait = 60.0;
    c.cargo_wait = 60.0;
    c.proc = base.join("proc");
    c.budget = u64::MAX;
    std::fs::create_dir_all(&c.proc).unwrap();
    std::fs::create_dir_all(&c.clones).unwrap();
    std::fs::create_dir_all(&c.state).unwrap();
    let tree = c.mirror.join(".worktrees/b1");
    let admin = c.mirror.join(".git/worktrees/b1");
    std::fs::create_dir_all(&admin).unwrap();
    std::fs::write(admin.join("gitdir"), format!("{}/.git\n", tree.display())).unwrap();
    std::fs::create_dir_all(tree.join("rust")).unwrap();
    std::fs::write(tree.join("rust/Cargo.lock"), LOCK).unwrap();
    (base, c)
}

fn debug(c: &Config) -> PathBuf {
    c.cargo.join("b1/debug")
}

// A library's unit `<package>-<hash of n>`, all of it written `hours` ago: its fingerprint, its library and its build directory.
fn unit(c: &Config, profile: &Path, package: &str, n: u64, hours: u64) -> [PathBuf; 3] {
    let name = format!("{package}-{n:016x}");
    let print = profile.join(".fingerprint").join(&name);
    let krate = package.replace('-', "_");
    let lib = profile.join(format!("deps/lib{krate}-{n:016x}.rlib"));
    let build = profile.join("build").join(&name);
    put(&c.cargo, &print.join(format!("lib-{package}")), hours, 16);
    put(&c.cargo, &lib, hours, LIB);
    put(&c.cargo, &build.join("output"), hours, 16);
    [print, lib, build]
}

// `serde`'s units, one for each of `hours`, the profile itself written just now.
fn serde(c: &Config, hours: &[u64]) -> Vec<[PathBuf; 3]> {
    let p = debug(c);
    let units = (1..)
        .zip(hours)
        .map(|(n, h)| unit(c, &p, "serde", n, *h))
        .collect();
    put(&c.cargo, &p.join(".cargo-lock"), 0, 0);
    units
}

fn size(path: &Path) -> u64 {
    crate::guards::scratch_sweep_hooks::sweep::measure(path).0
}

fn clean(c: &mut Config, mode: &str) -> String {
    with(&[mode.to_owned()], c, SystemTime::now()).stdout
}

fn stands(unit: &[PathBuf]) -> Vec<bool> {
    unit.iter().map(|p| p.exists()).collect()
}

// Sixteen units written within the hour or so, and one more for each of `oldest`, unwritten for those hours.
fn ages(oldest: &[u64]) -> Vec<u64> {
    [1; 16].iter().chain(oldest).copied().collect()
}

// Asserts DISK_SWEPT_BY_AGE.variants_last.
#[test]
fn a_unit_unwritten_for_hours_is_kept_within_the_budget() {
    let (_base, mut c) = world();
    let units = serde(&c, &ages(&[13]));
    let said = clean(&mut c, "cache");
    assert_eq!(stands(&units[16]), [true; 3], "{said}");
}

// Asserts DISK_SWEPT_BY_AGE.variants_last.
#[test]
fn past_the_budget_no_live_unit_goes_where_the_dead_ones_suffice() {
    let (_base, mut c) = world();
    let units = serde(&c, &ages(&[13]));
    let dead = unit(&c, &debug(&c), "karo-gone", 99, 1);
    put(&c.cargo, &debug(&c).join(".cargo-lock"), 0, 0);
    c.budget = size(&c.cargo) - LIB as u64 / 2;
    for (mode, gone) in [("cache-dry", false), ("cache", true)] {
        let said = clean(&mut c, mode);
        assert!(said.contains("Cargo.toml files say"), "{mode}: {said}");
        assert!(!said.contains("serde"), "{mode}: {said}");
        assert_eq!(stands(&dead), [!gone; 3], "{mode}");
    }
    assert_eq!(stands(&units[16]), [true; 3]);
}

// Asserts DISK_SWEPT_BY_AGE.variants_last.
#[test]
fn past_the_budget_the_oldest_written_live_unit_goes_whole_and_only_for_the_shortfall() {
    let (_base, mut c) = world();
    let units = serde(&c, &ages(&[13, 14]));
    c.budget = size(&c.cargo) - LIB as u64 / 2;
    let said = clean(&mut c, "cache");
    assert_eq!(stands(&units[17]), [false; 3], "{said}");
    assert_eq!(stands(&units[16]), [true; 3], "{said}");
}

// Would catch a variant taken from under a cargo that took the profile's lock after the plan, or one a build wrote since.
// Asserts DISK_SWEPT_BY_AGE.live_kept.
#[test]
fn a_planned_variant_stays_where_a_cargo_has_the_profile_s_lock_or_wrote_it_since() {
    let (_base, mut c) = world();
    let [_, lib, _] = &serde(&c, &[14])[0];
    let item = crate::guards::scratch_sweep_hooks::sweep::Item {
        path: lib.clone(),
        bytes: 0,
        why: super::WHY,
    };
    let take = |c: &Config, planned| {
        crate::guards::scratch_sweep_hooks::sweep::take(c, &item, planned) || !lib.exists()
    };
    let now = SystemTime::now();
    let lock = debug(&c).join(".cargo-lock");
    let cargo = karo_os::tool::flock_within(&lock, 60.0).unwrap().unwrap();
    c.cargo_wait = 0.02;
    assert!(!take(&c, now), "locked");
    karo_os::tool::flock_released(&cargo);
    c.cargo_wait = 60.0;
    assert!(!take(&c, now - Duration::from_secs(15 * 3600)), "written");
    assert!(take(&c, now) && !lib.exists());
}

// A kind is the fingerprint's: five units each of a crate's library, build-script compile and build-script run are three kinds of four
// in a coverage directory, and its incremental directories one; `debug/` keeps sixteen of each.
// Asserts DISK_SWEPT_BY_AGE.variants_last.
#[test]
fn a_coverage_directory_keeps_four_of_each_kind_and_a_debug_profile_sixteen() {
    let (_base, mut c) = world();
    let cover = c.cargo.join("b1/cover-gate/target/debug");
    let mut want = Vec::new();
    for (k, file) in [(1, "lib-serde"), (2, "build-script"), (3, "run-build")] {
        for n in 1..=5 {
            let print = cover.join(format!(".fingerprint/serde-{:016x}", k * 16 + n));
            put(&c.cargo, &print.join(file), n, 16);
            want.extend((n == 5).then_some(print));
        }
    }
    for n in 1..=18 {
        for profile in [&cover, &debug(&c)] {
            let dir = profile.join(format!("incremental/karo_a-{n}"));
            put(&c.cargo, &dir.join("s-1/x.o"), n, 16);
            let kept = if *profile == cover { 4 } else { 16 };
            want.extend((n > kept).then_some(dir));
        }
    }
    std::fs::create_dir_all(debug(&c).join(".fingerprint")).unwrap();
    put(&c.cargo, &cover.join(".cargo-lock"), 0, 0);
    put(&c.cargo, &debug(&c).join(".cargo-lock"), 0, 0);
    std::fs::write(c.cargo.join("a-file"), "").unwrap();
    c.budget = 0;
    let planned = |held: &[PathBuf], planned: &[(PathBuf, &'static str)]| {
        let mut got: Vec<PathBuf> = super::plan(&c, u64::MAX, held, planned)
            .into_iter()
            .map(|(p, _)| p)
            .collect();
        got.sort();
        got
    };
    want.sort();
    assert_eq!(planned(&[], &[]), want);
    // a path planned already is not listed again, nor anything under it
    let already = [
        (cover.clone(), ""),
        (debug(&c).join("incremental/karo_a-18"), ""),
    ];
    assert_eq!(
        planned(&[], &already),
        [debug(&c).join("incremental/karo_a-17")]
    );
    // a build directory a live process holds keeps everything
    assert!(planned(&[debug(&c).join(".cargo-lock")], &[]).is_empty());
}

// Asserts DISK_SWEPT_BY_AGE.variants_last.
#[test]
fn a_variant_whose_age_cannot_be_read_is_kept() {
    use std::os::unix::fs::PermissionsExt;
    let (_base, c) = world();
    let units = serde(&c, &ages(&[13, 14]));
    let locked = units[17][2].clone();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    let got = super::plan(&c, u64::MAX, &[], &[]);
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    let got: Vec<PathBuf> = got.into_iter().map(|(p, _)| p).collect();
    // seventeen read: the oldest of those goes, the older one that does not read stays
    let [print, lib, build] = units[16].clone();
    assert_eq!(got, [print, build, lib]);
}

// Every mode that only lists counts the dead builds it leaves on the disk as gone, and the low-disk trigger's shortfall is met as the
// budget's is.
// Asserts DISK_SWEPT_BY_AGE.variants_last.
#[test]
fn a_dry_run_and_the_low_disk_trigger_ask_the_same() {
    let (base, mut c) = world();
    for (at, dir) in [(&mut c.root, "root"), (&mut c.projects, "projects")] {
        *at = base.join(dir);
        std::fs::create_dir_all(at).unwrap();
    }
    c.sessions = base.join("sessions");
    c.tmp = base.join("tmp");
    let units = serde(&c, &ages(&[13, 14]));
    unit(&c, &debug(&c), "karo-gone", 99, 1);
    put(&c.cargo, &debug(&c).join(".cargo-lock"), 0, 0);
    let oldest = format!("serde-{:016x}", 18);
    let listed = |c: &mut Config, mode: &str| clean(c, mode).matches(&oldest).count();
    c.budget = size(&c.cargo) - LIB as u64 / 2;
    assert_eq!(listed(&mut c, "dry"), 0);
    c.budget -= LIB as u64;
    assert_eq!(listed(&mut c, "dry"), 3);
    assert_eq!(listed(&mut c, "cache-dry"), 3);
    // the disk short by more than the dead unit holds, the cache within its budget
    c.budget = u64::MAX;
    c.free_at = 0.5;
    let short = LIB as u64 * 3 / 2;
    c.space = Some((4 * short, short));
    // listed, the dead unit counts and one live unit meets the rest
    let dry = clean(&mut c, "evict-dry");
    assert!(dry.contains("(4 entries;"), "{dry}");
    // removed, the disk is read again: the stand-in has not moved, so both go
    let ran = clean(&mut c, "evict");
    for u in &units[16..] {
        assert_eq!(stands(u), [false; 3], "{ran}");
    }
    assert_eq!(stands(&units[15]), [true; 3], "{ran}");
}
