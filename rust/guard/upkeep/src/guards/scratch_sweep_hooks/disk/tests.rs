// The floor, the cache's cleanup and the scratch worktrees on a fixture: a cargo root, a clones directory with one clone and a scratch
// worktree of it, a stand-in `/proc` (no build running unless a test plants one), and every entry's age set by hand.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::{cache, floor, free, hours, trees};
use crate::guards::scratch_sweep_hooks::{with, Config};
use l7r_os::tempdir::TempDir;
use l7r_os::tool::flock;

const HOUR: u64 = 3600;

fn now() -> SystemTime {
    SystemTime::now()
}

// Write `path`, and set it and every directory from it up to `top` to `h` hours ago.
fn put(top: &Path, path: &Path, h: u64) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, vec![b'x'; 8192]).unwrap();
    put_age(top, path, h);
}

// `<cargo>/<name>/debug/x.d`, `h` hours old, naming a source tree that does not exist.
fn dead(cargo: &Path, name: &str, h: u64) {
    let d = cargo.join(name).join("debug/x.d");
    put(cargo, &d, h);
    std::fs::write(&d, "x: /no/such/tree/rust/a.rs\n").unwrap();
    put_age(cargo, &d, h);
}

fn put_age(top: &Path, path: &Path, h: u64) {
    let when = now() - Duration::from_secs(h * HOUR);
    let mut at = Some(path);
    while let Some(p) = at {
        File::open(p).unwrap().set_modified(when).unwrap();
        if p == top {
            break;
        }
        at = p.parent();
    }
}

fn world() -> (TempDir, Config) {
    l7r_os::log::quiet();
    let base = TempDir::new("guard-disk");
    let mut c = Config::from_env(&|_| None, 4242);
    c.cargo = base.join("cargo");
    c.clones = base.join("clones");
    c.mirror = base.join("diagram");
    c.state = base.join("state");
    c.lock_wait = 60.0;
    c.proc = base.join("proc");
    std::fs::create_dir_all(c.proc.join("1")).unwrap();
    std::fs::write(c.proc.join("1/comm"), "bash\n").unwrap();
    let k = c.cargo.clone();
    // the clone's, live; a dead tree's, idle a day; a dead tree's, an hour old (taken too: a dead one waits for no age)
    put(&k, &k.join("live-clone/debug/x"), 30);
    put(&k, &k.join("t42-scratch/debug/deps/liba-1.rlib"), 24);
    put(&k, &k.join("fresh/debug/x"), 1);
    // each dead tree's dep-info names a tree that is gone (a build directory with none cannot be proven dead)
    for (name, h) in [("t42-scratch", 24), ("fresh", 1)] {
        dead(&k, name, h);
    }
    // a scratch worktree of the clone, outside the clones directory, and the clone's own landing worktree inside it
    let scratch = base.join("tmp/t33/wt");
    let land = c.clones.join("live-clone-land");
    let admin = c.clones.join("live-clone/.git/worktrees");
    for (id, tree) in [("wt", &scratch), ("live-clone-land", &land)] {
        std::fs::create_dir_all(tree).unwrap();
        std::fs::create_dir_all(admin.join(id)).unwrap();
        std::fs::write(
            admin.join(id).join("gitdir"),
            format!("{}/.git\n", tree.display()),
        )
        .unwrap();
    }
    (base, c)
}

fn removed(c: &Config, name: &str) -> bool {
    !c.cargo.join(name).exists()
}

