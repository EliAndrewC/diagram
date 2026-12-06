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

- [ ] T257 Measure 468 T254's coverage pre-warm once it is on main and 3 or more fix-ups have run after it: how many coverage builds each fix-up's pre-warm warmed (the pool log's prewarm lines, --cover named by 468 T255, and prewarm-<repair>.log), against 0 of 2 before (468 T235, dev/measurements/2026-12-06/468-t235-*), and the fix-up builder's coverage minutes against T220's figures
      research: rendering
- [ ] T275 [blocking] [bugfix] make lane-wait never returns when the lane drains: on 2026-12-06 lane-228, lane-229 and lane-230 landed by 08:55Z, both queues emptied with no builder in flight and no pick, and the coordinator's lane-wait (l7r-gate lane wait, started 08:20Z) was still waiting at 13:19Z, 4.4 h with nothing owed, so the session never woke to report or move on; return (and print one line) when the lane goes idle - staging, develop and both queues landed, no builder or repair in flight, builder-next offering nothing - as an event the session owes, and on each batch landed; red-first with a drained lane
      research: rendering
- [ ] T276 A fix-up's coverage pre-warm asks only the FIRST red crate first (rust/gate/crates/rustc/src/rustc/prewarm.rs --cover, from the repair entry, whose lane fixup line's units keep the first red alone): r274 named rust/gate/crates/lane while rust/guard and rust/guard/shared were red too, r277 named lane while rust/gate/crates/measure and rust/guard were red; both cost 0 on 2026-12-06 (the queue reached them 5.7-13.2 min after handout, the leads were 21.7 and 23.6 min) but at 468 T235's median lead of 7.8 min measure's coverage build (54 s, reached at 13.2 min) would be left to the builder; read the full red set (the brief's RED line, or the batch's gate reds that make fixup-reruns reads) - dev/measurements/2026-12-06/468-t257-cover-prewarm/results.md
      research: rendering
- [ ] T277 The fix-up pre-warm reading as a measure subcommand (rust/gate/crates/measure/): each fix-up's pre-warm from the pool log's prewarm line (--cover, its log) and prewarm-<repair>.log - coverage builds moved, warmed, left at the ceiling or a moved tree, the red crates asked first and when each of the builder's crates was warm - beside make fixup-builders' cover-build and cover-run; read by hand twice (468 T235, T257) with dev/measurements/2026-12-05/468-t235-fixup-cover-prewarm/fixups.sh and first_run.sh plus cat of each log - dev/measurements/2026-12-06/468-t257-cover-prewarm/results.md
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
