// Puts the tests' `TMPDIR` on a tmpfs, so that what the tests write there, their fixture git repositories and the browser test's
// Chromium profile among it, never waits for the disk's journal. Over four crates' suites it cut the summed wall time by 40% on a loaded
// machine.
//
// Every test run the checks start goes through it: a crate's `cargo test` (`tested`), its built binaries side by side (`side.rs`), the
// coverage pass's runs (`cover.rs`) and the timer's (`times.rs`). Each runs in a user and mount namespace of its own (`unshare -Urm`)
// with a tmpfs mounted at its `TMPDIR`. Inside that, a nested user namespace maps the caller's own uid and gid back (`unshare --map-user
// --map-group -U`), so that the tests run as themselves and not as the namespace's root: a read-only file still refuses a write, while
// exec and git work.
//
// The tmpfs exists only in the run's namespace, so from outside its mount point reads empty. Each wrapped run, while still inside,
// therefore appends the tmpfs's entries (two levels, as `find -printf '%P'` names them) to a listing beside the mount point (`listing`),
// and `leak_checked` reads that. A process the tests left is found from outside all the same (`left.rs`): it holds the same `TMPDIR` in
// its environment and runs as the caller's uid, so its `/proc/<pid>/environ` can be read and a SIGKILL reaches it.
//
// The tmpfs is mounted over the run's own directory, which keeps the tests' `TMPDIR` as short as it is on the disk. A subdirectory would
// lengthen every path under it, and the guards' walk cuts a command's segment at 120 characters, so a longer `TMPDIR` can change what a
// guard's test sees.
//
// Where it cannot run (a host with unprivileged user namespaces off, or no `unshare`), one probe a process finds out and says so once on
// stderr, and every run keeps its `TMPDIR` on the disk. `KARO_TESTS_TMPFS=0` turns it off; it is on by default.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::Duration;

use karo_os::tempdir::TempDir;

// The knob: `0` keeps every test run's TMPDIR on the disk.
pub(super) const KNOB: &str = "KARO_TESTS_TMPFS";

// The suffix of the listing beside a mount point, to which each wrapped run appends its tmpfs's entries (`left`). A `TMPDIR` with such a
// file beside it is one that a run mounts (`tests_tmp`, `wrapped`).
const LEFT: &str = ".tmpfs-left";

// The listing beside the mount point `at`.
pub(super) fn listing(at: &Path) -> PathBuf {
    PathBuf::from(format!("{}{LEFT}", at.display()))
}

// The environment entry `tests_tmp` sets on a run whose TMPDIR is a mount point, and `run_seen` takes off before the program starts,
// starting it through `wrapped` instead.
pub(super) const WRAP: &str = "KARO_TESTS_TMPFS_WRAP";

// The program that makes the namespaces.
const UNSHARE: &str = "unshare";

// The tmpfs's cap: a GUESS knob. Its pages cost memory only as they are written, and a test that writes past the cap fails with ENOSPC,
// so the cap is set far above the 4.9 MB that the largest suite measured used.
const SIZE: &str = "size=2g,mode=1777";

// The wrap, run by `sh -c` inside `unshare -Urm`: the tmpfs mounted (where the mount fails, said, and the run goes on in the on-disk
// directory under it), the program run as the caller in the nested namespace, the tmpfs's entries appended to the listing, the
// program's exit kept. Its words: the mount point, the listing, the uid, the gid, then the program and its arguments.
const SCRIPT: &str = r#"at=$1 left=$2 u=$3 g=$4; shift 4
mount -t tmpfs -o SIZE tmpfs "$at" || echo "rust-checks: the tests' tmpfs did not mount at $at - this run's TMPDIR is on the disk" >&2
unshare --map-user="$u" --map-group="$g" -U -- "$@"
rc=$?
cd "$at" && find . -mindepth 1 -maxdepth 2 -printf '%P\n' >> "$left"
exit $rc"#;

// The probe, as `SCRIPT` runs its first two steps: a tmpfs mounted at `$1`, then the nested namespace as uid `$2`, gid `$3`.
const PROBE: &str =
    r#"mount -t tmpfs -o size=1m tmpfs "$1" && unshare --map-user="$2" --map-group="$3" -U true"#;

extern "C" {
    fn getuid() -> u32;
    fn getgid() -> u32;
}

// The caller's uid and gid, as words.
fn ids() -> (String, String) {
    // SAFETY: getuid(2) and getgid(2) always succeed and touch no memory
    unsafe { (getuid().to_string(), getgid().to_string()) }
}

