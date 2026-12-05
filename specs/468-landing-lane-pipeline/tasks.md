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

- [ ] T178 the tier review of batch lane-177: finding f244 (edge, on 68ee5fa894, 468 T173; carried, not fixed in place, 468 T165) - The task line asks for "the task's done-ref or task-branch commit and its hand-in state". Decision 4 stores a count of lane-log lines naming the commit instead (`lane_log::mentioned`). That count also changes on events that do not change the hand-in's state. `lane_log::state_of` holds a batch in one state across its `run` and `push` lines, and every run's or push's `set` names the commit again. So a task set aside by a `SCHED_OK` such as "waits on its hand-in's batch" is named again at the Stop after each run and push of that same batch. The task line calls a move only a landing, an ejection or a carry, and T163's memory exists to stop exactly this repeated nudging. Fix: store the hand-in's `lane_log::HandInState`, read once per call through `states`/`Mentions` as `make lane` already does, in place of the mention count. If a raw log read is kept for cost, count only lines that change that state (`batch`, `eject`, `landed`, `carry`). Add to the test a second `run` line over the same commit, with the task still held afterwards.
      research: rendering
- [ ] T191 [bugfix] the last started kill programs and an unguarded kill(2): rust/guard/src/guards/idle_tests_hooks.rs:363 and :379-382 still start /bin/kill (unstartable at pids.max 2,048, and procps reads pid 4294967295 as -1, every process - killed the container twice 2026-12-05 14:04Z/14:08Z under 468 T189's red run); rust/gate/crates/lane/src/dispatch/builder.rs signal() (468 T188) sends to any i32, so a pid 1 or 0 handed to stop() or kill_group would be kill(-1)/kill(0) - hold targets to pid > 1 as T189's kill_targets/term_target do
      research: rendering
- [ ] T196 [bugfix] make builder-done's lost-work notice names another task's branch tip that is a take-main merge as NEVER REACHED STAGING (lost work): on 2026-12-05 470 T125's hand-in printed it for task/463-T035+T190 01670440b3 ('take main: origin/main fd9f5c43d4 merged into develop'), whose own hand-in 992e0eccd2 reached staging 1 minute later; hold the notice to a branch whose builder is released and whose tip carries change not reachable from staging (a take-main merge's content reaches staging through the hand-in)
      research: rendering
- [ ] T197 [bugfix] rust/gate/crates/task/src/builder_done.rs:72 TRAILER hardcodes 'Co-Authored-By: Claude Fable 5.2' on every hand-in, but builders inherit the session's model (Opus 5.5 today, 2026-12-05, 470 T125's report): write the trailer from the model the session runs (its attribution line, or an env the session sets), never a constant
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
