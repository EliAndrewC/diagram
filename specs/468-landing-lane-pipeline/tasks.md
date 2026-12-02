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

- [ ] T51 [bugfix] a repair's handout refuses on a carry conflict and hands out no tree (2026-12-02, r116 for 463 T069: 84436a31e3 onto staging's tip conflicted in specs/463-develop-branch-layout/plan.md, tasks.md - both resolvable by their rules - and tests/hooks/test-sync-with-main.sh after 469 T11), so make builder-brief REPAIR= cannot brief the repair at all; the session briefed T069 as a plain task with SCHED_OK and the builder cherry-picks by hand - the handout resolves what its rules cover and hands the tree out with the rest unmerged and named, as make builder-done's resume does
      research: rendering
- [ ] T53 [bugfix] the rest of T52's line, left by its narrow fix (2026-12-01): make repair-moot reads only origin/main (rust/gate/crates/lane/src/moot.rs, MAIN), so a repair whose change is re-applied on staging alone stays open until develop reaches main; and make builder-next still offers a repair whose handout's apply is empty (rust/guard/shared/src/builder_queue/repairs.rs) - it should pass it over naming make repair-moot. No live case after r117 closes; the next one needs SCHED_OK on every handout again
      research: rendering
- [ ] T62 [bugfix] a superseded batch's fix-up repair stays live after its commit is carried: r124 (lane-78, superseded; 02c17b77dc carried by 463 T125 as d843609b5f, ticked 18013cc957) still names refs/l7r/done/463-T115 and 468-T55, and make repair-moot refuses it ('a batch's fix-up - its hand-in answers it, or make lane-end ends its batch') though lane-78 already ended superseded; a carry of a fix-up commit (make carry) should close its repair, and repair-moot should accept a fix-up whose batch has ended
      research: rendering
- [ ] T65 [blocking] carry lane-85's fix-up r131 (f09a605966, kept at refs/l7r/fixup-ended/lane-85) onto staging: lane-85 ended unlanded (a claims row on main's docs/building-programs.md, not the batch's), and make carry stopped on conflicts in rust/gate/crates/lane/src/moot.rs, moot/tests.rs (468 T62's repair-moot changes on staging) and docs/process-decisions.md; it carries the lane/gate/guard lint, arbiter/land/lane coverage and f134-f136; take r129's arbiter hunks as already on staging (468 T64)
      research: rendering
