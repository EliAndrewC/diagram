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

- [ ] T279 the tier review of batch lane-233: finding f303 (edge, on 88b214eb14, 468 T277; carried, not fixed in place, 468 T165) - `fixup_prewarm::read_log` ignores the "<crate> - its coverage build ran past N s (L7R_PREWARM_HUNG) and was killed" line (`prewarm.rs` line 499, `Job::Cover`). A killed coverage build is then not counted as failed: with a stop line it is counted nowhere, and without one the subtraction counts it as left and reports "no end line" instead of "all done". Fix: count a killed coverage build as failed (or as killed), with a fixture line in tests.rs.
      research: rendering
- [ ] T280 the tier review of batch lane-233: finding f304 (edge, on b9ad4a11a0, 468 T278; carried, not fixed in place, 468 T165) - `on_develop` sends the carry through `tick_held_by`, whose race retry (`main_moved`) only checks origin's main. A lost swap of develop (a filing moved it meanwhile) is therefore never retried on develop's new tip, and the refusal reads "the ticks of ... did not reach main: develop was moved meanwhile". The tick is handed to the session, the outcome T278 removes, under a message that names the wrong branch. Fix: on the develop side, retry on develop's new tip (bounded like `RACE_TRIES`) and word the refusal "did not reach develop".
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