// Asserts GATE_ASKS_FREE_DISK.asked_first.
// Asserts GATE_ASKS_FREE_DISK.refusal_says_what_to_clear.
// Asserts GATE_ASKS_FREE_DISK.unread_disk_passes.
#[test]
fn below_the_floor_the_gate_is_refused_naming_the_space_the_targets_the_cleanup_and_the_scratch_trees(
) {
    let (_base, mut c) = world();
    c.floor = 15_000_000_000;
    // above the floor: silent
    let fine = floor(&c, Some(20_000_000_000), now());
    assert_eq!((fine.code, fine.stderr.as_str()), (0, ""));
    // df cannot say: said, not refused
    let blind = floor(&c, None, now());
    assert!(blind.code == 0 && blind.stderr.contains("could not be read"));
    let low = floor(&c, Some(1_234_567_890), now());
    assert_eq!(low.code, 1);
    let e = &low.stderr;
    for want in [
        "REFUSED: 1.2 GB free on the build cache's disk, below the 15.0 GB floor",
        "live-clone  (a live tree's",
        "t42-scratch  (no live tree's: removed whole once proven dead; idle 24.0 h)",
        // the fresh dead one too, with no idle wait
        "make cache-clean frees 0.0 GB now (2 entries idle 12 h or more",
        "scratch worktree ",
        "worktree remove --force ",
        "DISK_OK=",
    ] {
        assert!(e.contains(want), "{want:?} in {e}");
    }
    // the clone's own landing worktree is not a scratch tree
    assert!(!e.contains("live-clone-land (of"), "{e}");
}

// Asserts DISK_SWEPT_BY_AGE.dead_directory.
#[test]
fn the_cleanup_takes_the_idle_dead_targets_alone_a_build_elsewhere_or_not_and_never_while_another_sweep_holds_the_lock(
) {
    let (_base, mut c) = world();
    let dry = cache(&c, now(), true);
    assert!(
        dry.code == 0 && dry.stdout.contains("would remove") && dry.stdout.contains("t42-scratch")
    );
    assert!(dry.stdout.contains("scratch worktree "));
    assert!(!removed(&c, "t42-scratch"));
    // another sweep holds the lock
    std::fs::create_dir_all(&c.state).unwrap();
    let held = File::create(c.state.join("lock")).unwrap();
    // waited for under a ceiling, never tried against a clock (`disk/low/tests.rs`)
    assert!(flock(&held, "-w60"));
    c.lock_wait = 0.0;
    let busy = cache(&c, now(), false);
    c.lock_wait = 60.0;
    assert!(
        busy.code == 1 && busy.stderr.contains("holds the lock") && !removed(&c, "t42-scratch")
    );
    assert!(flock(&held, "-u"));
    let ran = cache(&c, now(), false);
    assert_eq!(ran.code, 0, "{}", ran.stderr);
    assert!(ran.stdout.contains("removed ") && removed(&c, "t42-scratch"));
    // the fresh dead target goes too, with no idle wait: a removed worktree's build directory goes with it; the live one stays
    assert!(!removed(&c, "live-clone") && removed(&c, "fresh"));
    // and while a build runs elsewhere too, since on a busy machine some build nearly always runs
    dead(&c.cargo, "fresh", 0);
    std::fs::create_dir_all(c.proc.join("9")).unwrap();
    std::fs::write(c.proc.join("9/comm"), "cargo\n").unwrap();
    let building = cache(&c, now(), false);
    assert!(building.code == 0 && building.stderr.is_empty());
    assert!(removed(&c, "fresh") && !removed(&c, "live-clone"));
    // a build INTO a dead-looking directory holds it (its lock open under it)
    dead(&c.cargo, "fresh", 0);
    std::fs::create_dir_all(c.proc.join("9/fd")).unwrap();
    std::os::unix::fs::symlink(c.cargo.join("fresh/debug/x.d"), c.proc.join("9/fd/3")).unwrap();
    let _ = cache(&c, now(), false);
    assert!(!removed(&c, "fresh"));
    std::fs::remove_dir_all(c.proc.join("9")).unwrap();
    let again = cache(&c, now(), false);
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert!(removed(&c, "fresh") && !removed(&c, "live-clone"));
    // a process table that cannot be read removes nothing
    put(&c.cargo, &c.cargo.join("again/x"), 30);
    dead(&c.cargo, "again", 30);
    let real = c.proc.clone();
    c.proc = real.join("none");
    assert!(cache(&c, now(), false).code == 0 && !removed(&c, "again"));
}

