// The tests' `TMPDIR` on a tmpfs in namespaces of their own (`tmpfs.rs`): the knob, the fallback said once, and a run through the real
// `unshare` - its `TMPDIR` a tmpfs, the tests their own uid, a read-only file refusing a write, and the leak pin seeing inside the
// mount.

use super::super::run::{leak_checked, run_in, tests_tmp};
use super::super::tmpfs::{self, Tmpfs};
use super::*;

// The tmpfs on, through the real `unshare`: this container has unprivileged user namespaces.
fn real() -> Tmpfs {
    let t = Tmpfs::probed_by("unshare");
    assert!(t.on(), "{:?}", t.probed.get());
    t
}

#[test]
fn the_knob_turns_it_off_and_a_failed_probe_keeps_the_disk_s_tmpdir_saying_why_once() {
    let base = scratch("tmpfs-knob");
    let off = Tmpfs::of(&|k| (k == tmpfs::KNOB).then(|| "0".to_owned()));
    assert!(!off.on());
    assert_eq!(off.dir(&base), base.to_path_buf());
    // off asks no probe at all
    assert!(off.probed.get().is_none());
    assert!(!Tmpfs::off().on());
    // unset, it is wanted: the probe is asked
    let unset = Tmpfs::of(&|_| None);
    let _ = unset.on();
    assert!(unset.probed.get().is_some());
    let missing = Tmpfs::probed_by("/no/such/unshare");
    assert!(!missing.on());
    let why = missing.probed.get().cloned().flatten().unwrap_or_default();
    assert!(why.starts_with("cannot start /no/such/unshare"), "{why}");
    assert_eq!(missing.dir(&base), base.to_path_buf());
    let refused = Tmpfs::probed_by("false");
    assert!(!refused.on());
    let why = refused.probed.get().cloned().flatten().unwrap_or_default();
    let failed = "`false -Urm` and a nested `unshare -U` failed";
    assert!(why.contains(failed), "{why}");
}

// A stand-in test: notes its uid, its TMPDIR's filesystem and whether a read-only file there took a write, then leaves two entries,
// one in the `TempDir`s' subdirectory, and an empty subdirectory that is no leak.
const LEAVES: &str = r#"#!/bin/sh
out=$1
id -u > "$out/uid"
stat -f -c %T "$TMPDIR" > "$out/fs"
touch "$TMPDIR/ro" && chmod 444 "$TMPDIR/ro"
(echo x > "$TMPDIR/ro") 2>/dev/null && echo wrote > "$out/ro" || echo refused > "$out/ro"
rm -f "$TMPDIR/ro"
mkdir -p "$TMPDIR/karo-tmp/karo-left" "$TMPDIR/karo-test-scratch/x"
touch "$TMPDIR/karo-leak"
exit 3
"#;

#[test]
fn a_run_on_the_tmpfs_is_its_own_uid_a_read_only_file_holds_and_the_leak_pin_sees_inside() {
    let t = real();
    let work = scratch("tmpfs-run");
    let exe = work.join("leaves");
    crate::write_executable(&exe, LEAVES);
    let manifest = work.join("rust/x/Cargo.toml");
    let mut at = PathBuf::new();
    let done = leak_checked(&t, &manifest, |tests| {
        at = tests.to_path_buf();
        let mut env = BTreeMap::new();
        tests_tmp(&mut env, tests);
        assert_eq!(env.get(tmpfs::WRAP).map(String::as_str), Some("1"));
        let ran = run_in(
            Some(&work),
            &exe.display().to_string(),
            &[work.display().to_string()],
            &env,
        );
        // from outside the namespace the mount point reads empty: the tmpfs was the run's alone
        assert_eq!(std::fs::read_dir(tests).unwrap().count(), 0);
        ran
    });
    // the run's own directory, as long as on the disk, its listing gone with it
    assert!(at
        .file_name()
        .unwrap()
        .to_string_lossy()
        .starts_with("karo-rust-tests-x-"));
    assert!(!tmpfs::listing(&at).exists());
    let read = |f: &str| std::fs::read_to_string(work.join(f)).unwrap();
    let read = |f: &str| read(f).trim().to_owned();
    assert_eq!(read("fs"), "tmpfs");
    // SAFETY: getuid(2) always succeeds
    let me = unsafe { getuid() };
    assert_eq!(read("uid"), me.to_string());
    assert_eq!(read("ro"), "refused");
    // the program's own exit kept through the wrap and past the leak pin's red
    assert_eq!(done.code, 3);
    let said = &done.stderr;
    let line = "the tests left 2 entries in their TMPDIR, which they must remove: karo-leak, karo-tmp/karo-left";
    assert!(said.contains(line), "{said}");
    assert!(!at.exists());
}

extern "C" {
    fn getuid() -> u32;
}

#[test]
fn a_clean_run_on_the_tmpfs_is_green_and_its_exit_is_the_program_s() {
    let t = real();
    let work = scratch("tmpfs-clean");
    let manifest = work.join("rust/y/Cargo.toml");
    let done = leak_checked(&t, &manifest, |tests| {
        let mut env = BTreeMap::new();
        tests_tmp(&mut env, tests);
        let script = "mkdir \"$TMPDIR/karo-tmp\"; echo \"$TMPDIR\"; exit 0".to_owned();
        run_in(None, "sh", &["-c".to_owned(), script], &env)
    });
    assert_eq!(done.code, 0, "{}", done.stderr);
    let used = done.stdout.trim();
    assert!(used.contains("/karo-rust-tests-y-"), "{used}");
}

// A crate's `cargo test` through the checks, the tmpfs on: the fake cargo itself runs in the namespace, on the tmpfs.
#[test]
fn a_crate_s_test_run_goes_on_the_tmpfs_and_a_leak_there_fails_it() {
    let (root, a, _) = two_crates();
    let world = world_with(
        &root,
        "stat -f -c %T \"$TMPDIR\" > \"$(dirname \"$0\")/fs\"; touch \"$TMPDIR/karo-cargo-leak\"\nexit 0",
    )
    .map(|w| World { tmpfs: real(), ..w });
    let done = check(&world, "test", &a, false);
    let fs = std::fs::read_to_string(world.target.join("fs")).unwrap();
    assert_eq!(fs.trim(), "tmpfs");
    assert_eq!(done.code, 1);
    let (said, line) = (
        &done.stderr,
        "left 1 entry in their TMPDIR, which they must remove: karo-cargo-leak",
    );
    assert!(said.contains(line), "{said}");
}

// A process the tests left on the tmpfs is found from outside the namespace by its TMPDIR, named and ended.
#[test]
fn a_process_left_inside_the_namespace_is_named_and_ended() {
    // the script ends only once its child runs as `sleep`, so the child needs no time given it
    let mut t = real();
    t.grace = std::time::Duration::ZERO;
    let work = scratch("tmpfs-proc");
    let manifest = work.join("rust/z/Cargo.toml");
    let done = leak_checked(&t, &manifest, |tests| {
        let mut env = BTreeMap::new();
        tests_tmp(&mut env, tests);
        let script = "sleep 41.3 </dev/null >/dev/null 2>&1 & \
                      while read -r c < /proc/$!/comm && [ \"$c\" != sleep ]; do :; done; exit 0"
            .to_owned();
        run_in(None, "sh", &["-c".to_owned(), script], &env)
    });
    assert_eq!(done.code, 1);
    let said = &done.stderr;
    let named = said.contains("(sleep 41.3)") && said.contains("the tests left 1 process running");
    assert!(named, "{said}");
}
