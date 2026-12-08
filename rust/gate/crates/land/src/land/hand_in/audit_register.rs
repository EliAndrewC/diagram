//! THE AUDIT REGISTER'S DELTA CHECK AT A HAND-IN ONTO `staging` (474 T40). WHY: at `staged` the hand-in asks no first pass (462 T592),
//! and the push table's `audit-register` row runs only where a landing pushes through `make land`; the correctness tier's direct
//! route (`lane`'s `snapshot/direct.rs`, a `[blocking]` hand-in) fast-forwards main over `develop` with no push table at all. So nine
//! mechanisms - 470 T06's and 467 T32's guards, 474 T01's `RANGE_MAX`, 470 T18's `HUNG_S`, 470 T38's `MEM_LINE_DOWN_S` and
//! `RESERVE_BYTES`, 468 T69's `RACE_TRIES`, 467 T18's `GLOB_LIMIT`, lane-72 fix-up r112's `REPAIRS_LOCK_S` - reached main with no
//! entry and no `AUDIT_ENTRY_OK` (observed 2026-12-02, method: `make audits`' BACKFILL at develop 98cf1527c7, each commit's route read
//! from `l7r-lane/lane.jsonl`'s `direct` lines). The check takes seconds and judges only the work against the base it was applied onto
//! (`L7R_DELTA_BASE`, 461 T37), so it is asked here, beside spec-lint (462 T629), where the builder who added the mechanism answers it.

use l7r_gate_core::delta_base::VAR as DELTA_BASE;

use super::super::Land;
use super::Asked;

/// The refusal `l7r-gate check audit-register --delta <tree>` gives the work - its own lines, which name each mechanism, the entry's
/// skeleton and the `AUDIT_ENTRY_OK` escape - and the re-run; none where it is clean. A check that cannot be run is a refusal too.
pub(super) fn refusal(land: &Land, asked: &Asked) -> Option<String> {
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