#[test]
fn the_command_line_reaches_each_mode_and_the_knobs_read_from_the_environment() {
    let (_base, mut c) = world();
    let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<String>>();
    c.floor = 0;
    assert_eq!(with(&args(&["floor"]), &mut c, now()).code, 0);
    let t = with(&args(&["trees"]), &mut c, now());
    assert!(t.code == 0 && t.stdout.lines().count() == 1 && t.stdout.contains("t33/wt"));
    assert!(with(&args(&["cache-dry"]), &mut c, now())
        .stdout
        .contains("would remove"));
    assert_eq!(with(&args(&["cache"]), &mut c, now()).code, 0);
    assert!(removed(&c, "t42-scratch"));
    let knobs = Config::from_env(
        &|k| match k {
            "L7R_DISK_FLOOR_GB" => Some("2.5".to_owned()),
            "L7R_CACHE_IDLE_HOURS" => Some("0.5".to_owned()),
            "SCRATCH_SWEEP_SNAPSHOT_DAYS" => Some("2".to_owned()),
            _ => None,
        },
        1,
    );
    assert_eq!(
        (knobs.floor, knobs.cache_age, knobs.snapshot_age),
        (
            2_500_000_000,
            Duration::from_secs(1800),
            Duration::from_secs(48 * HOUR)
        )
    );
    let defaults = Config::from_env(&|k| (k == "L7R_DISK_FLOOR_GB").then(|| "-3".to_owned()), 1);
    assert_eq!(
        (defaults.floor, defaults.cache_age, defaults.snapshot_age),
        (
            15_000_000_000,
            Duration::from_secs(12 * HOUR),
            Duration::from_secs(7 * 24 * HOUR)
        )
    );
}

#[test]
fn df_reads_a_directory_s_free_space_and_nothing_of_a_missing_one() {
    let (base, _c) = world();
    assert!(free(&base).is_some_and(|f| f > 0));
    assert!(free(&PathBuf::from("/nonexistent/t158")).is_none());
    assert_eq!(hours(now(), now() + Duration::from_secs(HOUR)), "0.0 h");
    let (_b, c) = world();
    assert_eq!(trees(&c, now()).len(), 1);
}

// Asserts DISK_SWEPT_BY_AGE.idle_profiles.
#[test]
fn past_the_budget_the_cleanup_takes_what_is_not_in_use_whatever_its_age() {
    let (_base, mut c) = world();
    // within the budget a live tree's profile is kept; past it, its idle profile goes, never the build directory whole
    assert!(!cache(&c, now(), true).stdout.contains("cargo/live-clone/"));
    c.budget = 0;
    let dry = cache(&c, now(), true);
    assert!(
        dry.stdout.contains("cargo/live-clone/debug (")
            && !dry.stdout.contains("cargo/live-clone ("),
        "{}",
        dry.stdout
    );
    assert!(dry.stdout.contains("an idle tree's profile"));
}

// A `cargo` in the stand-in process table, its open file `held`.
fn build(c: &Config, pid: &str, held: &Path) {
    let dir = c.proc.join(pid);
    std::fs::create_dir_all(dir.join("fd")).unwrap();
    std::fs::write(dir.join("comm"), "cargo\n").unwrap();
    std::os::unix::fs::symlink(held, dir.join("fd/3")).unwrap();
}

