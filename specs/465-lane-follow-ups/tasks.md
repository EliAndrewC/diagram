# Tasks - feature 465, the lane's follow-ups: the follow-up defects and findings of features 461 and 464

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `spec.md` (FR-001 to FR-004), `request.md`; features 461's and 464's `tasks.md`, `plan.md` and `request.md`, which the
moved tasks come from.

No task is here yet. A task moved from 461 or 464 keeps its old id in its line (`(461 T<n>)`, `(464 T<n>)`); a new filing goes
through `make task-add F=465`.
- [ ] T16 lane-53's tier review findings f88 (redo), f89 and f90 (edge), on the batch of 461 T236/T248 and 465 T11-T14 that reached main by the direct route at ~07:45Z 2026-12-01 before a fix-up: each finding and its suggested fix in .git/l7r-lane/reviews/lane-53.reply.md; fix each red-first or restate its claim (464 T124), naming each outcome
      research: rendering
- [ ] T18 [bugfix] the lane re-reports the same refused tick on every poll ('465 T14 reached main by another route, but not every tick ... has no report.md', 2026-12-01 ~08:20Z, three times), waking the session each time for nothing it can act on: the tick was already made on staging and only waits for later filings (465 T16, T17) to reach main - say a refused tick once per batch, and not at all when the task is already ticked on staging
      research: rendering
- [ ] T19 [bugfix] 464 T175's keep misses one end: lane-54 ended 'with what landed' when T18's revert on the candidate could not be made (2026-12-01 ~07:30Z), and its fix-up r94 (0b31645d3b, the lane and land lint fixes and f91's test) was kept nowhere - not on staging, not at refs/l7r/fixup-ended/lane-54 - so lane-55 met the same lint reds and charged 465 T16 (r96). Every end path of a batch with a fix-up commit keeps it (fixup::ended) and says so, the un-revertible-eject end included
      research: rendering
- [ ] T20 lane repair r96 (lane-55) charged 465 T16 with lint reds in rust/gate lane and land that staging's tip 047e95923f already fixed (T18's re-hand 3739c26c53 carries all of r94 0b31645d3b): cherry-pick -n of r94 on the tip was an empty delta, lint clean, builder-done refused 'nothing to commit'. Before routing a repair (or an eject) the lane re-runs the red check on staging's current tip and drops the repair when it is green
      research: rendering
