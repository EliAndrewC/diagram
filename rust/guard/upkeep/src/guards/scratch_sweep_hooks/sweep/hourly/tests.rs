// The hourly sweep on a scratch main checkout, build cache and `/tmp`: the clock is set on, so that what a test does not freshen is old.

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant, SystemTime};

use super::{aged, live_paths, run, under, walk, Round, PARTS};
use crate::guards::scratch_sweep_hooks::{with, Config};
use karo_os::tempdir::TempDir;
use karo_os::tool::flock_within;

const HOUR: u64 = 3600;

// The clock `hours` from now.
pub(super) fn at(hours: u64) -> SystemTime {
    SystemTime::now() + Duration::from_secs(hours * HOUR)
}

pub(super) fn put(path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, "x".repeat(5000)).unwrap();
}

// Everything under `path` written at `when`.
pub(super) fn written(path: &Path, when: SystemTime) {
    super::walk(path, |p, _| {
        std::fs::File::open(p).unwrap().set_modified(when).unwrap();
        true
    });
}

// A process whose working directory is `cwd`.
pub(super) fn hold(cwd: &Path) -> Child {
    Command::new("sleep")
        .arg("60")
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .spawn()
        .unwrap()
}

pub(super) fn drop_held(mut p: Child) {
    p.kill().unwrap();
    p.wait().unwrap();
}

// A main checkout whose registry holds a coordinator's tree and the builder's trees `b1` and `b2`.
pub(super) fn world(tag: &str) -> (TempDir, Config) {
    karo_os::log::quiet();
    let base = TempDir::new(&format!("hourly-{tag}"));
    let mut c = Config::from_env(&|_| None, 4242);
    c.uid = std::os::unix::fs::MetadataExt::uid(&std::fs::metadata(&*base).unwrap());
    c.root = base.join("tmp/claude-1");
    c.state = base.join("state");
    c.cargo = base.join("cargo");
    c.clones = base.join("clones");
    c.mirror = base.join("karo");
    c.tmp = base.join("tmp");
    c.lock_wait = 60.0;
    c.floor = 0;
    c.hourly.pause = Duration::ZERO;
    for d in [&c.root, &c.state, &c.cargo, &c.clones] {
        std::fs::create_dir_all(d).unwrap();
    }
    let mut trees = Vec::new();
    for (name, task) in [("coordinator", "coordinator"), ("b1", "T1"), ("b2", "T2")] {
        let tree = c.mirror.join(".worktrees").join(name);
        std::fs::create_dir_all(&tree).unwrap();
        let admin = c.mirror.join(".git/worktrees").join(name);
        std::fs::create_dir_all(&admin).unwrap();
        std::fs::write(admin.join("gitdir"), tree.join(".git").to_str().unwrap()).unwrap();
        trees.push(serde_json::json!({"tree": tree, "feature": "1", "tasks": [task], "since": ""}));
    }
    let pool = serde_json::json!({"trees": trees}).to_string();
    std::fs::write(c.mirror.join(".git/builder-pool.json"), pool).unwrap();
    (base, c)
}

// A profile with every store, one unit and one incremental directory.
pub(super) fn profile(p: &Path) {
    for f in [
        ".fingerprint/a-00000000000000a1/lib-a",
        "deps/liba-00000000000000a1.rlib",
        "build/a-00000000000000a1/out",
        "incremental/a-1/s/x.o",
        "karo-gate",
    ] {
        put(&p.join(f));
    }
}

pub(super) fn act(c: &Config, now: SystemTime) -> String {
    let r = run(c, now, true);
    assert_eq!((r.code, &*r.stderr), (0, ""));
    r.stdout
}

// A sweep's own steps, for a test that asks one of them.
fn round(c: &Config, now: SystemTime) -> Round<'_> {
    Round::new(c, now, true)
}

// The entries the last sweep's record gives `part`.
fn entries(c: &Config, part: &str) -> u64 {
    let file = c.mirror.join(".git/karo-lane/disk-sweep.jsonl");
    let text = std::fs::read_to_string(file).unwrap();
    let line: serde_json::Value = serde_json::from_str(text.lines().last().unwrap()).unwrap();
    line["parts"][part]["entries"].as_u64().unwrap()
}

