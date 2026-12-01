# 358-found-feature280-settlement-reviews-measured-fixed - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T00 The plan review the plan gate owes before any tick: `spec-fidelity` in its PLAN REVIEW mode on `request.md`, `spec.md` and `plan.md`
      `specs/358-*/` has no `plan-review.json`, and without it the plan gate (`rust/gate/crates/plan/src/plan/status.rs`, `plan-review-missing`) refuses every tick. The plan's four rounds were the general spec-review mode, which writes no such record. PE1, PE2 and the creek-mouth exception were each ruled in those rounds.
      one job: dispatch `spec-fidelity` in PLAN REVIEW mode on the three files; the reviewer records its JSON with `make plan-verdict F=358 FILE=<json> AS=spec-fidelity` (only the `spec-fidelity` subagent passes `AS=spec-fidelity`).
      before T01's tick, and before any other.
      research: rendering
      American spellings, hyphens only
      verify: DONE. spec-fidelity PLAN REVIEW CLEAR, recorded in plan-review.json
- [x] T05 Take the XIII baseline (R4) and the performance bookend's before figure on unmodified code, before the first edit of any build (Phase 1's filing, T06, T07 or the governed filing)
      owed only where T04 records FR-003 or FR-006 still there, or T03 reads a creek mouth's gap. Else `make task-withdraw F=358 T=T05 WHY="nothing builds: <T04's and T03's outcome>"`.
      in a detached worktree (`git worktree add --detach`) at the commit the builds start from: `make cohort FIELD=mulberry_dike_fishpond`, `make cohort FIELD=polder_grid`, `make seeds`, `make maps TIER=hamlets SCOPE=all`. The pass counts go in research.md as R4, with the date and the commit.
      `make work-budget` (`field.polder` and `waterward.polder` among its stages), its figures recorded in R4 as the bookend's before.
      three jobs: the baseline runs, the work budget, the record
      research: rendering (a run of the checks and their counts, no decision)
      American spellings, hyphens only
      verify: DONE. landed on main by another route (a hand push or the direct route) - ticked by the lane (lane-63), no gate
