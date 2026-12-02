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

- [ ] T73 the lane applies cargo clippy --fix's machine fixes before it asks a fix-up builder for lint (proposed in 464 T145; escalation-check 2026-12-02 against the GM's 462 request.md lines 93 and 108): every develop-to-main batch from lane-84 to lane-91 went red on lint at attempt 1 (rust/gate and its crates), each costing one fix-up builder of 30 to 75 minutes, the window five of them were superseded in; the lane already reports lint first, so the remaining cost is the builder - let the tier or the batch's gate run clippy --fix (and cargo fmt) on the batch's crates, commit the result as the fix-up's head start, and ask a builder only for what is left
      research: rendering
- [ ] T77 the lane wakes the coordinating session for its routine moves (2026-12-02: 198 task-notification wakes at 8.6-10.1 coordinator calls each; reviewer notes' fiftieth entry): let the lane runner make the routine moves itself - dispatch the tier-cycle review a batch owes, brief the fix-up a batch owes (with its head start), close a repair moot when its batch ends and its commit is carried - and wake the session only for a decision (an arbiter ruling, a conflicting carry, a GM question); each move logged where make task-time counts it
      research: rendering
- [ ] T78 the lane's runner cannot dispatch an agent, so the tier-cycle review and the fix-up brief (with its head start) still wake the coordinator (468 T77's gap): a headless claude -p --agent tier-cycle the runner starts in the clone is read by every hook as the coordinator - clone_sync_hooks.rs:680 takes the lane's unread owed lines (lane_wake::take_unread) at its first prompt, hiding them from the session, and pool_idle_hooks.rs holds its Stop (free tree, owed dispatch, heartbeat) as no agent_id passes; give a runner-started session an identity those hooks read (an env marker beside agent_id), mark its owed line moved so lane-wait passes it over and lane_wake/owed.rs counts it dispatched, wake only where the session ends without the reply recorded; rust/gate/crates/lane/src/moves.rs, runner/run/snapshot/review.rs (owed, check_owed), runner/run/fixup.rs (owed)
      research: rendering
