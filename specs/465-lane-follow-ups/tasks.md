# Tasks - feature 465, the lane's follow-ups: the follow-up defects and findings of features 461 and 464

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `spec.md` (FR-001 to FR-004), `request.md`; features 461's and 464's `tasks.md`, `plan.md` and `request.md`, which the
moved tasks come from.

No task is here yet. A task moved from 461 or 464 keeps its old id in its line (`(461 T<n>)`, `(464 T<n>)`); a new filing goes
through `make task-add F=465`.
- [ ] T16 lane-53's tier review findings f88 (redo), f89 and f90 (edge), on the batch of 461 T236/T248 and 465 T11-T14 that reached main by the direct route at ~07:45Z 2026-12-01 before a fix-up: each finding and its suggested fix in .git/l7r-lane/reviews/lane-53.reply.md; fix each red-first or restate its claim (464 T124), naming each outcome
      research: rendering
- [ ] T19 [bugfix] 464 T175's keep misses one end: lane-54 ended 'with what landed' when T18's revert on the candidate could not be made (2026-12-01 ~07:30Z), and its fix-up r94 (0b31645d3b, the lane and land lint fixes and f91's test) was kept nowhere - not on staging, not at refs/l7r/fixup-ended/lane-54 - so lane-55 met the same lint reds and charged 465 T16 (r96). Every end path of a batch with a fix-up commit keeps it (fixup::ended) and says so, the un-revertible-eject end included
      research: rendering
- [ ] T20 lane repair r96 (lane-55) charged 465 T16 with lint reds in rust/gate lane and land that staging's tip 047e95923f already fixed (T18's re-hand 3739c26c53 carries all of r94 0b31645d3b): cherry-pick -n of r94 on the tip was an empty delta, lint clean, builder-done refused 'nothing to commit'. Before routing a repair (or an eject) the lane re-runs the red check on staging's current tip and drops the repair when it is green - a red whose every unit is a crate's lint, format or test unit of one step, re-run over those crates once for each staging tip the batch meets; a cover, a build, a '<file> test' unit and every other red go on as before (tier review lane-57 f94, f95)
      research: rendering
- [ ] T22 [bugfix] 465 T20's re-check on staging's tip answers only crate lint, format and test units (rust/gate/crates/lane/src/runner/run/snapshot/recheck.rs): a cover-run or cover-build unit names its crates (l7r-gate.sh rust cover --crate runs crate-scoped) and a '<file> test' unit's crate is known from its path, yet both are left unchecked, so a red staging's tip already mended still files the no-op repair T20 exists to stop (lane-57's tier review f94, r98's candidate)
      research: rendering