// Would catch the budget left unheld for as long as any build runs, as it was at 259 GB on 2026-12-19, and a profile taken from under
// the build in its build directory.
// Asserts DISK_SWEPT_BY_AGE.live_kept.
// Asserts DISK_SWEPT_BY_AGE.idle_profiles.
#[test]
fn past_the_budget_an_idle_profile_goes_beside_a_build_elsewhere_and_never_one_in_its_build_directory(
) {
    let (_base, mut c) = world();
    c.budget = 0;
    let profile = c.cargo.join("live-clone/debug");
    // a build of another profile of the same build directory holds the whole of it
    build(&c, "5", &c.cargo.join("live-clone/tool/.cargo-lock"));
    let held = cache(&c, now(), false);
    assert!(held.code == 0 && profile.exists(), "{}", held.stdout);
    std::fs::remove_dir_all(c.proc.join("5")).unwrap();
    build(&c, "6", &c.cargo.join("elsewhere/debug/.cargo-lock"));
    let ran = cache(&c, now(), false);
    assert!(ran.code == 0 && ran.stderr.is_empty(), "{}", ran.stderr);
    assert!(!profile.exists(), "{}", ran.stdout);
    assert!(c.cargo.join("live-clone").exists());
}

// Asserts DISK_SWEPT_BY_AGE.live_kept.
#[test]
fn a_planned_profile_stays_where_a_build_holds_or_wrote_it_since_and_else_goes_with_what_a_dead_sweep_left(
) {
    let (base, mut c) = world();
    let profile = c.cargo.join("live-clone/debug");
    let take = |path: &Path, c: &Config, planned: SystemTime| {
        let item = crate::guards::scratch_sweep_hooks::sweep::Item {
            path: path.to_owned(),
            bytes: 0,
            why: "",
        };
        crate::guards::scratch_sweep_hooks::sweep::take(c, &item, planned)
    };
    build(&c, "5", &profile.join(".cargo-lock"));
    assert!(!take(&profile, &c, now()) && profile.exists(), "held");
    std::fs::remove_dir_all(c.proc.join("5")).unwrap();
    let before = now() - Duration::from_secs(40 * HOUR);
    assert!(!take(&profile, &c, before) && profile.exists(), "written");
    let table = std::mem::replace(&mut c.proc, base.join("none"));
    assert!(!take(&profile, &c, now()) && profile.exists(), "unread");
    c.proc = table;
    // a sweep that died between its rename and its removal left this
    let going = c.cargo.join("live-clone/debug-going");
    put(&c.cargo, &going.join("deps/liba-1.rlib"), 30);
    assert!(take(&profile, &c, now()) && !profile.exists() && !going.exists());
    // what is not the cache's goes whatever builds run
    let other = c.state.join("loose");
    std::fs::create_dir_all(&other).unwrap();
    assert!(take(&other, &c, now()) && !other.exists());
}

// Asserts DISK_SWEPT_BY_AGE.landed_scratch.
#[test]
fn a_landing_removes_its_tasks_own_scratch_and_says_which_number_it_left() {
    use std::os::unix::fs::MetadataExt;
    let (base, mut c) = world();
    let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<String>>();
    c.tmp = base.join("tmp");
    c.uid = std::fs::metadata(&c.tmp).unwrap().uid();
    put(&c.tmp, &c.tmp.join("t158/m.py"), 0);
    put(&c.tmp, &c.tmp.join("t160/x"), 0);
    let starts = base.join("starts.jsonl");
    std::fs::write(
        &starts,
        r#"{"feature": "449-rust", "task": "T160", "utc": "2999-01-01T00:00:00Z"}"#,
    )
    .unwrap();
    let s = starts.display().to_string();
    // the git directory is the one holding task-starts.jsonl: the landed task's scratch and handoff scratch go, its note, a log and
    // the shared number's stay
    for f in [
        "t158/tree/a.rs",
        "t158-land.log",
        "l7r-handoffs/T158-scratch/run.sh",
        "l7r-handoffs/T158-a1.md",
        "l7r-handoffs/T160-scratch/x",
    ] {
        put(&base, &base.join(f), 0);
    }
    // a clean scratch worktree idle past the scratch threshold: removed at the landing, not only named
    let tree = crate::guards::scratch_sweep_hooks::sweep::fixture::clean(
        &c.clones,
        &base.join("wt/t7/clean"),
        9,
    );
    // ...and its build directory with it, fresh, while another tree's of a live name stays
    dead(&c.cargo, "clean", 0);
    std::fs::write(
        c.cargo.join("clean/debug/x.d"),
        format!("x: {}/rust/a.rs\n", tree.display()),
    )
    .unwrap();
    let out = with(&args(&["landed", "451", &s, "T158,T160"]), &mut c, now());
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("removed ") && out.stdout.contains("left /tmp/t160*"));
    assert!(out.stdout.contains("removed the clean scratch worktree") && !tree.exists());
    assert!(
        removed(&c, "clean") && !removed(&c, "live-clone"),
        "{}",
        out.stdout
    );
    assert!(out
        .stdout
        .contains("the build directory of the scratch worktree removed with it"));
    assert!(!c.tmp.join("t158").exists() && c.tmp.join("t160").exists());
    assert!(!base.join("t158").exists() && !base.join("l7r-handoffs/T158-scratch").exists());
    assert!(out.stdout.contains("the handoff's scratch folder"));
    for kept in [
        "t158-land.log",
        "l7r-handoffs/T158-a1.md",
        "l7r-handoffs/T160-scratch",
    ] {
        assert!(base.join(kept).exists(), "{kept} kept");
    }
    let none = with(&args(&["landed", "451", &s, "T999"]), &mut c, now());
    assert!(none.code == 0 && none.stdout.is_empty());
    assert_eq!(with(&args(&["landed", "451"]), &mut c, now()).code, 2);
    // where the process table cannot be read, a landing removes nothing
    put(&c.tmp, &c.tmp.join("t161/x"), 0);
    c.proc = base.join("no-proc");
    let blind = with(&args(&["landed", "451", &s, "T161"]), &mut c, now());
    assert!(blind.stdout.is_empty() && c.tmp.join("t161").exists());
}