// Asserts DISK_SWEPT_BY_AGE.only_under_root.
#[test]
fn a_path_is_given_back_only_strictly_under_a_real_root_and_through_no_link() {
    let base = TempDir::new("hourly-under");
    let root = base.join("root");
    put(&root.join("a/b"));
    put(&base.join("out/b"));
    symlink(base.join("out"), root.join("link")).unwrap();
    symlink(root.join("a"), root.join("inner")).unwrap();
    symlink(&root, base.join("rootlink")).unwrap();
    let text = |tail: &str| PathBuf::from(format!("{}{tail}", root.display()));
    assert_eq!(under(&root, &text("/a")), Some(root.join("a")));
    assert_eq!(under(&root, &text("/a/b")), Some(root.join("a/b")));
    for (tail, why) in [
        ("", "the root itself"),
        ("/", "an empty name"),
        ("//a", "an empty part"),
        ("/a/", "an empty part at the end"),
        ("/./a", "a dot"),
        ("/a/../a", "a step upward"),
        ("/../out/b", "a step out of the root"),
        ("/link", "a link"),
        ("/link/b", "through a link out of the root"),
        ("/inner/b", "through a link that stays inside"),
        ("/none", "nothing there"),
    ] {
        assert_eq!(under(&root, &text(tail)), None, "{why}");
    }
    assert_eq!(under(&root, &base.join("out/b")), None);
    assert_eq!(under(&root, Path::new("a")), None);
    assert_eq!(under(Path::new(""), &root), None);
    assert_eq!(under(Path::new("/"), &root), None);
    // the root a link, or a file
    let linked = base.join("rootlink");
    assert_eq!(under(&linked, &linked.join("a")), None);
    assert_eq!(under(&root.join("a/b"), &root.join("a/b/c")), None);
}

// Asserts DISK_SWEPT_BY_AGE.only_under_root.
#[test]
fn a_cache_or_a_kept_folder_that_is_a_link_loses_nothing() {
    let (base, mut c) = world("links");
    let real = base.join("elsewhere");
    profile(&real.join("cargo/lost/debug"));
    put(&real.join("kept/top/x"));
    put(&real.join("group/x"));
    put(&c.tmp.join("work/x"));
    symlink(real.join("cargo"), base.join("cargo-link")).unwrap();
    c.cargo = base.join("cargo-link");
    symlink(real.join("kept"), c.mirror.join(".git/karo-tmp-kept")).unwrap();
    act(&c, at(900));
    // the group a link in a real kept folder: nothing is moved through it
    std::fs::remove_file(c.mirror.join(".git/karo-tmp-kept")).unwrap();
    std::fs::create_dir(c.mirror.join(".git/karo-tmp-kept")).unwrap();
    symlink(real.join("group"), c.mirror.join(".git/karo-tmp-kept/top")).unwrap();
    act(&c, at(900));
    for kept in ["cargo/lost/debug/karo-gate", "kept/top/x", "group/x"] {
        assert!(real.join(kept).exists(), "{kept}");
    }
    assert!(c.tmp.join("work/x").exists() && !real.join("group/work").exists());
}

// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn it_only_lists_without_act_and_records_a_line_with_it() {
    let (_base, mut c) = world("dry");
    let lost = c.cargo.join("lost");
    profile(&lost.join("debug"));
    put(&c.tmp.join("work/x"));
    let record = c.mirror.join(".git/karo-lane/disk-sweep.jsonl");
    for args in [vec!["hourly"], vec!["hourly", "DRY=0"]] {
        let args: Vec<String> = args.into_iter().map(str::to_owned).collect();
        let r = with(&args, &mut c, at(30));
        assert_eq!(r.code, 0);
        assert!(r.stdout.contains("would sweep") && r.stdout.contains("DRY=0 does it"));
        assert!(lost.exists() && c.tmp.join("work").exists() && !record.exists());
    }
    let r = with(&["hourly".to_owned(), "act".to_owned()], &mut c, at(30));
    assert!(r.stdout.contains("swept, by part") && !r.stdout.contains("DRY=0"));
    assert!(r.stdout.contains("  lost\n"), "{}", r.stdout);
    assert!(!lost.exists() && !c.tmp.join("work").exists());
    assert_eq!((entries(&c, "gone"), entries(&c, "moved")), (1, 1));
}

