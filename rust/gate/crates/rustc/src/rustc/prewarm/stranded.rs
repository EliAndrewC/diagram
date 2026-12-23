// A BUILD ITS PRE-WARM LEFT IS SWEPT. The hung bound is enforced by the pre-warm that started the build, and cargo is a process group
// of its own (`prewarm.rs`, "It never cuts a build in flight"), so a pre-warm that goes - killed, its tree let go - leaves its cargo
// running with nothing to bound it: one that hung so sat for over a day with no record. So every build a pre-warm starts carries `BY`
// (its pre-warm's pid), and each pre-warm, before it starts anything, sweeps the machine. It looks for a marked build whose parent is
// not the pre-warm it names, and whose own parent is no marked build, so that a rustc under a stranded cargo is read inside its cargo's
// record. Once older than the hung bound, such a build is read from `/proc` into `alive/` as a hung build is (`hung.rs`: its process
// tree, then cargo's locks under the target directory its own environment names) and killed with its group. A younger one is left to
// finish: its JSON goes to a file, so it has no reader to lose, and a cut build can leave a broken link.
//
// The sweep rides the pre-warm's own start, the simpler way, rather than a watcher of its own, so a stranded build is read at the first
// pre-warm after its bound.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{hung, kill_group, World, BY, HUNG};
use crate::rustc::alive;

// The kernel's clock ticks a second in `/proc/<pid>/stat`'s start time (`USER_HZ`), as `alive.rs` reads it.
const TICKS: f64 = 100.0;

// The value of `name` in `pid`'s environment under `proc`, none where it is not set or cannot be read.
fn var(proc: &Path, pid: u32, name: &str) -> Option<String> {
    let text = std::fs::read(proc.join(pid.to_string()).join("environ")).ok()?;
    let want = format!("{name}=");
    text.split(|b| *b == 0)
        .map(String::from_utf8_lossy)
        .find_map(|e| e.strip_prefix(&want).map(str::to_owned))
}

// Each build under `proc` whose pre-warm is gone, older than `hung`, read into `alive/` and killed: a line each.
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