// Write `path` (and its parents up to `top`) built `m` hours ago, the file last read `a` hours ago.
fn put_times(top: &Path, path: &Path, m: u64, a: u64) {
    put(top, path, m);
    let at = |h: u64| now() - Duration::from_secs(h * HOUR);
    let times = std::fs::FileTimes::new()
        .set_modified(at(m))
        .set_accessed(at(a));
    File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_times(times)
        .unwrap();
}

// A pool tree's `debug/` profile: units of every age, none of which the age rule takes, and two incremental directories of `foo`, one
// stale; the profile last built an hour ago.
fn stale_profile(c: &Config) -> PathBuf {
    let p = c.cargo.join("pool-tree/debug");
    let k = &c.cargo;
    for (f, m, a) in [
        (".fingerprint/foo-aaaa/lib-foo", 100, 100),
        ("deps/libfoo-aaaa.rlib", 100, 100),
        ("deps/foo-aaaa.d", 100, 100),
        (".fingerprint/foo-bbbb/lib-foo", 1, 1),
        ("deps/libfoo-bbbb.rlib", 1, 1),
        (".fingerprint/bar-cccc/lib-bar", 100, 1),
        ("deps/libbar-cccc.rlib", 100, 100),
        (".fingerprint/bar-dddd/lib-bar", 120, 120),
        (".fingerprint/bar-dddd/lib-bar.json", 120, 1),
        (".fingerprint/baz-eeee/lib-baz", 100, 100),
        ("incremental/foo-x1/s-1/f", 100, 100),
        ("incremental/foo-x2/s-2/f", 1, 1),
    ] {
        put_times(k, &p.join(f), m, a);
    }
    p
}

const STALE: &str = "incremental/foo-x1 (";
const KEPT: [&str; 7] = [
    "foo-aaaa",
    "foo-bbbb",
    "bar-cccc",
    "bar-dddd",
    "baz-eeee",
    "incremental/foo-x2",
    "pool-tree/debug (",
];

