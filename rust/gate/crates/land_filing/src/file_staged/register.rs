// The audit register's delta check at a filing onto `staging`: [`asked`]. A builder's work is asked it at the landing, or by this same
// function before the lane's direct route pushes it to main (`lane_tier/src/snapshot/direct.rs`).
// Without it here, a measurement filed with no entry naming it would pass the promotion and stop a whole batch at `make land`'s first
// pass, on a fault that none of the batch's hand-ins made.

use std::path::Path;

use l7r_gate_checks::checks::REGISTER_TOLD;
use l7r_gate_core::delta_base;

use super::must;

// What the check says: the lines it refuses with, none where it passes, and a line for each fault of an entry the work leaves as it was.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Said {
    pub refused: Vec<String>,
    pub told: Vec<String>,
}

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.filing_asked
// What `l7r-gate check audit-register --delta` says of `to`, its base `tip`, the commit `staging` (for the direct route, main) stands
// at: of what the work itself adds. Run in this process, as `md_size.rs` runs its check, in `tree`, whose files are `to`'s. Nothing is
// refused where `AUDIT_ENTRY_OK` passes it, and nothing asked where `tip..to` stays under `specs/`, which holds no measurement,
// mechanism or entry: the usual filing, spared the check's half second.
pub fn asked(tree: &Path, tip: &str, to: &str) -> Result<Said, String> {
    let changed = must(tree, &["diff", "--no-renames", "--name-only", tip, to])?;
    if changed.lines().all(|p| p.starts_with("specs/")) {
        return Ok(Said::default());
    }
    let args = ["audit-register", "--delta", &tree.to_string_lossy()].map(str::to_owned);
    let said = delta_base::with(tip, || l7r_gate_checks::checks::cli(&args, tree));
    let lines = |text: &str| text.lines().map(str::to_owned).collect::<Vec<String>>();
    let mut told = lines(&said.stdout);
    told.retain(|l| l.starts_with(REGISTER_TOLD));
    let refused = if said.code == 0 {
        Vec::new()
    } else {
        lines(&said.stderr)
    };
    Ok(Said { refused, told })
}
