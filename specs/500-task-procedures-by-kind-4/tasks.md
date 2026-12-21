# Tasks - feature 500, 495's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
- [ ] T30 [kind: local/tooling] check process-idents red on staging d3f126019b, outside any conversion: rust/guard/run_state/src/guards/scratch_sweep_hooks.rs:36's setting DAY (86_400.0) cites no process decision (PROCESS: <IDENT>, GUESS or NONE wanted), so make quick exits 2 in every tree; found by 500 T22's make quick, 2026-12-21; last touched by c3b9b76c44 (lane-620 fix-up r657)
      research: rendering
- [ ] T32 [kind: local/tooling] make builder-done asked under a builder's timeout 170 is cut with no output and no 'the hand-in goes on' line, so the builder asks again (trial 14, 500 T22, 2026-12-21: the first run printed nothing, the second handed in at once; 500 T04's and T09's reports met the same, T09's left unfiled): the hand-in follows itself from ask to ask as builder-checks does after 500 T25, or prints its goes-on line before any step a timeout can cut
      research: rendering
- [ ] T33 [kind: local/tooling] [procedure: process-decision-conversion] conversion trial 15: `FEATURE_FILED_WITH_GM_APPROVAL` (the GM, 2026-12-21: no most trials, one at a time with the fixes in between, until three in a row need no fix to the conversion process; then he is asked about the rollout; the trials and their fixes before all other work): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was (waits: T31, T32 land)
      research: rendering
- [ ] T34 [kind: local/tooling] rust/gate/crates/plan/src/plan/checklist.rs body() and answer(): a filing checklist's last item runs past its part's end into the next plan part, whose head is an HTML comment such as '<!-- plan-archive: T58 to T58 moved ... -->', so make decide reads its T58 as what is left and refuses 'files what is left as T58, T58, no open task'; NEXT_HEAD and NEXT_ITEM end an answer at a heading or item alone; fix: end it at a part's boundary or an HTML comment line too, with a case; seen 2026-12-21 by 495 T55, which put its checklist above its Approach heading to pass
      research: rendering
- [ ] T35 [kind: local/tooling] the conversion trials' recurring faults fixed at their causes (the GM, 2026-12-21, RN-229: 'fixing causes rather than symptoms should be, in general, how we fix things'): procedure-close's scope refusal, fixed one input at a time eight times (490 T56, T79; 500 T21; 495 T50, T60, T66, T71, T80); a comment-only change compiled as code, four times (490 T67, T90, T95; 497 T85); the fix-round brief's has-no-task error, twice (490 T65, T72; 500 T16, T19) - for each, the cause named, every site sharing it found and fixed, and one test per class over its known inputs (the measure-reader's trial table, 2026-12-21)
      research: rendering