// Asserts DISK_SWEPT_BY_AGE.incremental_by_age.
#[test]
fn the_cleanup_prunes_a_live_profile_s_stale_incremental_directories_and_no_unit() {
    let (_base, c) = world();
    stale_profile(&c);
    // a dead build directory going whole is listed once, never its stale builds again
    for (f, m) in [
        ("incremental/foo-x1/f", 100),
        (".fingerprint/foo-bbbb/lib-foo", 1),
        ("incremental/foo-x2/f", 1),
    ] {
        put_times(&c.cargo, &c.cargo.join("t42-scratch/debug").join(f), m, m);
    }
    let dry = cache(&c, now(), true).stdout;
    assert!(dry.contains("t42-scratch (") && !dry.contains("t42-scratch/debug/"));
    assert!(dry.contains(&format!("pool-tree/debug/{STALE}")), "{dry}");
    for k in KEPT {
        assert!(!dry.contains(k), "{k}\n{dry}");
    }
}

// Asserts DISK_SWEPT_BY_AGE.live_kept.
// Asserts DISK_SWEPT_BY_AGE.incremental_by_age.
#[test]
fn a_build_elsewhere_holds_no_prune_and_one_in_the_profile_holds_it_all() {
    let (base, c) = world();
    let p = stale_profile(&c);
    // a cargo builds another tree: the prune still runs
    std::fs::create_dir_all(c.proc.join("9")).unwrap();
    std::fs::write(c.proc.join("9/comm"), "cargo\n").unwrap();
    let elsewhere = base.join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    std::os::unix::fs::symlink(&elsewhere, c.proc.join("9/cwd")).unwrap();
    let dry = cache(&c, now(), true);
    assert!(dry.stdout.contains(&format!("pool-tree/debug/{STALE}")));
    // taken while that build runs, unless a build wrote it since the plan
    let item = |p: PathBuf| crate::guards::scratch_sweep_hooks::sweep::Item {
        path: p,
        bytes: 0,
        why: crate::guards::scratch_sweep_hooks::sweep::PRUNED,
    };
    let take = |p: PathBuf| crate::guards::scratch_sweep_hooks::sweep::take(&c, &item(p), now());
    let gone = p.join("incremental/foo-x1");
    put_times(&c.cargo, &gone.join("s-1/f"), 1, 1);
    assert!(!take(gone.clone()) && gone.exists());
    put_times(&c.cargo, &gone.join("s-1/f"), 100, 1);
    assert!(take(gone.clone()) && !gone.exists());
    // a cargo holding the profile's lock holds the whole profile
    std::fs::create_dir_all(c.proc.join("9/fd")).unwrap();
    std::os::unix::fs::symlink(p.join(".cargo-lock"), c.proc.join("9/fd/3")).unwrap();
    let held = cache(&c, now(), true);
    assert!(!held.stdout.contains("pool-tree/debug/"), "{}", held.stdout);
}

