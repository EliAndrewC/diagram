# Tasks - feature 500, 495's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
- [ ] T04 [kind: local/tooling] [procedure: process-decision-conversion] conversion trial 13: `BUILDER_CONTEXT_CAP` (the GM, 2026-12-21: no most trials - one at a time, the fixes in between, until three in a row need no fix to the conversion process, a general fault conversions would keep meeting counted as one; then the trials stop and he is asked about the rollout; and 2026-12-21: a trial waits only on fixes to the conversion procedure the trials before it found): its old-layout decision converted to the new format by the conversion procedure, its rule sites cited in the bare rule form; filed once trial 12's (495 T97) close-out named no procedure fix; measured as trial 12 was, with its context at the first write of CLAUDE.md and at the hand-in; successful if it leaves no obvious problem to fix and no obvious improvement to make
      research: rendering
- [x] T22 [kind: local/tooling] [procedure: process-decision-conversion] conversion trial 14: `LANDING_TAKES_FINISHED_WORK` (the GM, 2026-12-21: no most trials, one at a time with the fixes in between, until three in a row need no fix to the conversion process; then he is asked about the rollout; the trials and their fixes before all other work): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was (waits: T03, T06, T16, T18, T19, T20, T21 land)
      research: rendering
      verify: DONE. close-out recorded by make procedure-close (T22's close-out (process-decision-conversion) recorded in plan-review.json; run in light1, its records carried to this paperwork tree as the tick refuses a pool tree)
- [ ] T30 [kind: local/tooling] check process-idents red on staging d3f126019b, outside any conversion: rust/guard/run_state/src/guards/scratch_sweep_hooks.rs:36's setting DAY (86_400.0) cites no process decision (PROCESS: <IDENT>, GUESS or NONE wanted), so make quick exits 2 in every tree; found by 500 T22's make quick, 2026-12-21; last touched by c3b9b76c44 (lane-620 fix-up r657)
      research: rendering
