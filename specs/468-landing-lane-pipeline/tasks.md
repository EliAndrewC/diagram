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

- [ ] T87 the lane-dispatch=runner knob's live trial and the runner's headless fix-up builder (468 T81's rest): T81 made the coordinator-only hooks (coordinator, wake-calls, escalation, the idle check) pass an L7R_LANE_AGENT session and read make ledger-owed SUBJECT= from the code (the pass's transcript sits under the headless session's own id, which CLAUDE_CODE_SESSION_ID names in its env, so it should be found - unrun); to do - the session's one batch at make tiers SET=lane-dispatch=runner, reading check-passes.jsonl and the ledger row the headless tier-cycle writes, and any hook that still holds it; then the fix-up's builder brief from the runner (runner/run/fixup.rs owed: make builder-brief KIND=fixup REPAIR=r<n> run by the runner, a headless builder on the pool tree - whose builder hooks key on agent_id and so would not know it as a builder - its report read by no session); rust/gate/crates/lane/src/dispatch.rs, rust/gate/crates/lane/src/runner/run/fixup.rs
      research: rendering
- [ ] T89 [blocking] Carry lane-115's fix-up r165 (6858bd0be1, kept at refs/l7r/fixup-ended/lane-115; its carry stopped in conflict on rust/gate/crates/measure/src/measure/holders/tests.rs and specs/470-builder-throughput/tasks.md) onto staging: it fixes the lint red in all 34 crates on develop, staging and main (builder_queue.rs Entry over clippy's 3-bool bar from 470 T72's session field) and review finding f167 (bisect charges a repair that did not apply); resolve both conflicts keeping develop's later edits
      research: rendering
