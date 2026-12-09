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

- [ ] T282 the lane's attribution (rust/gate/crates/lane/src/attribute.rs) reads make done's preflight refusal - its 'GATE FAILED: preflight' and each 'md-size: <file> is N bytes' line - as a unit '<file> md-size': a change whose delta holds the file is named, and a file no change holds stops the lane as a row naming no change with the true md-size row; today that red is journaled red:[] and runner/run.rs halves it into cuts that separate in-batch fixes (lane-370 attempt 3 ran T283 without T285's citation and 477's plan review, ask:lane-370-stuck-on-rows-naming-no-change, its tooling_fix, 19 min)
      research: rendering
- [ ] T284 the lane's attribution (rust/gate/crates/lane/src/attribute.rs, 468 T282) routes a preflight md-size red on a file several changes of the batch hold to every one of them as a refusal (461 T109's several-change row rule) - each builder handed back the same growth of a shared file (a feature's plan.md) whose route is its roll-over; decide whether a file several changes hold is the session's stop, as a file no change holds is
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
