// The dead builds on a fixture: a main checkout with two pool trees, each with its Cargo.lock and a `debug/` profile holding a removed
// crate, its dependent, the dependent's dependent, their live rebuilds and the incremental directories of each.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::{due, held, moved, plan, remove, split, stable_id, Lock, RETRY, WHY};
use crate::guards::scratch_sweep_hooks::{with, Config};
use karo_os::tempdir::TempDir;

// The removed crate still in the lock, every crate depending as it did.
const OLD: &str = r#"
[[package]]
name = "karo_gone"

[[package]]
name = "karo_a"
dependencies = [
 "karo_gone",
 "serde 1.0.1",
]

[[package]]
name = "karo_b"
dependencies = [
 "karo_a",
]

[[package]]
name = "serde"
"#;
// The removed crate gone, `karo_a` no longer depending on it.
const NEW: &str = r#"
[[package]]
name = "karo_a"
dependencies = [
 "serde 1.0.1",
]

[[package]]
name = "karo_b"
dependencies = [
 "karo_a",
]

[[package]]
name = "serde"
"#;

fn put(path: &Path, text: impl AsRef<[u8]>) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// The 13 base-36 digits naming the incremental directory of the crate whose stable id is `id`.
fn digits(mut id: u64) -> String {
    let mut out = Vec::new();
    for _ in 0..13 {
        out.push(char::from_digit(u32::try_from(id % 36).unwrap(), 36).unwrap());
        id /= 36;
    }
    out.iter().rev().collect()
}

// A unit `<package>-<hash>` of fingerprint `print`, built on `deps` (a crate's name, its fingerprint).
fn unit(p: &Path, package: &str, hash: &str, print: u64, deps: &[(&str, u64)]) {
    let dir = p.join(format!(".fingerprint/{package}-{hash}"));
    put(
        &dir.join(format!("lib-{package}")),
        format!("{:016x}", print.swap_bytes()),
    );
    let deps: Vec<_> = deps
        .iter()
        .map(|(n, f)| serde_json::json!([7, n, false, f]))
        .collect();
    put(
        &dir.join(format!("lib-{package}.json")),
        serde_json::json!({ "deps": deps }).to_string(),
    );
    put(&p.join(format!("deps/{package}-{hash}.d")), "x");
}

// That unit's library, its metadata holding the stable id `id`.
fn library(p: &Path, package: &str, hash: &str, id: u64) {
    let mut bytes = b"rust metadata ".to_vec();
    bytes.extend(id.to_le_bytes());
    bytes.extend(b" and more");
    put(&p.join(format!("deps/lib{package}-{hash}.rmeta")), bytes);
}

fn incremental(p: &Path, name: &str, id: u64, stem: &str) -> PathBuf {
    let dir = p.join(format!("incremental/{name}-{}", digits(id)));
    put(&dir.join(format!("s-1/{stem}.o")), "x");
    put(&dir.join("s-1.lock"), "");
    dir
}

const GONE: &str = "00000000000000a1";
const A_OLD: &str = "00000000000000a2";
const B_OLD: &str = "00000000000000a3";
const A_NEW: &str = "00000000000000b2";
const B_NEW: &str = "00000000000000b3";
const SERDE: &str = "00000000000000c1";
const STEM_OLD: &str = "aaaaaaaaaaaaaaaaaaaaaaaa1";
const STEM_NEW: &str = "aaaaaaaaaaaaaaaaaaaaaaaa2";

// Every build of the profile `p`.
fn builds(p: &Path) {
    unit(p, "serde", SERDE, 9, &[]);
    library(p, "serde", SERDE, 900);
    unit(p, "karo_gone", GONE, 1, &[("serde", 9)]);
    library(p, "karo_gone", GONE, 101);
    let old = [("karo_gone", 1), ("serde", 9), ("build_script_build", 77)];
    unit(p, "karo_a", A_OLD, 2, &old);
    library(p, "karo_a", A_OLD, 102);
    unit(p, "karo_b", B_OLD, 3, &[("karo_a", 2), ("karo_b", 88)]);
    let binary = format!("deps/karo_b-{B_OLD}");
    put(&p.join(binary), format!("ELF {STEM_OLD}.o symbols"));
    put(&p.join(format!("build/karo_b-{B_OLD}/out/x")), "x");
    unit(p, "karo_a", A_NEW, 12, &[("serde", 9)]);
    library(p, "karo_a", A_NEW, 112);
    unit(p, "karo_b", B_NEW, 13, &[("karo_a", 12)]);
    let binary = format!("deps/karo_b-{B_NEW}");
    put(&p.join(binary), format!("ELF {STEM_NEW}.o symbols"));
    incremental(p, "karo_gone", 101, "c1");
    incremental(p, "karo_a", 102, "c2");
    incremental(p, "karo_b", 103, STEM_OLD);
    incremental(p, "karo_a", 112, "c3");
    incremental(p, "karo_b", 113, STEM_NEW);
    incremental(p, "karo_a", 999, "c4");
}

