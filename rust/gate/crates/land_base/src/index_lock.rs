// A git command that meets the lock of the tree's index (`index.lock`) waits for it.

// How many times a git command that finds the tree's `index.lock` taken is run, and the pause before each further one in milliseconds:
// about 10 s in all, as long as a ref's lock is waited for ([`super::branches::REF_LOCK_WAIT_MS`]). Git has no wait of its own for this
// lock. A lock is held for one write of the index, and a `git status` run in the tree takes it too, so one met is most often gone at the
// next try; past them all it was left by a process that died, and git's words name the file. A GUESS knob,
// `docs/process/audits/ref-lock-wait.md`.
// PROCESS: GUESS
pub const INDEX_LOCK_TRIES: u32 = 100;
// PROCESS: GUESS
pub const INDEX_LOCK_PAUSE_MS: u64 = 100;
// A test that holds the lock for good waits the tries out, so tests take few.
// PROCESS: NONE
const TRIES_IN_TESTS: u32 = 3;

// The exit code, stdout and stderr of the git command `run` starts, started again while another process holds the tree's index lock. Git
// takes that lock before it changes anything, so a command refused for it has done nothing.
pub fn past_lock(
    run: impl Fn() -> Result<std::process::Output, String>,
) -> Result<(i32, String, String), String> {
    let tries = if karo_gate_core::program::real() {
        INDEX_LOCK_TRIES
    } else {
        TRIES_IN_TESTS
    };
    let mut tried = 1;
    loop {
        let out = run()?;
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        let locked = !out.status.success() && err.contains("index.lock': File exists");
        if !locked || tried == tries {
            let said = String::from_utf8_lossy(&out.stdout).into_owned();
            return Ok((out.status.code().unwrap_or(-1), said, err));
        }
        tried += 1;
        std::thread::sleep(std::time::Duration::from_millis(INDEX_LOCK_PAUSE_MS));
    }
}

#[cfg(test)]
mod tests;
