//! A BUILD ITS PRE-WARM LEFT IS SWEPT (470 T84). The hung bound (470 T18) is enforced by the pre-warm that started the build, and
//! cargo is a process group of its own (the module's "never cuts"), so a pre-warm that goes - killed, its tree let go - leaves its
//! cargo running with nothing to bound it. On 2026-12-01 at 17:24:46Z a pre-warm's cargo test build of `rust/guard` (pid 2879791,
//! `diagram-backlog-t270`) went into a futex wait with no rustc under it and no cargo lock held; its pre-warm was ended after
//! 5h36m and the cargo ran on, orphaned, until the session read and killed it at 2026-12-03T06:36Z, 37 h 11 m after it began,
//! with no record under `alive/`. So every build a pre-warm starts carries `BY` (its pre-warm's pid), and each pre-warm, before
//! it starts anything, sweeps the machine: a marked build whose parent is not the pre-warm it names - and whose own parent is no
//! marked build, so a rustc under a stranded cargo is read inside its cargo's record - is, once older than the hung bound, read
//! from `/proc` into `alive/` as a hung build is (`hung.rs`: its process tree, then cargo's locks under the target directory its
//! own environment names) and killed with its group. One younger is left to finish: its JSON goes to a file (no reader to lose)
//! and a cut build can leave a link mixed (the module's "never cuts"). Label: the algorithmically easier route - the sweep rides
//! the pre-warm's own start, which every handout that moved a crate makes, rather than a watcher of its own; a stranded build is
//! read at the next such handout after its bound.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{hung, kill_group, World, BY, HUNG};
use crate::rustc::alive;

/// The kernel's clock ticks a second in `/proc/<pid>/stat`'s start time (`USER_HZ`), as `alive.rs` reads it.
const TICKS: f64 = 100.0;

/// The value of `name` in `pid`'s environment under `proc`, none where it is not set or cannot be read.
fn var(proc: &Path, pid: u32, name: &str) -> Option<String> {
    let text = std::fs::read(proc.join(pid.to_string()).join("environ")).ok()?;
    let want = format!("{name}=");
    text.split(|b| *b == 0)
        .map(String::from_utf8_lossy)
        .find_map(|e| e.strip_prefix(&want).map(str::to_owned))
}

/// Each build under `proc` whose pre-warm is gone, older than `hung`, read into `alive/` and killed: a line each.
pub(super) fn sweep(world: &World, proc: &Path, hung: Duration) -> String {
    let uptime: f64 = std::fs::read_to_string(proc.join("uptime"))
        .unwrap_or_default()
        .split_whitespace()
        .next()
        .and_then(|u| u.parse().ok())
        .unwrap_or(0.0);
    let mut pids: Vec<u32> = std::fs::read_dir(proc)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().to_string_lossy().parse().ok())
        .collect();
    pids.sort_unstable();
    let mut out = String::new();
    for pid in pids {
        let Some(by) = var(proc, pid, BY) else {
            continue;
        };
        let line =
            std::fs::read_to_string(proc.join(pid.to_string()).join("stat")).unwrap_or_default();
        let Some((_, ppid, start)) = alive::stat(&line) else {
            continue;
        };
        if ppid.to_string() == by || var(proc, ppid, BY).is_some() {
            continue;
        }
        if uptime - start / TICKS < hung.as_secs_f64() {
            continue;
        }
        let head = format!("prewarm: a stranded build, its pre-warm (pid {by}) gone");
        let mut text = alive::record(proc, pid, &head);
        let target =
            var(proc, pid, "CARGO_TARGET_DIR").map_or_else(|| world.target.clone(), PathBuf::from);
        text.push_str(&hung::locks(proc, &hung::files(world, &target)));
        let record = alive::keep(
            &alive::dir(world),
            &format!("prewarm-stranded-{by}"),
            pid,
            text,
        );
        kill_group(pid);
        let _ = writeln!(
            out,
            "prewarm: a stranded pre-warm build, pid {pid} (its pre-warm, pid {by}, gone), ran past {} s ({HUNG}) and was killed; \
             read before the kill: {}",
            hung.as_secs(),
            record.map_or_else(|| "none written".to_owned(), |p| p.display().to_string())
        );
    }
    out
}