// Asserts DISK_SWEPT_BY_AGE.dead_directory.
#[test]
fn the_output_of_a_tree_that_is_gone_goes_whole_and_one_in_use_or_fresh_stays() {
    let (_base, c) = world("gone");
    for name in ["lost", "used", "fresh", "clone", "coordinator"] {
        profile(&c.cargo.join(name).join("debug"));
    }
    written(&c.cargo.join("fresh"), at(30));
    let held = hold(&c.cargo.join("used"));
    act(&c, at(30));
    let left: Vec<String> = super::children(&c.cargo)
        .into_iter()
        .map(|(_, n, _)| n)
        .collect();
    drop_held(held);
    assert!(!left.contains(&"lost".to_owned()));
    assert_eq!(left.len(), 4, "{left:?}");
}

// Asserts DISK_SWEPT_BY_AGE.busy_incremental.
// Asserts DISK_SWEPT_BY_AGE.live_kept.
#[test]
fn a_tree_whose_own_build_runs_is_passed_over_and_the_others_are_swept() {
    let (_base, c) = world("busy");
    let dir = |name: &str| c.cargo.join(name).join("debug/incremental/a-1");
    for name in ["b1", "b2", "coordinator"] {
        profile(&c.cargo.join(name).join("debug"));
    }
    put(&c.cargo.join("b2/debug/incremental/a-2/s/x.o"));
    written(&c.cargo.join("b2/debug/incremental/a-2"), at(30));
    // a process that only runs a tool there holds up nothing
    let tool = hold(&c.cargo.join("b2/debug"));
    let build = hold(&c.cargo.join("b1/debug/deps"));
    let said = act(&c, at(30));
    drop_held(build);
    drop_held(tool);
    assert!(said.contains("passed over, their own build runs: b1\n"));
    assert!(dir("b1").exists() && !dir("b2").exists() && !dir("coordinator").exists());
    assert!(c.cargo.join("b2/debug/incremental/a-2").exists());
    assert_eq!(entries(&c, "incremental"), 2);
}

// Asserts DISK_SWEPT_BY_AGE.live_kept.
#[test]
fn a_profile_whose_cargo_lock_is_taken_is_left_and_unread_processes_leave_everything() {
    let (base, mut c) = world("lock");
    let debug = c.cargo.join("b1/debug");
    profile(&debug);
    // a process table that names no holder, so the lock alone says that a build began
    c.proc = base.join("proc");
    std::fs::create_dir_all(&c.proc).unwrap();
    let lock = flock_within(&debug.join(".cargo-lock"), 60.0)
        .unwrap()
        .unwrap();
    act(&c, at(30));
    assert!(debug.join("incremental/a-1").exists());
    drop(lock);
    c.proc = base.join("none");
    let r = run(&c, at(30), true);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("could not be read"));
    round(&c, at(30)).tree(&c.cargo.join("b1"), "b1", true);
    assert!(debug.join("incremental/a-1").exists());
}

// Asserts DISK_SWEPT_BY_AGE.builder_tools.
#[test]
fn a_builder_s_tool_stores_go_but_not_its_programs_nor_another_tree_s_nor_one_it_builds() {
    let (_base, c) = world("tool");
    for name in ["b1", "b2", "coordinator"] {
        profile(&c.cargo.join(name).join("tool"));
    }
    written(&c.cargo.join("b2/tool/.fingerprint"), at(29));
    act(&c, at(30));
    let stands = |name: &str, f: &str| c.cargo.join(name).join("tool").join(f).exists();
    for store in [".fingerprint", "deps", "build", "incremental"] {
        assert!(!stands("b1", store), "{store}");
    }
    assert!(stands("b1", "karo-gate") && stands("b2", "deps") && stands("coordinator", "deps"));
    assert_eq!(entries(&c, "tool"), 4);
}

