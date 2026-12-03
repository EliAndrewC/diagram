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

- [ ] T95 the lane-dispatch=runner knob's live trial readings, split from T87 (its tier review f170, batch lane-120): T87's hand-in built the runner's headless fix-up builder only; owed - on the session's one batch at make tiers SET=lane-dispatch=runner (set 2026-12-03, lane-120's tier review the runner's dispatch), read check-passes.jsonl and the ledger row the headless tier-cycle writes (make ledger-owed SUBJECT=, the pass's transcript under the headless session's CLAUDE_CODE_SESSION_ID), and name any hook that still holds it; record the readings in the plan; rust/gate/crates/lane/src/dispatch.rs, .git/l7r-lane/check-passes.jsonl - the session's, read in the GM's verification run (owed #132 phase 3)
      research: rendering
- [ ] T125 the tier review of batch lane-128: the fix-up 00fae0fc49's own finding f191 (scope, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - Decision 3 says `moved::tests::under_the_staged_tiers_the_ask_follows_develop_not_the_lane_tree` failed in one of three coverage runs, and leaves it "not filed". No `specs/*/tasks.md` names that test (checked with `grep -rn` over the task files), so a known intermittently red test has no record anywhere. The fix: file a task to find out why it is flaky and fix it, quoting this one failure in three runs. The fix-up's other changes are equivalent rewrites with no change in behavior. These are the `Taken` enum, the `titled` helper in `task_add.rs`, the `if let` in `review.rs`, and `own.rs` moving from writing to git's stdin to `-m` with `merge-file` writing in place and then `hash-object -w`. Their new edge tests check what they claim.
      research: rendering
- [ ] T133 promote dev/measurements/2026-12-03/468-t116-owed-after/replay.py (a session transcript's hook-output firings and bytes per window: UserPromptSubmit notes, Stop holds) to a measure subcommand in rust/gate/crates/measure/ with a make target - the hand-in flagged it as the same shape as 2026-11-26/builder-brief-replay/t334-replay.py (461 T211)
      research: rendering
- [ ] T134 the after-figure of 468 T130 (pool-idle's standing over a freed tree with the same next picks, on main since 2026-12-03 13:12Z): Stop blocks over the coordinator session's next 3 h with dev/measurements/2026-12-03/468-t115-hook-cost-after/measure.py - 5 of T107's 12 after-window blocks (10:58Z-13:20Z) re-held a pick the session had passed over by POOL_IDLE_OK because a tree was freed since; T130's case, not measurable in its 3 minutes on main (found by 468 T115)
      research: rendering
- [ ] T138 find why rust/gate/crates/lane/src/runner/check/moved/tests.rs's moved::tests::under_the_staged_tiers_the_ask_follows_develop_not_the_lane_tree is intermittently red and fix it: the fix-up 00fae0fc49's Decision 3 saw it fail in one of three coverage runs (left unfiled there; filed by T125 from the tier review of lane-128's finding f191) - reproduce by running the test in a loop, alone and under the coverage run, and name the race or shared state before the fix
      research: rendering
- [ ] T139 the headless tier-cycle (lane-dispatch=runner) still leaves its writes uncommitted or the clone behind staging when the session holds uncommitted edits in the coordinator tree: 3 of 15 passes lane-129..144 on 2026-12-03 - lane-137 (12:45Z) and lane-144 (15:22Z) left /diagram/.worktrees/coordinator at its old HEAD, its checkout blocked by the session's specs/470-builder-throughput/plan.md and tasks.md; lane-143's check (15:15Z) exited DO=fixed 1 with f201/f202 (470 T88, T89) written uncommitted, filed by hand with make file-staged - the hand step 468 T117 removed for a clean tree; read from /diagram/.git/l7r-lane/agents/lane-1{37,43,44}-*.log; rust/gate/crates/lane/src/dispatch.rs, the tier-review DO=fixed/record filing step
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
