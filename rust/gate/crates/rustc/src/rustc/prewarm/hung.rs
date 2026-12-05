//! A HUNG BUILD IS READ BEFORE ITS KILL (470 T20). On 2026-12-01 a pre-warm's cargo of `rust/guard` sat 5h36m in one build
//! (`diagram-backlog-t270`) until the session killed it, and why - a wait on a lock, a rustc that never returned - was never read. T18
//! bounds such a build at `L7R_PREWARM_HUNG` and kills its process group; the kill ends what would say why, so the build is read
//! first, into a record its line names: cargo and every process under it as `alive.rs` reads a slow test run (each one's state, wait
//! channel, command line, and its threads' wait channels - a lock wait reads `flock_lock_inode_wait` or `locks_lock_inode_wait`, a
//! child's wait `do_wait`), then CARGO'S LOCKS - the build directory's `.cargo-lock` under each profile of the target directory and
//! the package cache's lock files in cargo's home - each with who holds it and who waits on it, from `/proc/locks` matched by the
//! file's inode. The record goes to `alive/` beside the event logs with the slow test runs' records, under their cap and their
//! pruning. Label: the algorithmically easier route - the existing reader reused, the inode matched alone (a device number in
//! `/proc/locks` is the kernel's, which `stat` reports differently for some file systems; two locked files with one inode on two
//! devices at once is a coincidence the record only over-lists).

use std::fmt::Write as _;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use super::{shown, Job, World};
use crate::rustc::alive;

/// The package cache's lock files in cargo's home: the one older cargo takes, and the two newer cargo takes beside it.
const CACHE: [&str; 3] = [
    ".package-cache",
    ".package-cache-mutate",
    ".package-cache-read",
];

/// A command line's most characters in the locks section, as `alive.rs`'s kill line cuts it.
const ARGS: usize = 80;

/// `job`'s build of `manifest`'s crate, cargo at `pid`, read from `proc` into a record: its path, none where it was not written.
pub(super) fn read(
    world: &World,
    proc: &Path,
    manifest: &Path,
    job: Job,
    pid: u32,
) -> Option<PathBuf> {
    let name = shown(world, manifest);
    let (words, _) = job.words(world, manifest);
    let head = format!(
        "prewarm: {name} - {} hung, read before its kill",
        job.what(&words)
    );
    let mut text = alive::record(proc, pid, &head);
    text.push_str(&locks(proc, &files(world, &world.target)));
    let file = format!("prewarm-{}", name.replace('/', "-"));
    alive::keep(&alive::dir(world), &file, pid, text)
}

/// Cargo's lock files that exist: each profile's `.cargo-lock` one level under `target`, then the package cache's in cargo's home
/// (`CARGO_HOME`, else `~/.cargo`).
pub(super) fn files(world: &World, target: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(target)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path().join(".cargo-lock"))
        .filter(|p| p.is_file())
        .collect();
    found.sort();
    let home = world
        .root
        .opt("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| world.root.opt("HOME").map(|h| Path::new(&h).join(".cargo")));
    if let Some(home) = home {
        found.extend(CACHE.iter().map(|f| home.join(f)).filter(|p| p.is_file()));
    }
    found
}

/// The locks section: each of `files` with its inode, and each lock `proc`'s `locks` table holds on that inode - `held` by its
/// holder, `waits` by a process blocked on it (the table's `->` lines) - with the process's command line; a file no lock is on says so.
pub(in crate::rustc) fn locks(proc: &Path, files: &[PathBuf]) -> String {
    let table = std::fs::read_to_string(proc.join("locks")).unwrap_or_default();
    let mut out = "=== cargo's locks\n".to_owned();
    let mut any = false;
    for file in files {
        let Ok(meta) = std::fs::metadata(file) else {
            continue;
        };
        any = true;
        let ino = meta.ino().to_string();
        let _ = writeln!(out, "{}: inode {ino}", file.display());
        let mut on = 0;
        for line in table.lines() {
            let mut words: Vec<&str> = line.split_whitespace().skip(1).collect();
            let waits = words.first() == Some(&"->");
            if waits {
                words.remove(0);
            }
            let [kind, _, mode, pid, id, ..] = words[..] else {
                continue;
            };
            if id.rsplit(':').next() != Some(ino.as_str()) {
                continue;
            }
            on += 1;
            let args: String = std::fs::read_to_string(proc.join(pid).join("cmdline"))
                .unwrap_or_default()
                .split('\0')
                .filter(|w| !w.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(ARGS)
                .collect();
            let how = if waits { "waits" } else { "held" };
            let _ = writeln!(out, "    {how}: {kind} {mode} by pid {pid} {args}");
        }
        if on == 0 {
            out.push_str("    no lock on it\n");
        }
    }
    if !any {
        out.push_str("    no lock file found\n");
    }
    out
}