// Asserts DISK_SWEPT_BY_AGE.old_versions.
#[test]
fn a_replaced_artifact_goes_with_its_fingerprint_and_stays_where_a_build_has_the_lock() {
    let (base, mut c) = world("old");
    let debug = c.cargo.join("coordinator/debug");
    for hash in ["00000000000000a1", "00000000000000a2"] {
        let print = debug.join(format!(".fingerprint/a-{hash}"));
        put(&print.join("lib-a"));
        std::fs::write(print.join("lib-a.json"), r#"{"deps":[]}"#).unwrap();
        put(&debug.join(format!("deps/liba-{hash}.rlib")));
    }
    written(&debug.join(".fingerprint/a-00000000000000a2"), at(1));
    let first = debug.join("deps/liba-00000000000000a1.rlib");
    c.proc = base.join("proc");
    std::fs::create_dir_all(&c.proc).unwrap();
    let lock = flock_within(&debug.join(".cargo-lock"), 60.0)
        .unwrap()
        .unwrap();
    act(&c, at(30));
    assert!(first.exists());
    drop(lock);
    act(&c, at(30));
    let print = debug.join(".fingerprint/a-00000000000000a1");
    assert!(!first.exists() && !print.exists());
    assert!(debug.join("deps/liba-00000000000000a2.rlib").exists());
    assert_eq!(entries(&c, "old"), 2);
}

// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn a_sweep_out_of_time_stops_and_the_next_begins_after_the_last_tree_done() {
    let (_base, mut c) = world("cut");
    for name in ["b1", "b2"] {
        profile(&c.cargo.join(name).join("debug"));
    }
    let kept = c.mirror.join(".git/karo-tmp-kept/top/x");
    put(&kept);
    put(&c.tmp.join("work/x"));
    c.hourly.within = Duration::ZERO;
    assert!(act(&c, at(900)).contains("its time ran out"));
    assert_eq!(
        lines(&c)[1]["folders"],
        serde_json::json!({"reached": 0, "of": 2})
    );
    assert!(c.cargo.join("b1/debug/incremental/a-1").exists());
    assert!(kept.exists() && c.tmp.join("work").exists());
    c.hourly.within = Duration::from_secs(600);
    let mark = c.state.join("hourly-at");
    std::fs::write(&mark, "b1").unwrap();
    let said = act(&c, at(30));
    assert!(said.find("  b2\n") < said.find("  b1\n"), "{said}");
    assert_eq!(lines(&c)[3]["folders"]["reached"], 2);
    assert_eq!(std::fs::read_to_string(&mark).unwrap(), "b1");
}

// Catches a builder's large scratch, written there from the start, that the sweep never takes, takes in parts or takes too soon.
// Asserts DISK_SWEPT_BY_AGE.scratch_moved.
#[test]
fn a_builder_s_large_scratch_goes_whole_once_it_has_stood_its_days() {
    let (_base, c) = world("large");
    let common = c.mirror.join(".git");
    let own = karo_lane_facts::builder_brief::large_scratch(&common, "standalone", "S1582");
    let copy = std::path::PathBuf::from(format!("{own}replay"));
    put(&copy.join("a/x"));
    put(&copy.join("y"));
    act(&c, at(71));
    assert!(copy.join("a/x").exists() && copy.join("y").exists());
    act(&c, at(73));
    assert!(!copy.exists());
}