// The dead of [`builds`] under [`NEW`].
fn dead_of(p: &Path) -> Vec<PathBuf> {
    vec![
        p.join(format!(".fingerprint/karo_gone-{GONE}")),
        p.join(format!(".fingerprint/karo_a-{A_OLD}")),
        p.join(format!(".fingerprint/karo_b-{B_OLD}")),
        p.join(format!("deps/libkaro_gone-{GONE}.rmeta")),
        p.join(format!("deps/libkaro_a-{A_OLD}.rmeta")),
        p.join(format!("deps/karo_a-{A_OLD}.d")),
        p.join(format!("deps/karo_b-{B_OLD}")),
        p.join(format!("build/karo_b-{B_OLD}")),
        p.join(format!("incremental/karo_gone-{}", digits(101))),
        p.join(format!("incremental/karo_a-{}", digits(102))),
        p.join(format!("incremental/karo_b-{}", digits(103))),
    ]
}

// What every tree keeps: the live rebuilds, the outside crate, and an incremental directory tied to no unit.
fn live_of(p: &Path) -> Vec<PathBuf> {
    vec![
        p.join(format!(".fingerprint/karo_a-{A_NEW}")),
        p.join(format!(".fingerprint/karo_b-{B_NEW}")),
        p.join(format!(".fingerprint/serde-{SERDE}")),
        p.join(format!("deps/libkaro_a-{A_NEW}.rmeta")),
        p.join(format!("deps/karo_b-{B_NEW}")),
        p.join(format!("deps/libserde-{SERDE}.rmeta")),
        p.join(format!("incremental/karo_a-{}", digits(112))),
        p.join(format!("incremental/karo_b-{}", digits(113))),
        p.join(format!("incremental/karo_a-{}", digits(999))),
    ]
}

fn standing(paths: &[PathBuf]) -> Vec<bool> {
    paths.iter().map(|p| p.exists()).collect()
}

// A pool tree `name` with `lock` and the profile `debug/` of [`builds`]: the profile.
fn tree(c: &Config, name: &str, lock: &str) -> PathBuf {
    let at = c.mirror.join(".worktrees").join(name);
    put(&at.join("rust/Cargo.lock"), lock);
    put(
        &c.mirror.join(format!(".git/worktrees/{name}/gitdir")),
        format!("{}/.git\n", at.display()),
    );
    let p = c.cargo.join(name).join("debug");
    builds(&p);
    p
}

fn world() -> (TempDir, Config) {
    karo_os::log::quiet();
    let base = TempDir::new("guard-sweep-dead");
    let mut c = Config::from_env(&|_| None, 4242);
    for (at, d) in [
        (&mut c.cargo, "cargo"),
        (&mut c.clones, "clones"),
        (&mut c.mirror, "karo"),
        (&mut c.state, "state"),
        (&mut c.proc, "proc"),
        (&mut c.root, "root"),
        (&mut c.projects, "projects"),
        (&mut c.sessions, "sessions"),
        (&mut c.tmp, "tmp"),
    ] {
        *at = base.join(d);
        std::fs::create_dir_all(&*at).unwrap();
    }
    put(&c.proc.join("1/comm"), "bash\n");
    c.space = Some((1000, 900));
    c.lock_wait = 60.0;
    c.cargo_wait = 60.0;
    (base, c)
}

fn run(c: &mut Config, mode: &str) -> karo_hooks::protocol::Reply {
    with(&[mode.to_owned()], c, SystemTime::now())
}

