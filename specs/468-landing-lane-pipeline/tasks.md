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

- [ ] T276 A fix-up's coverage pre-warm never asks first the reds appended to the repair after it started (rust/gate/crates/task/src/builder_tree/prewarm.rs kept_by takes the red crates from the open repair entry once, at handout, for rust/gate/crates/rustc/src/rustc/prewarm.rs --cover; the entry is appended to while the gate runs, so lane alone was the known red set then): r274's pre-warm started 06:12:30 and its other reds (rust/guard, rust/guard/shared) were appended 06:13:21; r277's started 07:42:24, measure and guard lint were appended 07:44:02 and the coverage reds 07:44:28; repairs.jsonl r274 and r277 now hold all 5 and 7 units. Both cost 0 on 2026-12-06 (the queue reached them 5.7-13.2 min after handout, the leads were 21.7 and 23.6 min) but at 468 T235's median lead of 7.8 min measure's coverage build (54 s, reached at 13.2 min) would be left to the builder; reading the brief's RED line or the gate's reds at the pre-warm's start would leave r277 unchanged. Fix: the running pre-warm takes reds appended later (it re-reads the repair entry's units, or is told on each append) and moves those crates' coverage builds to the front of its queue - dev/measurements/2026-12-06/468-t257-cover-prewarm/results.md
      research: rendering
- [ ] T277 The fix-up pre-warm reading as a measure subcommand (rust/gate/crates/measure/): each fix-up's pre-warm from the pool log's prewarm line (--cover, its log) and prewarm-<repair>.log - coverage builds moved, warmed, left at the ceiling or a moved tree, the red crates asked first and when each of the builder's crates was warm - beside make fixup-builders' cover-build and cover-run; read by hand twice (468 T235, T257) with dev/measurements/2026-12-05/468-t235-fixup-cover-prewarm/fixups.sh and first_run.sh plus cat of each log - dev/measurements/2026-12-06/468-t257-cover-prewarm/results.md
      research: rendering
- [ ] T278 [bugfix] the correctness tier's direct route lands a hand-in on main without the spec-only filing commits on develop it depends on, so its own tick refuses: check-1384 (2026-12-06 ~14:30Z) laid 468 T275's 7e0db4ddf3 onto main as bbffb1a8d4 straight on 005a931de2, leaving develop's filings cb7ceedb3b (T275's own box), c8b69781af and T257's e7f05e66b9 behind, and its tick failed with 'no open task T275 in tasks.md'; take develop's spec-only filings below the hand-in onto main with it, or tick from develop's tasks.md and carry the tick; red-first with a hand-in whose box a spec-only filing added
      research: rendering
- [ ] T279 the tier review of batch lane-233: finding f303 (edge, on 88b214eb14, 468 T277; carried, not fixed in place, 468 T165) - `fixup_prewarm::read_log` ignores the "<crate> - its coverage build ran past N s (L7R_PREWARM_HUNG) and was killed" line (`prewarm.rs` line 499, `Job::Cover`). A killed coverage build is then not counted as failed: with a stop line it is counted nowhere, and without one the subtraction counts it as left and reports "no end line" instead of "all done". Fix: count a killed coverage build as failed (or as killed), with a fixture line in tests.rs.
      research: rendering
- [ ] T280 the tier review of batch lane-233: finding f304 (edge, on b9ad4a11a0, 468 T278; carried, not fixed in place, 468 T165) - `on_develop` sends the carry through `tick_held_by`, whose race retry (`main_moved`) only checks origin's main. A lost swap of develop (a filing moved it meanwhile) is therefore never retried on develop's new tip, and the refusal reads "the ticks of ... did not reach main: develop was moved meanwhile". The tick is handed to the session, the outcome T278 removes, under a message that names the wrong branch. Fix: on the develop side, retry on develop's new tip (bounded like `RACE_TRIES`) and word the refusal "did not reach develop".
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