// Catches the external drive's folder of large scratch never emptied, taken whole as a build directory no tree is left of, or its bytes
// counted as the laptop's.
// Asserts DISK_SWEPT_BY_AGE.scratch_moved.
#[test]
fn a_builder_s_scratch_on_the_external_drive_goes_entry_by_entry_and_is_counted_apart() {
    let (base, c) = world("large-outside");
    let drive = base.join("ext/builds");
    put(&drive.join("b1/debug/x"));
    std::os::unix::fs::symlink(drive.join("b1"), c.cargo.join("b1")).unwrap();
    std::fs::write(drive.join(karo_lane_facts::builds_outside::MARKER), "").unwrap();
    // the settings are read in the coordinator's tree
    let set = karo_lane_facts::knobs::clone_of(&c.mirror.join(".git")).join(".settings");
    std::fs::create_dir_all(&set).unwrap();
    let list = serde_json::json!({
        "builds-outside": {"takes": "trees", "default": "b1"},
        "builds-outside-at": {"takes": "folder", "default": drive}
    });
    std::fs::write(set.join("knobs.json"), list.to_string()).unwrap();
    let own = drive.join("scratch/532-t92-target");
    put(&own.join("debug/x"));
    act(&c, at(71));
    assert!(own.join("debug/x").exists());
    act(&c, at(73));
    assert!(!own.exists() && drive.join("scratch").exists());
    assert_eq!(entries(&c, "kept"), 0);
}

// Asserts DISK_SWEPT_BY_AGE.scratch_moved.
#[test]
fn idle_scratch_is_moved_whole_and_what_is_used_fresh_small_or_read_later_stays() {
    let (_base, c) = world("moved");
    let output = "claude-1/-p/s1/tasks/t.output";
    let going = [
        ("karo-check/one/a/b", "karo-check/one/a/b"),
        ("karo-pass/two", "karo-pass/two"),
        // its name is taken there by an earlier move
        ("work/x", "top/work.2/x"),
        ("tmp.abc/x", "top/tmp.abc/x"),
        (output, "tasks/s1-t.output"),
    ];
    let staying = [
        "used/x",
        "fresh/x",
        "small.lock",
        "karo-dl/x",
        "secret/github-credentials",
        "claude-1/-p/s1/notes",
    ];
    for f in going.iter().map(|(from, _)| from).chain(&staying) {
        put(&c.tmp.join(f));
    }
    symlink("/etc", c.tmp.join("link")).unwrap();
    symlink("b", c.tmp.join("karo-check/one/a/c")).unwrap();
    std::fs::write(c.tmp.join("large.log"), vec![7; 2_000_000]).unwrap();
    written(&c.tmp.join("fresh"), at(29));
    let kept = c.mirror.join(".git/karo-tmp-kept");
    put(&kept.join("top/work/before"));
    let held = hold(&c.tmp.join("used"));
    act(&c, at(30));
    drop_held(held);
    for (from, to) in going {
        assert!(kept.join(to).is_file(), "{to}");
        // the bundles and the passes are read through their folder's link as before (`homed.rs`)
        let through = from.starts_with("karo-");
        assert_eq!(c.tmp.join(from).exists(), through, "{from}");
    }
    assert!(kept.join("karo-check/one/a/c").is_symlink());
    assert!(kept.join("top/work/before").exists() && kept.join("top/large.log").exists());
    for f in staying {
        assert!(c.tmp.join(f).exists(), "{f}");
    }
    assert!(c.tmp.join("link").is_symlink() && !c.tmp.join("large.log").exists());
    assert_eq!(entries(&c, "moved"), 6);
}

// Asserts DISK_SWEPT_BY_AGE.scratch_moved.
#[test]
fn scratch_stays_where_the_disk_it_would_go_to_is_short_or_its_copy_fails() {
    let (_base, mut c) = world("short");
    put(&c.tmp.join("work/x"));
    c.floor = u64::MAX / 2;
    act(&c, at(30));
    assert!(c.tmp.join("work/x").exists());
    // a part left from a sweep cut short stands in the way until its days are over
    c.floor = 0;
    put(&c.mirror.join(".git/karo-tmp-kept/top/.part-work/y"));
    act(&c, at(30));
    assert!(c.tmp.join("work/x").exists());
    act(&c, at(80));
    assert!(!c.tmp.join("work").exists());
    let mut round = round(&c, at(30));
    round.shift(&c.tmp.join("none"), "top", "none", at(20));
    assert_eq!(round.freed(), 0);
}

