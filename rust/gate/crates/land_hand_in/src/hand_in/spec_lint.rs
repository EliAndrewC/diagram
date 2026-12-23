// Spec-lint at a hand-in onto `staging`. No first pass is asked at `staged`, so a finding the work introduced, such as an unlabeled
// figure in a `specs/*/research.md`, would meet only the lane's push-checks and stall a whole batch there. The lint takes seconds,
// so it is asked here.
//
// It is asked over the whole of each spec file the work touches, less what main's merge base (`git merge-base HEAD origin/main`,
// the push-checks' own base) already holds in it (`--touched`). The base the work was applied onto (`L7R_DELTA_BASE`) only chooses
// which files count as touched. Were it the base whose findings are taken away, as `--delta` has it, a figure `staging` already
// held would pass here and be refused by the push-checks, which judge from `origin/main`. A spec file the work leaves alone is not
// its.

use l7r_gate_core::delta_base::VAR as DELTA_BASE;

use super::super::Land;
use super::Asked;

// The refusal for each finding `l7r-gate check spec-lint --touched <tree>` names in the spec files the work touches, with the fix
// it names and the re-run; none where it is clean. A lint that cannot be run is a refusal too, never a clear.
// PROCESS: SPEC_LINTED_BEFORE_REVIEW.touched_files_whole
pub fn refusal(land: &Land, asked: &Asked) -> Option<String> {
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
