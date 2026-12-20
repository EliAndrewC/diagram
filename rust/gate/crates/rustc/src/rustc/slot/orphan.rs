// A TOKEN NOBODY BUILDS ON IS TAKEN BACK (497 T12). WHY: on 2026-12-19 three tool launchers whose caller, a flow test, had been ended
// and its scratch repository deleted stood from about 18:24Z to 19:22Z holding 3 of the 4 compiler tokens in use, no cargo under them,
// each waiting on its own broker (`build-slot.sh`'s `_build_slot_broker`, blocked in a read, mended by the same task), so every build
// on the machine shared one. A flock ends only with its holder, so taking the token back is ending the holder.
//
// THE RULE: a call waiting for its first token looks at each `notice`. A holder is a process whose own descriptor holds the lock on a
// token file of this pool (`/proc/<pid>/fdinfo`, so one that only looks at the file is none). It is ended, by SIGTERM, where its
// working directory is deleted and no cargo, rustc or clippy-driver runs under it - nor under any process above it that holds a
// token too, a launcher's broker being its child beside the cargo and a linker inheriting the cargo's token - at two looks running, so a holder between its take and its cargo is never
// ended by the one look. A holder with a live directory is never touched, whatever it does: that wait is only said, as before.
// `build-slot.sh`'s `_build_slot_orphans` is the same rule for the shell's waiters.

use std::path::Path;

use l7r_base::signal::{send, Target, SIGTERM};

use super::hung::compiling;
use crate::rustc::alive;

// Whether `pid` holds the lock on a token file under `dir`, by its descriptors under `proc`.
fn holds(proc: &Path, pid: u32, dir: &Path) -> bool {
    let at = proc.join(pid.to_string());
    std::fs::read_dir(at.join("fd"))
        .into_iter()
        .flatten()
        .flatten()
        .any(|fd| {
            let token = std::fs::read_link(fd.path()).is_ok_and(|to| {
                to.parent() == Some(dir)
                    && to.file_name().is_some_and(|n| {
                        n.to_string_lossy()
                            .strip_prefix("token-")
                            .is_some_and(|i| i == "quick" || i.parse::<usize>().is_ok())
                    })
            });
            token
                && std::fs::read_to_string(at.join("fdinfo").join(fd.file_name()))
                    .is_ok_and(|t| t.contains("FLOCK") && t.contains("WRITE"))
        })
}

// Whether `pid`'s working directory is deleted, as the kernel's link says it.
fn unrooted(proc: &Path, pid: u32) -> bool {
    std::fs::read_link(proc.join(pid.to_string()).join("cwd"))
        .is_ok_and(|to| to.to_string_lossy().ends_with(" (deleted)") && !to.exists())
}

// The process `pid` is a child of.
fn parent(proc: &Path, pid: u32) -> Option<u32> {
    let text = std::fs::read_to_string(proc.join(pid.to_string()).join("stat")).ok()?;
    alive::stat(&text).map(|s| s.1)
}

// Each holder of a token under `dir` with a deleted working directory and no compiler (the module's rule), read from `proc`.
pub(in crate::rustc) fn idle(proc: &Path, dir: &Path) -> Vec<u32> {
    let me = std::process::id();
    alive::entries(proc)
        .into_iter()
        .filter(|&pid| pid != me && unrooted(proc, pid) && holds(proc, pid, dir))
        .filter(|&pid| {
            let above = |&p: &u32| parent(proc, p).filter(|&up| holds(proc, up, dir));
            !std::iter::successors(Some(pid), above).any(|p| compiling(proc, p))
        })
        .collect()
}

// One look: each holder idle now and at the look `before` ended and said; those idle now, for the next look.
pub(in crate::rustc) fn swept(
    proc: &Path,
    dir: &Path,
    before: &[u32],
    say: &dyn Fn(&str),
) -> Vec<u32> {
    let now = idle(proc, dir);
    for &pid in now.iter().filter(|p| before.contains(p)) {
        if send(Target::Process(pid), SIGTERM) {
            say(&format!(
                "rust-checks: a compiler token taken back: pid {pid} ended, its directory deleted and no compiler under it (497 T12)\n"
            ));
        }
    }
    now
}
