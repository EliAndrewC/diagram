# Tasks - feature 468, the landing, lane and tier pipeline: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 9 boxes, stalls, ejections, conflicts between side-by-side tasks, what each tier catches, renumbered T01 to T09 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 468 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `468 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T80 468 T79's fix of rust/gate/crates/rustc alive.rs:58 only widens its timing margin (100 ms to 5 s) and leaves the race: remove it (wait on the event the test means, not a clock), as T79 did for ceiling.rs, cover.rs, drain.rs and under_load.rs
      research: rendering
- [ ] T81 the lane's runner still wakes the coordinator for a red batch's fix-up brief (with its head start), and its runner-started tier-cycle agent is unmeasured live (468 T78's gap): T78 built the tier-cycle dispatch behind the lane-dispatch knob, default session; to do - one batch's trial at make tiers SET=lane-dispatch=runner, reading whether make ledger-owed SUBJECT= finds the headless agent's spec-fidelity dispatch in its own transcript and whether any hook beyond clone-sync's prompt and pool-idle's Stop (coordinator_hooks, builder_brief_hooks, agent guards) reads an L7R_LANE_AGENT session as the coordinator; then the fix-up's builder brief from the runner (runner/run/fixup.rs owed, a headless builder on a pool tree, its report read by no session); rust/gate/crates/lane/src/dispatch.rs, rust/guard/shared/src/lane_wake/agent.rs
      research: rendering
- [ ] T84 [bugfix] A fix-up's leftover coverage reds are filed against its own base, not develop's tip: lane-73's r113 (base without r112's 6edb180b7a) filed 467 T46 for runner.rs lines r112 had already covered, and a builder spent a handout finding that (2026-12-02; 463 T137 and 469 T06 went the same way the same day). Before filing a leftover, re-measure its red at develop's tip (the units the lane names) and file only those still red, with a test of the r112/r113 shape
      research: rendering
- [ ] T85 [blocking] Round arbiter, ask:lane-110-tier-state-2 (2026-12-02, process fault): tier_review::standing() counts f159 as uncleared when its change b39ca344c8 is held out of the candidate rather than ejected, though the runner's spent() already does, so the plan gate refuses lane-110 (tier-review-red) at every attempt; make standing() read the latest snapshot's held changes as spent() does, and make tier-review DO=fixed refuse a commit a cut voided (the 19:04 cut voided fix-up 21eb81e731, yet the 19:07 DO=fixed printed 'answered: f159'); a test of each; then make lane-start resumes lane-110 with no PLAN_REVIEW_OK
      research: rendering
- [ ] T86 [blocking] Carry lane-110's fix-up r158 (21eb81e731, kept at refs/l7r/fixup-ended/lane-110, dropped when a run of the batch held its base out) onto staging: its standing.rs line-200 coverage helper and test; its BINARY change is superseded by 467 T58 (8865fd3fc7, on develop), so keep T58's pattern and drop r158's duplicate f159 test lines
      research: rendering
