// The audit register's delta check at a filing onto `staging`: [`refusals`]. A builder's work is asked it at the landing, or by this same
// function before the lane's direct route pushes it to main (`lane_tier/src/snapshot/direct.rs`).
// Without it here, a measurement filed with no entry naming it would pass the promotion and stop a whole batch at `make land`'s first
// pass, on a fault that none of the batch's hand-ins made.

use std::path::Path;

use l7r_gate_core::delta_base;

use super::must;

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.filing_asked
// The lines `l7r-gate check audit-register --delta` refuses `to` with, its base `tip`, the commit `staging` (for the direct route,
// main) stands at: what the work itself adds. Run in this process, as `md_size.rs` runs its check, in `tree`, whose files are
// `to`'s. None where it is clean, where `AUDIT_ENTRY_OK` passes it, or where `tip..to` stays under `specs/`, which holds no
// measurement, mechanism or entry: the usual filing, spared the check's half second and an entry somebody else left malformed.
pub fn refusals(tree: &Path, tip: &str, to: &str) -> Result<Vec<String>, String> {
    let changed = must(tree, &["diff", "--no-renames", "--name-only", tip, to])?;
    if changed.lines().all(|p| p.starts_with("specs/")) {
        return Ok(Vec::new());
    }
    let args = ["audit-register", "--delta", &tree.to_string_lossy()].map(str::to_owned);
    let said = delta_base::with(tip, || l7r_gate_checks::checks::cli(&args, tree));
    if said.code == 0 {
        return Ok(Vec::new());
    }
    Ok(said.stderr.lines().map(str::to_owned).collect())
}
