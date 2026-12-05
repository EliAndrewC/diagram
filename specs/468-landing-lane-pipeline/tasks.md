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
- [ ] T183 the tier review of batch lane-184: finding f247 (edge, on d925bdafc2, 468 T182; carried, not fixed in place, 468 T165) - A record that re-records a batch whose earlier record was killed holds that batch's lock, so the killed carry's open mark (e.g. f1) reads live, and its finding counts as answered with no task while the new record runs. `stranded_lines` skips the batch it records (`*b != own`), so that record never writes f1's `uncarried` line either. Fix: in `record_carrying`, the log is read after the lock is taken and before its own marks are written, so every open carry of its own batch in that log belongs to a dead record. Write `uncarried` for those too (treat `own` as dead instead of excluding it), and add a test: kill a carrying record of 464-1, record 464-1 again, and read f1 red during the second record and after it.
      research: rendering
- [ ] T184 [bugfix] the coordinator stalled 2.5 hours again with nothing waking it (2026-12-05 10:03Z to 12:33Z; found by the GM: 'I don't see any messages from the past 2 and a half hours'). At 10:03Z lane-183 landed 463 T161 and T162, the last waits of 463 T159 - a task line marked THE SESSION'S OWN RUN, never a builder's - and lane-184/185 landed after; the session's one background make lane-wait (alive since ~07:20Z) did not return: its idle wake (470 T114) fires only when a handout refusal it saw standing (pool-base-refused.json) clears, and here no refusal stood - the tasks waited on landings ((waits: ...) lines), and new work (463 T159's waits met; 468 T183, carried by lane-184's review at 10:29Z) appeared on main with the pool idle, which is no wake condition. By 12:33Z builder-next offered 468 T184's pick plus 463 T159 and T163. Fix: lane-wait returns once whenever builder-next would offer a task (or a session's own run's waits are all met) while no builder is in flight, whatever kept it from offering before; red-first on this exact sequence
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