// Asserts DISK_SWEPT_BY_AGE.scratch_moved.
#[test]
fn moved_scratch_is_deleted_once_it_has_stood_its_days_counted_from_the_move() {
    let (_base, c) = world("kept");
    let kept = c.mirror.join(".git/karo-tmp-kept");
    for f in ["top/a/x", "karo-check/b/x", "loose", "top/used/x"] {
        put(&kept.join(f));
    }
    // written long before it was moved here
    written(&kept, SystemTime::now() - Duration::from_secs(900 * HOUR));
    act(&c, at(70));
    assert!(kept.join("top/a").exists() && kept.join("loose").exists());
    let held = hold(&kept.join("top/used"));
    act(&c, at(74));
    drop_held(held);
    assert!(!kept.join("top/a").exists() && !kept.join("karo-check/b").exists());
    assert!(!kept.join("loose").exists() && kept.join("top/used/x").exists());
    assert_eq!(entries(&c, "kept"), 3);
}

// Catches a kept entry read through to its last file though its own time already shows it too young, and one judged by its own time alone.
// Asserts DISK_SWEPT_BY_AGE.scratch_moved.
#[test]
fn an_entry_moved_lately_costs_one_look_and_an_old_one_with_a_fresh_file_stays() {
    let (_base, c) = world("look");
    let entry = c.mirror.join(".git/karo-tmp-kept/top/a");
    for f in ["x", "b/y", "b/z"] {
        put(&entry.join(f));
    }
    let looks = |cutoff: SystemTime| {
        let mut seen = 0;
        let old = walk(&entry, |_, m| {
            seen += 1;
            aged(m, cutoff)
        });
        (old, seen)
    };
    assert_eq!(looks(at(0) - Duration::from_secs(HOUR)), (false, 1));
    assert_eq!(looks(at(1)), (true, 5));
    // the sweep's cutoff, 74 h on less its 72, is 2 h from now
    written(&entry.join("b/z"), at(3));
    act(&c, at(74));
    assert!(entry.join("x").exists());
    written(&entry.join("b/z"), at(1));
    act(&c, at(74));
    assert!(!entry.exists());
}

// Catches the kept scratch put before the build directories, whose share of the time its walks then use up, and the kept scratch taking
// what is left for `/tmp`.
// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn the_build_directories_come_before_the_kept_scratch_which_leaves_time_for_tmp() {
    let (_base, mut c) = world("order");
    let top = c.mirror.join(".git/karo-tmp-kept/top");
    profile(&c.cargo.join("b1/debug"));
    put(&top.join("a/x"));
    put(&c.tmp.join("work/x"));
    // past the kept scratch's share, within `/tmp`'s
    c.hourly.within = Duration::from_secs(10_000);
    let mut late = round(&c, at(900));
    late.began = Instant::now()
        .checked_sub(Duration::from_secs(8500))
        .unwrap();
    late.sweep(&live_paths(&c.proc).unwrap());
    assert!(late.cut && late.reached.is_empty() && top.join("a/x").exists());
    assert!(!c.tmp.join("work").exists() && top.join("work/x").exists());
    // the mark is written as a build directory is done, and the group's folder changes as an entry of it goes
    c.hourly.pause = Duration::from_millis(50);
    act(&c, at(900));
    let changed = |p: &Path| std::fs::metadata(p).unwrap().modified().unwrap();
    assert!(!top.join("a").exists());
    assert!(changed(&c.state.join("hourly-at")) < changed(&top));
}