// Asserts DISK_SWEPT_BY_AGE.landed_scratch.
#[test]
fn a_landing_takes_its_tasks_scratch_worlds_in_the_landing_session_s_scratchpad() {
    let (base, mut c) = world();
    let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<String>>();
    c.tmp = base.join("tmp");
    std::fs::create_dir_all(&c.tmp).unwrap();
    c.root = base.join("root");
    c.keep = "sess".to_owned();
    // the landing session's scratchpad, under whichever slug holds it
    let pad = c.root.join("-diagram/sess/scratchpad");
    for f in [
        "t158/world/a.rs",
        "t158-sizes.txt",
        "t158r.log",
        "t1580/x",
        "t15-y.txt",
        "t160-shared.log",
        "t163-open/x",
        "t158-held.log",
        "m14/A/x",
        // an entry that names its feature too (`make builder-brief`'s `451-t160-`) is the landing's whatever another feature holds of
        // its number; another feature's, or another number's, stays
        "451-t160-named.log",
        "451-t163/x",
        "451-t158-b.txt",
        "417-t163-theirs.log",
        "4510-t158.log",
        "451-t1580.log",
        "451-x158.log",
    ] {
        put(&base, &pad.join(f), 0);
    }
    // another session's scratchpad is not the landing's
    put(&base, &c.root.join("-diagram/other/scratchpad/t158-q"), 0);
    // a live process holds one file
    std::fs::create_dir_all(c.proc.join("1/fd")).unwrap();
    std::os::unix::fs::symlink(pad.join("t158-held.log"), c.proc.join("1/fd/3")).unwrap();
    // T160: another feature started it within the day; T163: another feature's start, old, its task still open
    let git = base.join("clone/.git");
    std::fs::create_dir_all(&git).unwrap();
    let starts = git.join("task-starts.jsonl");
    std::fs::write(
        &starts,
        concat!(
            r#"{"feature": "449-rust", "task": "T160", "utc": "2999-01-01T00:00:00Z"}"#,
            "\n",
            r#"{"feature": "417-all-seeds-pass", "task": "T163", "utc": "2000-01-01T00:00:00Z"}"#,
            "\n"
        ),
    )
    .unwrap();
    put(
        &base,
        &base.join("clone/specs/open/features/417-all-seeds-pass/tasks.md"),
        0,
    );
    std::fs::write(
        base.join("clone/specs/open/features/417-all-seeds-pass/tasks.md"),
        "- [ ] T163 open\n",
    )
    .unwrap();
    let s = starts.display().to_string();
    let out = with(
        &args(&["landed", "451", &s, "T158,T160,T163"]),
        &mut c,
        now(),
    );
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("a session's scratchpad"));
    for gone in [
        "t158",
        "t158-sizes.txt",
        "t158r.log",
        "451-t160-named.log",
        "451-t163",
        "451-t158-b.txt",
    ] {
        assert!(!pad.join(gone).exists(), "{gone} taken");
    }
    for kept in [
        "t1580",
        "t15-y.txt",
        "t160-shared.log",
        "t163-open",
        "t158-held.log",
        "m14",
        "417-t163-theirs.log",
        "4510-t158.log",
        "451-t1580.log",
        "451-x158.log",
    ] {
        assert!(pad.join(kept).exists(), "{kept} kept");
    }
    assert!(c.root.join("-diagram/other/scratchpad/t158-q").exists());
    // no session to judge, nothing taken
    put(&base, &pad.join("t170/x"), 0);
    c.keep = String::new();
    let blind = with(&args(&["landed", "451", &s, "T170"]), &mut c, now());
    assert!(blind.stdout.is_empty() && pad.join("t170").exists());
}

// Registers `tree` as a worktree `id` of the repository at `repo`: its tree a directory, its admin directory's `gitdir` naming it.
fn register(repo: &Path, id: &str, tree: &Path) {
    let admin = repo.join(".git/worktrees").join(id);
    std::fs::create_dir_all(tree).unwrap();
    std::fs::create_dir_all(&admin).unwrap();
    std::fs::write(admin.join("gitdir"), format!("{}/.git\n", tree.display())).unwrap();
}

// The develop branch layout's switch: the mirror's registry names the coordinator's tree.
fn coordinator_at(mirror: &Path, tree: &Path) {
    l7r_text::builder_pool::write(
        &mirror.join(".git"),
        &[l7r_text::builder_pool::Tree {
            tree: tree.to_path_buf(),
            feature: String::new(),
            tasks: vec![l7r_text::builder_pool::COORDINATOR.to_owned()],
            since: String::new(),
        }],
    )
    .unwrap();
}

// In the develop branch layout the main checkout's own trees under `.worktrees/` (the coordinator's, a builder's) are the pool's,
// never named as scratch at the floor; a worktree of the mirror elsewhere still is. With no coordinator's entry `.worktrees/` is no
// clones directory, so its trees are named.
#[test]
fn in_the_develop_branch_layout_the_floor_names_none_of_the_main_checkout_s_own_trees() {
    let (base, c) = world();
    let own = c.mirror.join(".worktrees");
    let scratch = base.join("tmp/t9/m");
    for (id, tree) in [
        ("coordinator", own.join("coordinator")),
        ("b1", own.join("b1")),
        ("m", scratch.clone()),
    ] {
        register(&c.mirror, id, &tree);
    }
    coordinator_at(&c.mirror, &own.join("coordinator"));
    let named = trees(&c, now()).join("\n");
    let want = format!("scratch worktree {} (", scratch.display());
    assert!(named.contains(&want), "{named}");
    assert!(!named.contains("/.worktrees/"), "{named}");
    std::fs::remove_file(c.mirror.join(".git/builder-pool.json")).unwrap();
    let today = trees(&c, now()).join("\n");
    for t in ["coordinator", "b1"] {
        let line = format!("scratch worktree {} (", own.join(t).display());
        assert!(today.contains(&line), "{line} in {today}");
    }
}

