//! THE TREE'S TARGET LOCK BEFORE THE SLOT (feature 461 T253). Cargo holds its build directory (`<target>/<profile>/.cargo-lock`,
//! an exclusive `flock`) for the length of a call, so a second cargo of the same tree waits on it - and a call of the checks took
//! its build slot first and then started cargo, so it held a wide slot with no thread running while the tree's background pre-warm
//! (`prewarm.rs`) finished the crate in flight: in 461 T249's run A 24 s of 63 (`docs/records/measurements/2026-11-30/build-slots/
//! results.md`, section 2). Counted from the Phase lines of the clone's event logs and `/diagram`'s, 2026-11-26 22:00Z to
//! 2026-12-01 02:43Z: 125 compiling steps (121 `build`, 2 `test`, 1 `lint`, 1 `cover-build`) started inside a `prewarm` line of
//! their own tree, 1,794 s of overlap, of which up to 705 s fell in a `slot-wait` (no slot held) - so about 1,090 s of a held slot
//! idle, an estimate (the overlap is the step's start to the pre-warm line's end; `tool-build`'s 22, under `target/tool`, wait on no
//! lock the pre-warm takes and are left out).
//!
//! So a call waits for its build directory's lock to be free FIRST, holding nothing, and then takes its slot (`slot::around`,
//! `slot::around_small`). A look is `flock -n` on the lock file, opened read only and never made, dropped at once: it holds the
//! lock for the length of one `flock` start, so a cargo asking at that instant waits that long. The wait is the slot's own
//! throughput rule, never a refusal: its ceiling, notice and poll are the slot's knobs, past the ceiling the call goes on to its
//! slot as before (said), and a lock file missing, a `flock` that cannot start, or no slots on the machine (a run under a holder,
//! `L7R_BUILD_SLOTS=0`) is no wait. The lock taken free is not kept: another cargo may take it between the look and this call's
//! cargo, which then waits as before - the pre-warm starts no crate once a real run is in its tree, so that is a race of a poll.
//! The wait writes no `Phase` line of its own: it falls in its step's span (`build`, `lint`), where cargo's own wait fell before.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::slot::{try_lock, Slots, Try};

/// The lock file the cargo call `args` takes: `.cargo-lock` of its profile's build directory under the call's `CARGO_TARGET_DIR`
/// (else `tree`, the run's target directory). `dev` and `test` build in `debug`, `release` and `bench` in `release`, any other
/// profile in its own name; a word after `--` is the program's, never cargo's.
pub(super) fn lock_of(args: &[String], env: &BTreeMap<String, String>, tree: &Path) -> PathBuf {
    let target = env
        .get("CARGO_TARGET_DIR")
        .filter(|t| !t.is_empty())
        .map_or_else(|| tree.to_path_buf(), PathBuf::from);
    let mut profile = "dev".to_owned();
    let mut words = args.iter().take_while(|w| *w != "--");
    while let Some(w) = words.next() {
        if w == "--release" {
            "release".clone_into(&mut profile);
        } else if w == "--profile" {
            if let Some(p) = words.next() {
                profile.clone_from(p);
            }
        } else if let Some(p) = w.strip_prefix("--profile=") {
            p.clone_into(&mut profile);
        }
    }
    let dir = match profile.as_str() {
        "dev" | "test" => "debug",
        "release" | "bench" => "release",
        other => other,
    };
    target.join(dir).join(".cargo-lock")
}

/// Is `lock` held by another process at this instant? Never where the file is missing or `flock` cannot start.
fn held(flock: &str, lock: &Path) -> bool {
    std::fs::File::open(lock).is_ok_and(|file| matches!(try_lock(flock, &file), Try::Busy))
}

/// Wait, holding no slot, while `lock` is held - by `slots`' clock, poll, notice and ceiling, each notice and the ceiling said
/// through `say`; none where the machine has no slots.
pub(super) fn wait_free(slots: &Slots, lock: &Path, say: &mut dyn FnMut(&str)) {
    if slots.count == 0 {
        return;
    }
    let began = slots.clock.now();
    let mut next = slots.notice;
    while held(&slots.flock, lock) {
        let so_far = slots.clock.now().saturating_sub(began);
        if so_far >= slots.ceiling {
            say(&format!(
                "rust-checks: waited {} s on this tree's target lock {} - taking a build slot anyway (feature 461 T253)\n",
                so_far.as_secs(),
                lock.display()
            ));
            return;
        }
        if so_far >= next {
            say(&format!(
                "rust-checks: waiting on this tree's target lock {}, {} s so far - another cargo of this tree (its pre-warm) holds it; no build slot is held meanwhile (feature 461 T253)\n",
                lock.display(),
                so_far.as_secs()
            ));
            next += slots.notice;
        }
        slots.clock.sleep(slots.poll);
    }
}
