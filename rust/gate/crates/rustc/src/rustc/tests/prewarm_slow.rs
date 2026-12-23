// The pre-warm tests' stand-in cargo that stays in a build (`SLOW`, `SLOW_EACH`), and the file that holds it there (`Slow`).

use std::path::PathBuf;

use super::World;

// A fake cargo that stays in a build for as long as `slow` lies beside it, for 30 s at most, so that a test that fails before it removes
// the file ends red instead of holding the suite.
pub(super) const SLOW: &str =
    "i=0\n[ \"$1\" = test ] && while [ -f \"$(dirname \"$0\")/slow\" ] && [ $i -lt 600 ]; do sleep 0.05; i=$((i+1)); done\nexit 0";

// `SLOW` with each kind of build held by a file of its own: a test build by `slow`, a coverage build (`--lib`) by `slow-cover`. A test
// that waits for a coverage build behind a test build can then let the test build go first; under `SLOW` that one ends only at its 600th
// poll, which under load comes too near `until_calls`' minute.
pub(super) const SLOW_EACH: &str = "i=0\nf=slow\ncase \" $* \" in *\" --lib \"*) f=slow-cover;; esac\n[ \"$1\" = test ] && while [ -f \"$(dirname \"$0\")/$f\" ] && [ $i -lt 600 ]; do sleep 0.05; i=$((i+1)); done\nexit 0";

// `SLOW`'s `slow` file, laid beside it and removed when this drops: by the test where its build should end, or by the unwind of an
// assertion failed inside a `std::thread::scope`, which drops the scope's locals before the scope joins the pre-warm run. So it is laid
// inside the scope's closure. Removed by a line after the assertions, it would leave a red test waiting on each build's 600 polls.
pub(super) struct Slow(PathBuf);

impl Slow {
    pub(super) fn lay(world: &World) -> Slow {
        Slow::lay_named(world, "slow")
    }

    // `SLOW_EACH`'s file `name` (`slow` or `slow-cover`), laid beside it.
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
