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

- [ ] T78 the lane's runner cannot dispatch an agent, so the tier-cycle review and the fix-up brief (with its head start) still wake the coordinator (468 T77's gap): a headless claude -p --agent tier-cycle the runner starts in the clone is read by every hook as the coordinator - clone_sync_hooks.rs:680 takes the lane's unread owed lines (lane_wake::take_unread) at its first prompt, hiding them from the session, and pool_idle_hooks.rs holds its Stop (free tree, owed dispatch, heartbeat) as no agent_id passes; give a runner-started session an identity those hooks read (an env marker beside agent_id), mark its owed line moved so lane-wait passes it over and lane_wake/owed.rs counts it dispatched, wake only where the session ends without the reply recorded; rust/gate/crates/lane/src/moves.rs, runner/run/snapshot/review.rs (owed, check_owed), runner/run/fixup.rs (owed)
      research: rendering
- [ ] T79 rustc crate tests red under load, not slot.rs: ceiling.rs:66 (2 of 39 crate runs under make under-load COPIES=4 BURNERS=8, load peak 111-115), ceiling.rs:82 (1 of 39), cover.rs:464 (2 of 39) - rust/gate/crates/rustc/src/rustc/tests/{ceiling,cover}.rs; logs /tmp/l7r-under-load-2026-12-02T132515670Z-2595165 and -133225611Z-3077822 (found by 468 T73 r146)
      research: rendering
- [ ] T80 468 T79's fix of rust/gate/crates/rustc alive.rs:58 only widens its timing margin (100 ms to 5 s) and leaves the race: remove it (wait on the event the test means, not a clock), as T79 did for ceiling.rs, cover.rs, drain.rs and under_load.rs
      research: rendering
- [ ] T81 the lane's runner still wakes the coordinator for a red batch's fix-up brief (with its head start), and its runner-started tier-cycle agent is unmeasured live (468 T78's gap): T78 built the tier-cycle dispatch behind the lane-dispatch knob, default session; to do - one batch's trial at make tiers SET=lane-dispatch=runner, reading whether make ledger-owed SUBJECT= finds the headless agent's spec-fidelity dispatch in its own transcript and whether any hook beyond clone-sync's prompt and pool-idle's Stop (coordinator_hooks, builder_brief_hooks, agent guards) reads an L7R_LANE_AGENT session as the coordinator; then the fix-up's builder brief from the runner (runner/run/fixup.rs owed, a headless builder on a pool tree, its report read by no session); rust/gate/crates/lane/src/dispatch.rs, rust/guard/shared/src/lane_wake/agent.rs
      research: rendering
- [ ] T82 [blocking] carry lane-100's fix-up r150 (bf072f65f5, refs/l7r/done/468-T79) onto staging and finish it: lane-100 superseded mid-run (2026-12-02), nothing tested; make carry conflicted in rust/gate/crates/rustc tests (468 T79's load fixes on staging - keep staging's side); r150 mended f150, f151, f152 (narrowed T78's line, the fix-up brief left to T81) and rust/gate's two clippy errors in the task crate; not run: lint over the other 32 crates, coverage; run all to green
      research: rendering