// The lines of the sweeps' record.
fn lines(c: &Config) -> Vec<serde_json::Value> {
    let text = std::fs::read_to_string(c.mirror.join(".git/karo-lane/disk-sweep.jsonl"));
    let text = text.unwrap_or_default();
    text.lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn a_sweep_records_its_start_before_the_lock_and_then_its_end_or_why_it_gave_up() {
    let (_base, mut c) = world("started");
    c.hourly.lock = Duration::ZERO;
    let lock = flock_within(&c.state.join("lock"), 60.0).unwrap().unwrap();
    let r = run(&c, at(30), true);
    assert!(r.code == 1 && r.stderr.contains("another sweep holds the lock"));
    let [start, end] = &lines(&c)[..] else {
        panic!("not two lines");
    };
    // no line that only starts or gives up reads as an end; the limit is 0 + 900 + 120 + 300 s
    assert!(start["utc"].is_null() && end["utc"].is_null());
    assert_eq!(start["limit"], 1320.0);
    assert!(end["refused"].as_str().unwrap().contains("holds the lock"));
    assert!(start["started"].is_string() && start["pid"].is_u64());
    assert_eq!(
        (&start["started"], &start["pid"]),
        (&end["started"], &end["pid"])
    );
    // a list alone writes nothing, whatever holds the lock
    assert_eq!(run(&c, at(30), false).code, 0);
    assert_eq!(lines(&c).len(), 2);
    // one that waits is made once the lock is let go
    c.hourly.lock = Duration::from_secs(60);
    std::thread::scope(|s| {
        let made = s.spawn(|| run(&c, at(31), true).code);
        while lines(&c).len() < 3 {
            std::thread::yield_now();
        }
        drop(lock);
        assert_eq!(made.join().unwrap(), 0);
    });
    let all = lines(&c);
    assert!(all.len() == 4 && all[3]["utc"].is_string());
    assert_eq!(all[2]["started"], all[3]["started"]);
    // the live processes not read
    c.proc = c.mirror.join("none");
    assert_eq!(run(&c, at(32), true).code, 1);
    let why = lines(&c)[5]["refused"].clone();
    assert!(why.as_str().unwrap().contains("could not be read"));
}

// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn a_record_not_written_is_said_and_the_sweep_is_made() {
    let (_base, c) = world("unwritten");
    let lost = c.cargo.join("lost");
    profile(&lost.join("debug"));
    put(&c.mirror.join(".git/karo-lane"));
    let r = run(&c, at(30), true);
    assert!(r.code == 1 && r.stderr.contains("record could not be written"));
    assert!(!lost.exists());
}

// Asserts DISK_SWEPT_BY_AGE.only_under_root.
#[test]
fn what_would_not_go_is_not_counted() {
    let (_base, c) = world("stays");
    put(&c.cargo.join("x/github-credentials"));
    let mut round = round(&c, at(30));
    assert!(!round.remove(super::Part::Old, &c.cargo, &c.cargo.join("x")));
    assert!(!round.remove(super::Part::Old, &c.cargo, &c.cargo));
    assert_eq!(round.freed(), 0);
}

// Would catch: a linked build directory whose old builds nobody ever sweeps, since the sweep follows no link; one swept while a process
// holds it by its real path; or its bytes counted as freed on the laptop's disk.
// Asserts DISK_SWEPT_BY_AGE.outside_swept_too.
#[test]
fn the_build_directories_on_the_external_drive_are_swept_and_counted_apart() {
    let (base, c) = world("outside");
    let drive = base.join("ext/builds");
    for name in ["b1", "b2"] {
        profile(&drive.join(name).join("debug"));
        put(&drive.join(name).join("debug/incremental/a-1/x"));
        std::os::unix::fs::symlink(drive.join(name), c.cargo.join(name)).unwrap();
    }
    let old = |name: &str| drive.join(name).join("debug/incremental/a-1").exists();
    let last = || lines(&c).pop().unwrap()["outside"].clone();
    // no marker: the drive is not there, and nothing is asked of it
    act(&c, at(30));
    assert!(old("b1") && old("b2"));
    assert_eq!(last(), serde_json::json!({}));
    std::fs::write(drive.join(karo_lane_facts::builds_outside::MARKER), "").unwrap();
    let held = hold(&drive.join("b2/debug/deps"));
    act(&c, at(30));
    drop_held(held);
    assert!(!old("b1") && old("b2"));
    let at = drive.display().to_string();
    assert!(last()[&at].as_u64().unwrap() > 0);
    assert_eq!(entries(&c, "incremental"), 0);
}