// Whether the test runs go on a tmpfs: wanted (the knob), and possible (one probe, its failure said once).
pub(super) struct Tmpfs {
    wanted: bool,
    // The program the probe runs (`unshare`; a test's stand-in).
    program: String,
    // The probe's answer once asked: `None` where it passed, else why not.
    pub(super) probed: OnceLock<Option<String>>,
    // How long a process the tests left gets to end on its own before it is named (`left.rs`).
    pub(super) grace: Duration,
}

impl Tmpfs {
    // From the environment: on unless the knob is `0`.
    pub(super) fn of(var: &dyn Fn(&str) -> Option<String>) -> Self {
        Self {
            wanted: var(KNOB).as_deref() != Some("0"),
            program: UNSHARE.to_owned(),
            probed: OnceLock::new(),
            grace: super::left::GRACE,
        }
    }

    // Off: every run on the disk, for the checks' own tests over a fake cargo, a process they left given no time to end.
    #[cfg(test)]
    pub(super) fn off() -> Self {
        Self {
            grace: Duration::ZERO,
            ..Self::of(&|_| Some("0".to_owned()))
        }
    }

    // On, probed by `program` (a test's stand-in for `unshare`).
    #[cfg(test)]
    pub(super) fn probed_by(program: &str) -> Self {
        Self {
            wanted: true,
            program: program.to_owned(),
            probed: OnceLock::new(),
            grace: super::left::GRACE,
        }
    }

    // Whether the runs wrap: wanted, and the probe passed; where it failed, said once, on stderr.
    pub(super) fn on(&self) -> bool {
        self.wanted
            && self
                .probed
                .get_or_init(|| {
                    let why = probe(&self.program);
                    if let Some(why) = &why {
                        eprintln!(
                            "rust-checks: the tests' TMPDIR stays on the disk this run: {why}\n  fix: it goes on a tmpfs where \
                             unprivileged user namespaces are on (`unshare -Urm`, then a nested `unshare -U`); {KNOB}=0 turns it off \
                             and this line with it"
                        );
                    }
                    why
                })
                .is_none()
    }

    // The tests' TMPDIR for a run whose own directory is `base`: `base` itself, marked a mount point by its listing beside it where
    // the runs wrap (`left` reads and removes it).
    pub(super) fn dir(&self, base: &Path) -> PathBuf {
        if self.on() {
            let _ = std::fs::write(listing(base), "");
        }
        base.to_path_buf()
    }
}

// `None` where `program -Urm` can mount a tmpfs and nest a namespace as the caller, else why not.
fn probe(program: &str) -> Option<String> {
    let dir = TempDir::new("tmpfs-probe");
    let (u, g) = ids();
    let ran = Command::new(program)
        .args(["-Urm", "sh", "-c", PROBE, "sh"])
        .arg(dir.path())
        .args([&u, &g])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output();
    match ran {
        Ok(out) if out.status.success() => None,
        Ok(out) => Some(format!(
            "`{program} -Urm` and a nested `unshare -U` failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )),
        Err(e) => Some(format!("cannot start {program}: {e}")),
    }
}

// `program` and `args` as a run on a tmpfs at `at` starts them: through `unshare -Urm` and `SCRIPT`.
pub(super) fn wrapped(at: &Path, program: &str, args: &[String]) -> (String, Vec<String>) {
    let (u, g) = ids();
    let left = listing(at);
    let mut all: Vec<String> = ["-Urm", "sh", "-c", &SCRIPT.replace("SIZE", SIZE), "sh"]
        .map(str::to_owned)
        .to_vec();
    all.extend([at.display().to_string(), left.display().to_string(), u, g]);
    all.push(program.to_owned());
    all.extend(args.iter().cloned());
    (UNSHARE.to_owned(), all)
}

// What the tests left in their TMPDIR `tests`: each entry's path below it, two levels deep at most - from the wrapped runs' listing
// where `tests` is a mount point, the listing then removed, else read from the directory - sorted, each once.
pub(super) fn left(tests: &Path) -> Vec<String> {
    let listed = listing(tests);
    let mut found: Vec<String> = if let Ok(text) = std::fs::read_to_string(&listed) {
        let _ = std::fs::remove_file(&listed);
        text.lines().map(str::to_owned).collect()
    } else {
        let names = |dir: &Path| -> Vec<String> {
            std::fs::read_dir(dir)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        };
        let mut all = names(tests);
        for top in all.clone() {
            all.extend(
                names(&tests.join(&top))
                    .into_iter()
                    .map(|n| format!("{top}/{n}")),
            );
        }
        all
    };
    found.sort();
    found.dedup();
    found
}
