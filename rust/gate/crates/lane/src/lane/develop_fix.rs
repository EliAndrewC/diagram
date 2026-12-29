// `make develop-fix`: its words read from the environment, and promotion's own runner stopped and started around the move. The command
// itself is `lane_tier/src/develop_fix.rs`.

use std::path::Path;

use karo_gate_core::Reply;

use crate::develop_fix::{develop_fix, Ask, Fix};
use crate::runner::{self, check};
use crate::snapshot;
use crate::supervised::Which;

// The fix `C=` names put onto `develop`. `start_s` and `stop_s`: how long the runner is waited for, to start and to end.
pub(super) fn cli(
    common: &Path,
    cwd: &Path,
    exe: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    (start_s, stop_s): (f64, f64),
) -> Reply {
    let checks = match check::knobs(common) {
        Ok((_, checks)) => checks,
        Err(e) => return super::reply(String::new(), format!("develop-fix: {e}\n"), 1),
    };
    let word = |name: &str| env(name).unwrap_or_default();
    let ask = Ask {
        change: word("C"),
        batches: word("BATCH"),
        crates: word("CRATE"),
        suites: word("SUITE"),
        reason: word("REASON"),
        skip: word("SKIP_CHECK"),
    };
    let fix = Fix {
        common,
        cwd,
        now: &crate::hold::now,
        checks: &checks,
        make: &snapshot::make,
        pause: &|| pause(common, stop_s),
        resume: &|| check::start(common, &runner::runner_exe(common, exe), "setsid", start_s),
        refresh: &snapshot::tools,
    };
    develop_fix(&fix, &ask)
}

// Promotion's runner ended at once: whether one ran, or that it still holds its lock.
fn pause(common: &Path, stop_s: f64) -> Result<bool, String> {
    let lock = Which::Check.runner_lock(common);
    let ran = crate::locks::held_at(&lock);
    let said = check::stop(common, true, stop_s);
    if crate::locks::held_at(&lock) {
        return Err(format!(
            "promotion's runner did not stop, so nothing moved - {}{}",
            said.stdout, said.stderr
        ));
    }
    Ok(ran)
}

#[cfg(test)]
mod tests;