// Asserts DISK_SWEPT_BY_AGE.dead_builds.
#[test]
fn a_removed_crate_its_dependent_and_the_dependent_s_dependent_go_beside_a_build_elsewhere() {
    let (_base, mut c) = world();
    let p = tree(&c, "b1", NEW);
    put(&c.proc.join("9/comm"), "cargo\n");
    let _ = run(&mut c, "cache");
    assert_eq!(standing(&dead_of(&p)), vec![false; 11]);
    assert_eq!(standing(&live_of(&p)), vec![true; 9]);
}

// Asserts DISK_SWEPT_BY_AGE.dead_builds.
#[test]
fn a_tree_on_older_code_keeps_all_three() {
    let (_base, mut c) = world();
    let p = tree(&c, "b2", OLD);
    let _ = run(&mut c, "cache");
    assert_eq!(standing(&dead_of(&p)), vec![true; 11]);
    assert_eq!(standing(&live_of(&p)), vec![true; 9]);
}

// Asserts DISK_SWEPT_BY_AGE.live_kept.
// Asserts DISK_SWEPT_BY_AGE.dead_builds.
#[test]
fn a_build_in_the_profile_or_a_cargo_lock_moved_stops_it_and_the_tree_stays_due() {
    let (_base, mut c) = world();
    let p = tree(&c, "b1", NEW);
    let now = SystemTime::now();
    assert!(due(&c, now));
    assert!(!due(&c, now + RETRY / 2), "started within the ten minutes");
    // cargo holds the profile's lock
    let cargo = karo_os::tool::flock_within(&p.join(".cargo-lock"), 60.0);
    let cargo = cargo.unwrap().unwrap();
    c.cargo_wait = 0.02;
    let held = run(&mut c, "dead");
    assert!(held.stdout.contains("0 entries"), "{}", held.stdout);
    assert_eq!(standing(&dead_of(&p)), vec![true; 11]);
    let next = due(&c, now + RETRY * 2);
    assert!(next && moved(&c), "left for the next start");
    drop(cargo);
    c.cargo_wait = 60.0;
    // the tree takes other code between the plan and the removal
    let at = c.mirror.join(".worktrees/b1/rust/Cargo.lock");
    let lock = Lock::read(at.clone()).unwrap();
    let units = plan(&p, &lock);
    assert_eq!(units.len(), 3);
    put(&at, OLD);
    assert_eq!(remove(&p, &lock, units, 60.0), (0, false));
    assert_eq!(standing(&dead_of(&p)), vec![true; 11]);
    put(&at, NEW);
    let listed = run(&mut c, "dead-dry");
    assert!(listed.stdout.contains("would remove") && listed.stdout.contains("b1/debug ("));
    assert_eq!(standing(&dead_of(&p)), vec![true; 11]);
    let ran = run(&mut c, "dead");
    assert!(ran.stdout.contains("removed ") && ran.stdout.contains(WHY));
    assert_eq!(standing(&dead_of(&p)), vec![false; 11]);
    assert!(!moved(&c), "swept whole: not again");
    let again = run(&mut c, "dead");
    assert!(again.stdout.contains("0 entries"), "{}", again.stdout);
    put(&at, NEW);
    // another sweep holds the lock
    let other = karo_os::tool::flock_within(&c.state.join("lock"), 60.0);
    let _other = other.unwrap().unwrap();
    c.lock_wait = 0.0;
    assert_eq!(run(&mut c, "dead").code, 1);
}

// The manifests of the tree `name`: `karo_a` asks for `deps`, `karo_b` for `karo_a`.
fn manifests(c: &Config, name: &str, deps: &str) -> PathBuf {
    let rust = c.mirror.join(".worktrees").join(name).join("rust");
    put(
        &rust.join("Cargo.toml"),
        "[workspace]\nmembers = [\"a\", \"b\"]\n",
    );
    let a = rust.join("a/Cargo.toml");
    put(
        &a,
        format!("[package]\nname = \"karo_a\"\n[dependencies]\n{deps}"),
    );
    put(
        &rust.join("b/Cargo.toml"),
        "[package]\nname = \"karo_b\"\n[dependencies]\nkaro_a = { path = \"../a\" }\n",
    );
    a
}

