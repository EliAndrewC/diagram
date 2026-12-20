// SPEC-LINT AT A HAND-IN ONTO `staging` (462 T629). WHY: at `staged` the hand-in asks no first pass (462 T592), so a spec finding the
// work introduced - an unlabeled figure in a `specs/*/research.md` - met only the lane's push-checks, each stalling a batch's first
// pass: 358 T05 handed in 3 and 358 T01 11 (observed 2026-12-01, method: the lane's push-checks output on 462 T627's batch). The
// lint takes seconds (no lint, no gate: the GM's ruling of 462 T592 stands), so it is asked here, over the WHOLE of each spec file
// the work touches minus what main's merge base (`git merge-base HEAD origin/main`, the push-checks' own base) already holds in it
// (`--touched`). The base the work was applied onto (`L7R_DELTA_BASE`, 461 T37) only chooses which files count as touched, never
// the base whose findings are removed: `--delta` subtracted a figure `staging` already held, and 358 T03's tree ran it clean over 11
// findings the push-checks, judging from `origin/main`, refused (observed 2026-12-01, method: its full lint beside the push-check's
// output). A spec file the work leaves alone is not its.

use l7r_gate_core::delta_base::VAR as DELTA_BASE;

use super::super::Land;
use super::Asked;

// The refusal for each finding `l7r-gate check spec-lint --touched <tree>` names in the spec files the work touches, with the fix
// it names and the re-run; none where it is clean. A lint that cannot be run is a refusal too, never a clear.
// PROCESS: SPEC_LINTED_BEFORE_REVIEW.touched_files_whole
pub(super) fn refusal(land: &Land, asked: &Asked) -> Option<String> {
    let (gate, tree) = (land.gate(), asked.tree.to_string_lossy().into_owned());
    let cmd = [
        gate.as_str(),
        "check",
        "spec-lint",
        "--touched",
        tree.as_str(),
    ];
    let (rc, out) = land
        .run(&cmd, &[(DELTA_BASE, asked.base)])
        .unwrap_or_else(|why| {
            (
                2,
                format!(
                    "it could not be run: {why} - run make builder-checks in {tree} to see why"
                ),
            )
        });
    (rc != 0).then(|| format!("spec-lint found these in the spec files the work touches, which the lane's push-checks would refuse (462 T629) - label each figure as its line says (`m:<key>` in measurements.json, or `observed <YYYY-MM-DD>, method: <how>` in its sentence), then run make builder-done again:\n{}", out.trim_end()))
}
