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
- [ ] T185 the tier review of batch lane-190: finding f248 (edge, on ce0788ef83, 468 T184; carried, not fixed in place, 468 T165) - offer::Seen compares only the top pick against the one offered as the wait started, so a wait armed after the pool-idle Stop's standing escape (POOL_IDLE_OK) let the session stop with pick X standing never wakes when a task ranked below X becomes offerable (its waits met, or newly filed): the pick stays X, and the task line asks for a wake whenever builder-next would offer a task whatever kept it from offering before. Fix: record the pick plus `Idle::next` (what the standing escape already compares) at the wait's start, and start the grace clock for any name that appears in pick-or-next that was not there at the start; add a test where X stands from the start and Y appears below it.
      research: rendering
- [ ] T186 [bugfix] builder-next offers a task whose line is not yet on develop, and builder-brief starts its tree at develop without it (start-base develop): 2026-12-05 12:40Z 468 T184 and 463 T163 (filed by make file-staged, on staging not develop) were offered and briefed into b1/b2 at develop 830279cbed lacking their lines, released and re-briefed by hand at 12:37Z; again 13:2xZ 463 T164 (written by T033's hand-in 0adcdaa3ff, not yet on develop) offered. builder-next reads the coordinator clone's tasks.md, the tree starts at develop. Fix: builder-next offers (and builder-brief briefs) a task only when the start-base holds its line, naming the wait (on staging / on a hand-in) otherwise; the part of 468 T184's line its build did not take
      research: rendering
- [ ] T187 the tier review of batch lane-193: finding f249 (edge, on b633f57de9, 468 T185; carried, not fixed in place, 468 T165) - `named` takes a repair pick's decorated `Idle::tasks` ("<name> (repair <id>), a FRESH builder") while `Idle::next` carries `w.work.name()`, so a repair offered at the wait's start that moves between pick and next reads as a new name and wakes the wait, against the task line's "not there at the start" and the commit's own claim that a reorder wakes nothing. Fix: compare one name form (take the pick's `work.name()` for a repair, or strip the decoration in `named`) and add a test with a repair moving from next to pick.
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
