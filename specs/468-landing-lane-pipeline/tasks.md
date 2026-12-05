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

- [ ] T200 ONE repair builder for promotion's ejections (the GM, 2026-12-05: 'I actually would like you to make this change now'; docs/process-decisions.md 'One repair builder for promotion's ejected commits'): today each commit promotion ejects is its own repair entry and builder (rust/gate/crates/lane/src/dispatch/builder/tier.rs; snapshot/red.rs); instead, while a promotion repair is open and its builder running, a further ejection (the same snapshot's re-check, or a later snapshot's) JOINS that repair - appended to its units as validation's fix-up takes late units (runner/run/fixup/late.rs), the builder told by the same route - and the builder hands in one commit per ejected task (make builder-done T= with each task, or ALSO=); a repair whose builder already handed in is closed and a new one opens; the duplicate rule (468 T141) stays; red-first on a snapshot ejecting two unrelated commits: one repair entry, one builder, two hand-ins
      research: rendering
- [ ] T201 Tell the running repair builder of a late join (468 T200's rest): a promotion ejection that joins an open repair whose runner builder still runs now rides that builder's owed line (rust/gate/crates/lane/src/dispatch/builder/tier.rs, live_builder) and the joined task waits for a fresh builder after it hands in; restart it on the entry as it now stands as validation's fix-up does (dispatch/builder.rs appended/stop/owe_with) - its pool tree's hold extended to the joined task (task crate builder_brief.rs holder_of refuses a grown bundle today) and the joined change applied into the dirty tree (staged_pick)
      research: rendering
- [ ] T202 One hand-in per task from one repair builder (468 T200's rest): a joined promotion repair is now answered task by task (rust/guard/shared/src/builder_queue/repairs.rs, unanswered), but make builder-done releases the tree at its first hand-in, so one builder briefed T=T1,T2 hands both in one commit; let builder-done hand in a subset of a repair's tasks and keep the tree for the rest (rust/gate/crates/task/src/builder_done.rs)
      research: rendering
- [ ] T203 validation's re-run after a fix-up is PARTIAL (the GM, 2026-12-05, docs/process-decisions.md 'Validation re-runs only what the fix-up touched'): today the batch's next attempt after its fix-up re-runs the whole gate (land-tier-checks full; runner/run/fixup.rs, the attempt carried again, make land); instead the attempt after the fix-up's commit runs the gate's checks only over what that commit touched - the crates it changes and their reverse dependents (the rust-changed reading), the lint and format of the files it changes, the hook suites its paths select (the hooks-changed reading), spec-lint and the push checks over its delta - and keeps the first attempt's green results for the rest, a red the first attempt showed and the fix-up did not touch still red; main moved meanwhile reruns whole; a land-tier-checks value naming it ('full', 'fixup-partial') so it is one knob; red-first on a batch whose fix-up touches one crate: the re-run runs that crate's checks alone; the time saved measured on the next fix-up batches
      research: rendering
- [ ] T204 the tier review of batch lane-213: finding f259 (edge, on 920331aba5, 468 T200; carried, not fixed in place, 468 T165) - `tier.rs` `owe`'s ride copies the live builder's `pid` onto the joined line, but `alive()` checks it against the marker made from the joined line's own `id`, so `running()` reads a live builder as ended and `wake` alerts the session while it still runs; fix: keep the builder's own marker (`AGENT`) on the riding line and have `alive()` read it - already done by ca20cfe436 (468 T201), so the carried task can be closed against that commit.
      research: rendering
- [ ] T205 Measure 468 T203's partial re-run on the first fix-up batches at land-tier-checks fixup-partial (after make tiers SET=land-tier-checks=fixup-partial): for each, the attempt after the fix-up's wall minutes, its 'kept across fix-up' lines (rust-checks and hooks-test) and guard suites run, against the fix-up attempts before it (lane-196-1: 7.9 min, 0 kept, 36 suites run, cover over 5 crates for a one-file fix of rust/gate/crates/measure); and whether the next landing's gate went red in a kept crate or suite (dev/audits/land-tier-checks.md)
      research: rendering
- [ ] T206 [bugfix] a batch's fix-up builder starts only when the whole gate ends, not at its first one-pass red: lane-213 (2026-12-05) - static red on lint at 18:33:08 (its fixup owed), the builder r254 dispatched 18:39:19 once hooks-test and the rest ended, 6.2 min lost; over the day 23 fix-ups waited a median 11.1 min fixup-to-fixed (341 min, a measure-reader over lane.jsonl and l7r-events Phase lines, scratchpad p1.py); start the fix-up builder at the owed line, the gate's later reds joining it as the review's late reply already does (468 T30)
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
