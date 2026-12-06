//! The pre-warm tests' stand-in cargo that stays in a build (`SLOW`, `SLOW_EACH`) and the file that holds it there (`Slow`), moved
//! out of `prewarm.rs` past its 1,000-line bar (repair r278).

use std::path::PathBuf;

use super::World;

/// A fake cargo that stays in a build for as long as `slow` lies beside it - for 30 s at most, so a test that fails before it
/// removes the file ends red instead of holding the suite (it held a batch's checks for 9 minutes on 2026-11-26).
pub(super) const SLOW: &str =
    "i=0\n[ \"$1\" = test ] && while [ -f \"$(dirname \"$0\")/slow\" ] && [ $i -lt 600 ]; do sleep 0.05; i=$((i+1)); done\nexit 0";

/// `SLOW` with each kind of build held by a file of its own: a test build by `slow`, a coverage build (`--lib`) by `slow-cover`. A test
/// that waits for a coverage build behind a test build lets the test build go first: under `SLOW` that one ended only at its 600th
/// poll, 36.7 s idle, past `until_calls`' minute under the correctness tier's coverage load (lane-227, repair r278).
pub(super) const SLOW_EACH: &str = "i=0\nf=slow\ncase \" $* \" in *\" --lib \"*) f=slow-cover;; esac\n[ \"$1\" = test ] && while [ -f \"$(dirname \"$0\")/$f\" ] && [ $i -lt 600 ]; do sleep 0.05; i=$((i+1)); done\nexit 0";

/// `SLOW`'s `slow` file, laid beside it and removed when this drops - by the test where its build should end, or by the unwind of an
/// assertion failed inside a `std::thread::scope`, which drops the scope's locals before the scope joins the pre-warm run. Laid
/// inside the scope's closure, so a red test frees the stand-in within one poll: the old shape, `slow` removed by a line after the
/// assertions, left the joined run waiting on each build's 600 polls (69.9 s for one red at load 17, 451 T454).
pub(super) struct Slow(PathBuf);

impl Slow {
    pub(super) fn lay(world: &World) -> Slow {
        Slow::lay_named(world, "slow")
    }

    /// `SLOW_EACH`'s file `name` (`slow` or `slow-cover`), laid beside it.
    pub(super) fn lay_named(world: &World, name: &str) -> Slow {
        let file = world.target.join(name);
        std::fs::write(&file, "").unwrap();
        Slow(file)
    }
}

impl Drop for Slow {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
