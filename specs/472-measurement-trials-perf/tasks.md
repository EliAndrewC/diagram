# Tasks - feature 472, measurement trials and performance: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 11 boxes, the long-running measurements and the perf tasks with their benefit estimates, renumbered T01 to T11 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 472 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `472 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T11 [benefit: 60 min/day, GUESS: half of the 289 slot-wait min in 7 h, CPU-bound so less than the waits] (462 T625) (moved from 461 T251 by the GM's words 2026-11-30: 'if our only remaining tasks keeping one of these features open are long-running measurement tasks then I'd prefer the features to be closed and for those tasks to be moved into a new or different feature' - 'We can probably move the ones we know about now') trial a third wide build slot TAKEN ONLY WHEN THE SHARED MEMORY CAP HAS ROOM (the 10.0 GB cap is shared by every Claude container - character-sheet 8.3 GB at 2026-11-30 12:45Z, memguard killing our l7r-guard at the cap - so no fixed count: slot 3 taken only while the cap less every container's live use leaves a wide build's 2.54 GiB plus a margin, else the count stays 2; first make the reading see every container, 461 T256) in rust/gate/crates/rustc/src/rustc/slot.rs, for one working window and compare make task-time's waiting-on-a-build-slot plus compile minutes against 2026-11-30 04:43Z-11:43Z (289.4 + 284.4 min); measured by 461 T249 (dev/measurements/2026-11-30/build-slots/results.md): CPU, not memory, binds - a warm wide build asks 7.3-7.4 cores mean (bursts of 22 at a binary's codegen and link, a lint 1.2), rustc 9.6 of 11.2 live cores, anon peak 7.11 of 10 GiB; falsifier: wait+compile not lower, an anon sample over 9 GiB, or CPU pressure share median over 0.5 with three held (back to 2); -j stays 22 (461 T256 is built with T257, 0d9cadfa56: the sampler now reads the shared cap's process memory, so this trial's gate is met once that lands.) (461 T259 corrected T249's figures: wide slots held 789.0 min, not 846; the test runs' idle hold 133.0 min, 17%, the 51.2 cover-run minutes an attribution error.)
      research: rendering
- [ ] T25 [measure] [benefit: unknown, GUESS] the lane's cover step is its five family builds, one after another (rustc/cover.rs covered_each loops families): lane-72..74 builds summed 861.7, 652.4, 507.5 s of 944.1, 731.9, 584.5 s steps, tests and reports 65.9-72.0 s (dev/measurements/2026-12-01/472-t07-cover-binary-hits/472-t07-step-split.txt); every batch rebuilds the 29-crate family because each changes l7r_shared .rs (4-60 files). Measure how much of each build is slot wait (L7R_BUILD_SLOTS) against compile, and price building families side by side or sharing the land tree's check-tier artifacts; not 472 T11's slot waits alone
      research: rendering
- [ ] T35 make task-time booked 805.0 of 1,923.2 min of slot-wait lines over 2026-12-02T06:00Z-12-03T06:00Z: the correctness tier's check-tier waits (528.0 min) and lines naming no make (234.1 min) are among those left out, where 472 T03 found every wait booked - book them or say where (rust/gate/crates/measure/src/measure/where_time/columns.rs; dev/measurements/2026-12-03/472-t15-lane-width/results.md)
      research: rendering