// A tree the registry names is the pool's, never scratch, even while it is free and the registry names no coordinator's tree, which is
// what marks the develop branch layout. Were it named, the notice would offer a `worktree remove --force` for a pool tree. An
// unregistered tree is still scratch.
#[test]
fn a_tree_the_registry_names_free_is_never_named_as_scratch() {
    let (base, c) = world();
    let own = c.mirror.join(".worktrees");
    let scratch = base.join("tmp/t9/m");
    for (id, tree) in [("b1", own.join("b1")), ("m", scratch.clone())] {
        register(&c.mirror, id, &tree);
    }
    l7r_text::builder_pool::write(
        &c.mirror.join(".git"),
        &[l7r_text::builder_pool::Tree {
            tree: own.join("b1"),
            feature: String::new(),
            tasks: Vec::new(),
            since: String::new(),
        }],
    )
    .unwrap();
    let named = trees(&c, now()).join("\n");
    let want = format!("scratch worktree {} (", scratch.display());
    assert!(named.contains(&want), "{named}");
    assert!(!named.contains("/.worktrees/b1"), "{named}");
}

// A filing's standing tree (511 T29) stays for the next filing, so a landing's list never tells its reader to remove it; another scratch
// worktree in the same git directory is still named.
// Asserts DISK_SWEPT_BY_AGE.scratch_by_age.
#[test]
fn a_filing_s_standing_tree_is_never_named_as_scratch() {
    let (_base, c) = world();
    let standing = c.mirror.join(".git/l7r-filing-0-diagram-.git");
    let left = c.mirror.join(".git/l7r-rows-filed");
    for (id, tree) in [("standing", &standing), ("left", &left)] {
        register(&c.mirror, id, tree);
    }
    let named = trees(&c, now()).join("\n");
    let want = format!("scratch worktree {} (", left.display());
    assert!(named.contains(&want), "{named}");
    assert!(!named.contains("l7r-filing-"), "{named}");
}

// Catches an `S` id read as no task at all, and a landed S2 taking the marks or the git directory's scratch of a feature's T2.
// Asserts DISK_SWEPT_BY_AGE.landed_scratch.
#[test]
fn a_standalone_task_s_landing_removes_what_names_it_and_no_t2_s() {
    use std::os::unix::fs::MetadataExt;
    let (base, mut c) = world();
    c.tmp = base.join("tmp");
    c.uid = std::fs::metadata(&c.tmp).unwrap().uid();
    let starts = base.join("starts.jsonl");
    std::fs::write(&starts, "").unwrap();
    let marks = base.join(l7r_records::features::marks::DIR);
    let gone = [
        c.tmp.join("standalone-s2-x.log"),
        marks.join("standalone-tasks/S2.json"),
    ];
    let kept = [
        c.tmp.join("t2/x"),
        base.join("t2/x"),
        marks.join("498-standalone-tasks/T2.json"),
    ];
    for f in gone.iter().chain(&kept) {
        put(&base, f, 0);
    }
    let args = ["landed", "standalone", &starts.display().to_string(), "S2"].map(str::to_owned);
    let out = with(&args, &mut c, now());
    assert_eq!(out.code, 0);
    for f in &gone {
        assert!(!f.exists(), "{}", f.display());
    }
    for f in &kept {
        assert!(f.exists(), "{}", f.display());
    }
}
