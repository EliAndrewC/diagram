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
- [ ] T90 [bugfix] a queue line's waits=GM holds a task while no GM question is open: 468 T87 sat held from 2026-12-02T22:18Z to 12-03T02:10Z (~4 h) on a waits=GM the coordinator wrote for a lane condition (a clean batch after r164), not a question - the GM asked for it as a priority. make queue-add / make queue and the pool-idle Stop guard (shared::builder_queue) should refuse or flag waits=GM unless an open row of make gm-review names the task (the gm-question id on the line), and say how long each waits= line has held; a lane condition gets its own waits= word with a trigger the tool checks
      research: rendering
- [ ] T91 the lane's own agent fixes a batch's small findings instead of filing them (the GM 2026-12-03: 'if we discover simple things which need to be fixed, like linting or some minor comment tweak or something at the develop -> main stage, why can't the tooling spawn an agent to do it without filing a task?'): with T87's headless fix-up builder, a tier review's minor findings (wording, a comment, a doc line) and a one-pass gate red (lint, fmt, a coverage line) go into the batch's ONE fix-up commit the runner's agent makes - make lint-fix first - and only what one pass cannot fix is filed (make task-add), each filing naming why; the fix-up brief (scripts/container/builder/fixup.md) and tier-cycle's record step say so; the same for the correctness tier's (staging->develop) repairs - the tier's runner starts the headless builder on a bisect repair's brief line as the lane's does on a fix-up (the GM 2026-12-03: 'Should that also apply for the staging -> develop promotion too?')
      research: rendering