// Would catch a crate's builds from before it gained a dependency kept for good, and one that may still be used taken: a build
// script's, one whose fingerprint is not written yet, one short of an optional or an unvouched outside crate.
// Asserts DISK_SWEPT_BY_AGE.dead_builds.
#[test]
fn a_build_without_a_dependency_its_crate_gained_goes_with_those_built_on_it() {
    let (_base, mut c) = world();
    let p = tree(&c, "b1", OLD);
    let asked = "karo_gone = { path = \"../gone\" }\nserde = \"1\"\nmaybe = { version = \"1\", optional = true }\nmd-5 = \"1\"\n";
    manifests(&c, "b1", asked);
    let (script, writing) = ("00000000000000d1", "00000000000000d2");
    let script = p.join(format!(".fingerprint/karo_a-{script}"));
    put(&script.join("build-script-build.json"), "{\"deps\": []}");
    let writing = p.join(format!(".fingerprint/karo_a-{writing}"));
    put(&writing.join("invoked.timestamp"), "");
    let _ = run(&mut c, "dead");
    // `karo_a` built without `karo_gone`, and `karo_b` on it: the later builds of the fixture here
    let mut want = vec![true; 9];
    for at in [0, 1, 3, 4, 6, 7] {
        want[at] = false;
    }
    assert_eq!(standing(&live_of(&p)), want);
    assert_eq!(standing(&dead_of(&p)), vec![true; 11]);
    assert!(script.exists() && writing.exists());
}

// Asserts DISK_SWEPT_BY_AGE.dead_builds.
#[test]
fn a_manifest_written_makes_the_tree_due_and_stops_a_sweep_under_way() {
    let (_base, mut c) = world();
    let p = tree(&c, "b1", OLD);
    let manifest = manifests(&c, "b1", "serde = \"1\"\n");
    let now = SystemTime::now();
    let _ = run(&mut c, "dead");
    assert!(!moved(&c), "swept whole");
    // a tree that has not moved since is passed over by a prompt's sweep, and read by one that wants space
    let old = p.join(format!(".fingerprint/karo_gone-{GONE}"));
    let read = plan(&p, &super::lock_of(&c, "b1").unwrap());
    assert!(read.is_empty(), "nothing dead yet");
    unit(&p, "karo_left", "00000000000000e1", 40, &[]);
    let left = p.join(".fingerprint/karo_left-00000000000000e1");
    let _ = run(&mut c, "dead");
    assert!(left.exists() && old.exists());
    let _ = run(&mut c, "cache");
    assert!(!left.exists() && old.exists());
    let write = |secs: u64| {
        let file = std::fs::File::options().write(true).open(&manifest);
        let at = now + std::time::Duration::from_secs(secs);
        file.unwrap().set_modified(at).unwrap();
    };
    manifests(&c, "b1", "karo_gone = \"1\"\nserde = \"1\"\n");
    write(5);
    assert!(moved(&c));
    let lock = super::lock_of(&c, "b1").unwrap();
    let units = plan(&p, &lock);
    assert_eq!(units.len(), 2);
    write(9);
    assert_eq!(remove(&p, &lock, units, 60.0), (0, false));
    assert_eq!(standing(&live_of(&p)), vec![true; 9]);
}

// Asserts DISK_SWEPT_BY_AGE.dead_builds.
#[test]
fn a_path_that_cannot_be_removed_leaves_the_tree_due() {
    use std::os::unix::fs::PermissionsExt;
    let (_base, mut c) = world();
    let p = tree(&c, "b1", NEW);
    let stuck = p.join(format!(".fingerprint/karo_gone-{GONE}"));
    let mode = |m: u32| std::fs::set_permissions(&stuck, PermissionsExt::from_mode(m)).unwrap();
    mode(0o555);
    let _ = run(&mut c, "dead");
    mode(0o755);
    assert!(stuck.exists() && moved(&c));
}

// Asserts DISK_SWEPT_BY_AGE.dead_builds.
#[test]
fn a_build_directory_no_one_tree_answers_for_is_not_judged() {
    let (_base, mut c) = world();
    let conflict = format!("<<<<<<< ours\n{NEW}");
    let trees = [
        tree(&c, "b1", &conflict),
        tree(&c, "b2", "[[package]]\nname = \"serde\"\n"),
        tree(&c, "b3", "[[package]]\nversion = \"1\"\n"),
        tree(&c, "land-head", NEW),
        tree(&c, "b4", NEW),
        c.cargo.join("gone/debug"),
    ];
    // two trees of one name, a cache of none, a loose file
    std::fs::create_dir_all(c.clones.join("b4")).unwrap();
    builds(&trees[5]);
    put(&c.cargo.join("stray"), "x");
    let _ = run(&mut c, "dead");
    for p in &trees {
        assert_eq!(standing(&dead_of(p)), vec![true; 11], "{}", p.display());
    }
}

