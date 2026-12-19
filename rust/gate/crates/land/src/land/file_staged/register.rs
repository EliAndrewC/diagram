// THE AUDIT REGISTER'S DELTA CHECK AT A FILING ONTO `staging` (494 T50): [`refusals`]. WHY: a hand-in is asked it (474 T40,
// `hand_in/audit_register.rs`) and the session's filing was not, so the trial figures of 2026-12-18 reached `staging` with no entry
// naming them, passed the promotion, and at 2026-12-19T01:25:32Z stopped lane-602 whole (11 hand-ins, 8.6 min) at `make land`'s
// first pass, on a row naming no change of the batch.

use std::path::Path;

use l7r_gate_core::delta_base;

use super::must;

// The lines `l7r-gate check audit-register --delta` refuses `to` with, its base `tip`, the commit `staging` stands at: what the
// filing itself adds. Run in this process, as `md_size.rs` runs its check, in `tree`, whose files are `to`'s. None where it is
// clean, where `AUDIT_ENTRY_OK` passes it, or where `tip..to` stays under `specs/`, which holds no measurement, mechanism or entry:
// the usual filing, spared the check's half second and an entry somebody else left malformed.
pub(super) fn refusals(tree: &Path, tip: &str, to: &str) -> Result<Vec<String>, String> {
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
