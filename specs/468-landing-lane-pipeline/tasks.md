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

- [x] T67 rust/gate/crates/measure coverage red on staging e588d14e2f (found by 468 T66, lint mended there): lines no test reaches - measure/regressions/tests.rs:137, sampler/report.rs:388, sampler/report/beside.rs:142, sampler/report/tests.rs:272, task_time/book/capped.rs:53 and :97 (471 T09, T15, T18 code); make crate-checks CRATE=rust/gate/crates/measure Withdrawn 2026-12-02: covered by r135 (ca62c6ec46): capped.rs lines 53 and 97
      research: rendering
- [ ] T68 [blocking] finish the open units r135 left (lane-87 superseded mid-work, 2026-12-02; carried as 13281d02d2): re-run lint, coverage and format on rust/gate/crates/land, rust/gate/crates/arbiter, rust/gate, rust/guard/shared, rust/guard and rust/gate/crates/core, which r135 never re-ran after it switched to 468 T66's hunks, and mend what is red - they are the reds every batch's gate will hit next
      research: rendering
- [ ] T69 [bugfix] the lane's 'on main by another route' tick step drops its ticks when its push loses a race (2026-12-02, after the direct push 4e986e34b5: 470 T34 T37, 471 T07 T08 T09 T20 T22 and 472 T23 untickked, git's 'Note about fast-forwards' hint) and hands them to the session as 8 make tick calls; on a rejected push it should fetch, re-apply the ticks on the new main and push again (bounded retries), naming the race only if they all fail
      research: rendering
- [ ] T70 [bugfix] a carry re-adds a withdrawn task's box and plan stub (2026-12-02: 468 T67, withdrawn in the clone after r135's report, came back on staging when a carry's tasks.md side was taken; 470 T35's builder restored the withdrawal by hand): make carry and builder-done should keep a box withdrawn on either side withdrawn, never resurrect it from the other side's older copy
      research: rendering
- [ ] T71 [blocking] finish the open units r136 left (lane-88 superseded mid-work, 2026-12-02; carried as 4aa75f4ea8): task builder_queue.rs coverage (not started), the measure sampler coverage at report.rs:388, beside.rs:142 and tests.rs:272 (mended, unconfirmed), and a lint and coverage re-run of land, lane, task, arbiter, core, rust/guard and rust/guard/shared, guard plan.rs's coverage among them
      research: rendering