// Asserts DISK_SWEPT_BY_AGE.dead_builds.
#[test]
fn an_incremental_directory_a_live_unit_owns_too_or_may_own_is_kept() {
    use std::os::unix::fs::PermissionsExt;
    let (_base, mut c) = world();
    let p = tree(&c, "b1", NEW);
    // the live library names the dead one's directory too
    let live = p.join(format!("deps/libkaro_a-{A_NEW}.rmeta"));
    let mut bytes = std::fs::read(&live).unwrap();
    bytes.extend(102u64.to_le_bytes());
    put(&live, bytes);
    // the live binary cannot be read
    let binary = p.join(format!("deps/karo_b-{B_NEW}"));
    std::fs::set_permissions(&binary, PermissionsExt::from_mode(0o000)).unwrap();
    // names of other forms are passed over
    put(&p.join(".fingerprint/plain/x.json"), "{}");
    put(&p.join("deps/plain"), "x");
    std::fs::create_dir_all(p.join("incremental/karo_a-short")).unwrap();
    std::fs::create_dir_all(p.join("incremental/plain")).unwrap();
    let _ = run(&mut c, "dead");
    let mut want = vec![false; 11];
    want[9] = true;
    want[10] = true;
    assert_eq!(standing(&dead_of(&p)), want);
    assert_eq!(standing(&live_of(&p)), vec![true; 9]);
}

#[test]
fn names_and_bytes_read_as_cargo_writes_them() {
    assert_eq!(stable_id(&digits(u64::MAX)), Some(u64::MAX));
    assert_eq!(stable_id("zzzzzzzzzzzzz"), None);
    assert_eq!(stable_id("01"), None);
    assert_eq!(
        split("libx-y-00000000000000a1.rmeta"),
        Some(("libx-y", "00000000000000a1", ".rmeta"))
    );
    assert_eq!(split("x-00000000000000a1b"), None);
    assert_eq!(split("plain"), None);
    // two needles of one head, one too short to be looked for
    let needles: [&[u8]; 3] = [b"12345678ab", b"12345678cd", b"1234"];
    assert_eq!(held(b"..12345678cd", &needles), [false, true, false]);
}

// Asserts DISK_SWEPT_BY_AGE.dead_builds.
#[test]
fn a_prompt_starts_it_and_the_floor_and_the_eviction_take_it_first() {
    let (base, mut c) = world();
    let p = tree(&c, "b1", NEW);
    let marker = base.join("spawned");
    let exe = base.join("sweeper");
    karo_os::testkit::write_executable(
        &exe,
        &format!("#!/bin/sh\necho \"$@\" >> {}\n", marker.display()),
    );
    c.exe = exe;
    let e = karo_hooks::protocol::Event {
        name: "UserPromptSubmit".to_owned(),
        input: serde_json::json!({"session_id": "sid"}),
    };
    assert!(crate::guards::scratch_sweep_hooks::judge(&e, &c, SystemTime::now()).is_empty());
    assert!((0..2500).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(2));
        std::fs::read_to_string(&marker)
            .is_ok_and(|t| t.contains("--scratch-sweep dead --keep sid"))
    }));
    // Asserts GATE_ASKS_FREE_DISK.dead_builds_first.
    // above the floor nothing goes; below it the dead builds do, and the refusal stands on what is free then
    c.floor = 0;
    assert_eq!(run(&mut c, "floor").code, 0);
    assert_eq!(standing(&dead_of(&p)), vec![true; 11]);
    c.floor = u64::MAX;
    assert_eq!(run(&mut c, "floor").code, 1);
    assert_eq!(standing(&dead_of(&p)), vec![false; 11]);
    builds(&p);
    let evicted = run(&mut c, "evict");
    assert!(evicted.stdout.contains(WHY), "{}", evicted.stdout);
    assert_eq!(standing(&dead_of(&p)), vec![false; 11]);
    builds(&p);
    let swept = run(&mut c, "now");
    assert!(swept.stdout.contains(WHY), "{}", swept.stdout);
    assert_eq!(standing(&live_of(&p)), vec![true; 9]);
}
