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

- [ ] T151 [bugfix] the lane's fix-ups introduce most of what the tier review carries: of 20 carried findings filed since 2026-12-03 02:00Z, 15 were defects a fix-up itself introduced (scratchpad filed-closed-by-round.md and filed-list.txt; the GM's filed-per-closed bar, 1 per 2, missed in every round: 0.87 overall, 0.60 counting only defects and split halves). Read those 15 findings and their fix-up commits first: say for each why the fix-up's own checks did not catch it (a check the fix-up brief does not run that a builder's does, a check that cannot see it, or a judgment only a review makes); then close the gap the most of them share - the fix-up runs the builder's checks over the crates it changed before it commits, or its brief carries the reviewed finding's acceptance test - red-first on one of the 15 replayed; report the count it would have caught
      research: rendering
- [ ] T152 [bugfix] trivial findings still become tasks of their own: 14 of 103 filed since 2026-12-03 02:00Z were lint, wording, doc or test nits (468 T96, T101, T102, T112, T113, T125, T128, T135, T149, 470 T94, T96, 472 T36, T38, 474 T51; scratchpad defect-severity.md), each costing a brief, a builder launch, a hand-in and a lane batch for a one-line change. The GM, 2026-12-04: a defect counts 'only if defect means a real defect and not a lint error we're trivially fixing which shouldn't even be its own task'. Find where each was filed (the tier review's carry, a builder's task-add, the coordinator) and route a trivial one into the fix-up or the filer's own commit instead: the tier review's carry folds lint/wording/doc findings into its fix-up (468 T91's class), and task-add refuses a title its words class as trivial unless TRIVIAL_TASK_OK names why it cannot be done in place; red-first on two of the 14
      research: rendering
- [ ] T153 [bugfix] one repair got two builders in one tree (r213, 2026-12-04): the take-main conflict was filed 13:06:29Z; the pool-idle Stop guard told the coordinator 'main r213 (repair r213), a FRESH builder is READY ... Hand it out before this turn ends: make builder-brief T=r213 F=main KIND=fix REPAIR=r213'; the coordinator watched lane.jsonl 100 s, saw no dispatch and briefed it into b2; the runner then dispatched r213 headless at 13:12:05Z into the same tree b2 (pid 3010477; its log agents/take-main-0eb5bd0af0-r213-2026-12-04T131205Z.log), 5 min 36 s after filing. Both resolved the same conflict (the session's builder stood down; report main-r213-session-builder.md). The second time (r197/r198 on 12-03). Fix all three: (1) the pool-idle guard names no repair the runner will start itself at lane-dispatch=runner (468 T98, T150) - it says the runner owns it and when; (2) make builder-brief refuses a repair the runner owns or has dispatched (escape REPAIR_HAND_OK); (3) the runner's dispatch refuses a repair whose tree is already held by a hand brief. Also: make task-add F=main is refused (no specs/main*), so a repair builder cannot file what it finds - name the feature to use in that refusal
      research: rendering
- [ ] T154 [bugfix] a fix-up's commit message that says 'closes <feature> T<n>' ticks nothing: lane-125's fix-up 48c4a2da2d wrote 'closes 472 T36's warning', T36 stayed open on staging and develop until the tier review's f182 (468 T112) asked it by hand; the fix-up hand-in (rust/gate/crates/land/src/land/hand_in/fixup.rs) neither ticks the named task nor refuses the claim - found by 468 T151 (1 of the 12 fix-up-own findings)
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
