//! THE TESTS' TMPDIR ON A TMPFS (feature 462 T565): every test run the checks start - a crate's `cargo test` (`tested`), its built
//! binaries side by side (`side.rs`), the coverage pass's runs (`cover.rs`) and the timer's (`times.rs`) - runs inside a user and mount
//! namespace of its own (`unshare -Urm`) with a tmpfs mounted at its `TMPDIR`, and inside that a nested user namespace mapping the
//! caller's own uid and gid back (`unshare --map-user --map-group -U`), so the tests run as themselves, not as the namespace's root: a
//! read-only file still refuses a write, while exec and git work (`docs/records/measurements/2026-11-28/t563-fsync-tmpfs/t563-ns-probe.sh`).
//! WHY (462 T563, measured 2026-11-28 at load 30-84, four copies at once, two windows an arm): the shared, guard, lane and task suites'
//! summed wall time went 56.8 s to 33.8 s (-40%; git's `core.fsync=none` alone, `run.rs`'s `UNSYNCED_GIT`, 52.2 s), the tmpfs peaking
//! about 4.9 MB a suite; their fixture git and the browser test's Chromium profile, both under the tests' TMPDIR, no longer reach the
//! disk's journal (`docs/records/measurements/2026-11-28/t563-fsync-tmpfs/results.md`).
//!
//! THE LEAK PIN SEES INSIDE IT: the tmpfs lives only in the run's namespace, so from outside its mount point reads empty; each wrapped
//! run, still inside, appends its tmpfs's entries (two levels, as `find -printf '%P'` names them) to a listing beside the mount point
//! (`listing`), and `leak_checked` reads that. The tmpfs is mounted OVER the run's own directory, so the tests' TMPDIR is as long as
//! it was on the disk: a longer one (a `tmpfs` subdirectory, six characters more) took the guard's make-only test past the walk's
//! 120-character segment cut and failed it (`a_write_into_a_project_repositorys_worktree_in_scratch_is_a_guard_write`, found here). A process the tests left is found from outside as before (`left.rs`): it holds the same
//! `TMPDIR` in its environment and runs as the caller's uid, so `/proc/<pid>/environ` reads and a SIGKILL lands.
//!
//! WHERE IT CANNOT RUN (a host with unprivileged user namespaces off, no `unshare`): one probe a process finds out, says so once on
//! stderr, and every run keeps today's on-disk TMPDIR. `L7R_TESTS_TMPFS=0` turns it off (on by default).

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use l7r_shared::tempdir::TempDir;

/// The knob: `0` keeps every test run's TMPDIR on the disk.
pub(super) const KNOB: &str = "L7R_TESTS_TMPFS";

/// The suffix of the listing beside a mount point, which each wrapped run appends its tmpfs's entries to (`left`); a TMPDIR with
/// one beside it is one a run mounts (`tests_tmp`, `wrapped`).
const LEFT: &str = ".tmpfs-left";

/// The listing beside the mount point `at`.
pub(super) fn listing(at: &Path) -> PathBuf {
    PathBuf::from(format!("{}{LEFT}", at.display()))
}

/// The environment entry `tests_tmp` sets on a run whose TMPDIR is a mount point, and `run_seen` takes off before the program starts,
/// starting it through `wrapped` instead.
pub(super) const WRAP: &str = "L7R_TESTS_TMPFS_WRAP";

/// The program that makes the namespaces.
const UNSHARE: &str = "unshare";

/// The tmpfs's cap: a GUESS knob. Its pages cost memory only as they are written; T563's largest suite peaked at 4.9 MB, and a test that
/// writes past the cap fails with ENOSPC, so it is set far above that.
const SIZE: &str = "size=2g,mode=1777";

/// The wrap, run by `sh -c` inside `unshare -Urm`: the tmpfs mounted (where the mount fails, said, and the run goes on in the on-disk
/// directory under it), the program run as the caller in the nested namespace, the tmpfs's entries appended to the listing, the
/// program's exit kept. Its words: the mount point, the listing, the uid, the gid, then the program and its arguments.
const SCRIPT: &str = r#"at=$1 left=$2 u=$3 g=$4; shift 4
mount -t tmpfs -o SIZE tmpfs "$at" || echo "rust-checks: the tests' tmpfs did not mount at $at - this run's TMPDIR is on the disk" >&2
unshare --map-user="$u" --map-group="$g" -U -- "$@"
rc=$?
cd "$at" && find . -mindepth 1 -maxdepth 2 -printf '%P\n' >> "$left"
exit $rc"#;

/// The probe, as `SCRIPT` runs its first two steps: a tmpfs mounted at `$1`, then the nested namespace as uid `$2`, gid `$3`.
const PROBE: &str =
    r#"mount -t tmpfs -o size=1m tmpfs "$1" && unshare --map-user="$2" --map-group="$3" -U true"#;

extern "C" {
    fn getuid() -> u32;
    fn getgid() -> u32;
}

/// The caller's uid and gid, as words.
fn ids() -> (String, String) {
    // SAFETY: getuid(2) and getgid(2) always succeed and touch no memory
    unsafe { (getuid().to_string(), getgid().to_string()) }
}

/// Whether the test runs go on a tmpfs: wanted (the knob), and possible (one probe, its failure said once).
pub(super) struct Tmpfs {
    wanted: bool,
    /// The program the probe runs (`unshare`; a test's stand-in).
    program: String,
    /// The probe's answer once asked: `None` where it passed, else why not.
    pub(super) probed: OnceLock<Option<String>>,
}

impl Tmpfs {
    /// From the environment: on unless the knob is `0`.
    pub(super) fn of(var: &dyn Fn(&str) -> Option<String>) -> Self {
        Self {
            wanted: var(KNOB).as_deref() != Some("0"),
            program: UNSHARE.to_owned(),
            probed: OnceLock::new(),
        }
    }

    /// Off: every run on the disk, as before (the checks' own tests over a fake cargo).
    #[cfg(test)]
    pub(super) fn off() -> Self {
        Self::of(&|_| Some("0".to_owned()))
    }

    /// On, probed by `program` (a test's stand-in for `unshare`).
    #[cfg(test)]
    pub(super) fn probed_by(program: &str) -> Self {
        Self {
            wanted: true,
            program: program.to_owned(),
            probed: OnceLock::new(),
        }
    }

    /// Whether the runs wrap: wanted, and the probe passed; where it failed, said once, on stderr.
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

    /// The tests' TMPDIR for a run whose own directory is `base`: `base` itself, marked a mount point by its listing beside it where
    /// the runs wrap (`left` reads and removes it).
    pub(super) fn dir(&self, base: &Path) -> PathBuf {
        if self.on() {
            let _ = std::fs::write(listing(base), "");
        }
        base.to_path_buf()
    }
}

/// `None` where `program -Urm` can mount a tmpfs and nest a namespace as the caller, else why not.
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

/// `program` and `args` as a run on a tmpfs at `at` starts them: through `unshare -Urm` and `SCRIPT`.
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

/// What the tests left in their TMPDIR `tests`: each entry's path below it, two levels deep at most - from the wrapped runs' listing
/// where `tests` is a mount point, the listing then removed, else read from the directory - sorted, each once.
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
