// The audit register's delta check at a hand-in onto `staging`. The hand-in asks no first pass there, and work can reach main by a
// route that asks no push table (the correctness tier's direct route, `rust/gate/crates/lane_tier/src/snapshot/direct.rs`), so
// without this a new mechanism lands with no entry in the register. The check takes seconds and judges only the work against the
// base it was applied onto (`L7R_DELTA_BASE`), and the builder who added the mechanism is here to write its entry.

use l7r_gate_core::delta_base::VAR as DELTA_BASE;

use super::super::Land;
use super::Asked;

// The refusal `l7r-gate check audit-register --delta <tree>` gives the work - its own lines, which name each mechanism, the entry's
// skeleton and the `AUDIT_ENTRY_OK` escape - and the re-run; none where it is clean. A check that cannot be run is a refusal too.
pub fn refusal(land: &Land, asked: &Asked) -> Option<String> {
    let (gate, tree) = (land.gate(), asked.tree.to_string_lossy().into_owned());
    let cmd = [
        gate.as_str(),
        "check",
        "audit-register",
        "--delta",
        tree.as_str(),
    ];
    match land.run(&cmd, &[(DELTA_BASE, asked.base)]) {
        Ok((0, _)) => None,
        Ok((_, out)) => Some(format!("the audit register's delta check refused the work, as the push-checks would (474 T40) - write the entry its lines give under docs/process/audits/ (or a `covers:` line in the entry it belongs to), then run make builder-done again:\n{}", out.trim_end())),
        Err(why) => Some(format!("the audit register's delta check could not be run: {why} - run make builder-checks BUILDER_AUDIT_REGISTER=1 in {tree} to see why")),
    }
}
